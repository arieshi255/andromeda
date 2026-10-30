//! The same update service driven by another engine adapter, with real host stop.
use super::*;
use andromeda_abi::framework::*;
use andromeda_common::{
  adapters::{AdapterEventDrain, SharedEventDrain},
  framework::FrameworkService
};
use std::sync::Barrier;

struct Adapter {
  identity: BuildIdentity,
  framework: Arc<FrameworkService>,
  interception: Option<Arc<andromeda_common::interception::InterceptionService>>,
  lifecycle: Option<Arc<andromeda_common::object_lifecycle::ObjectLifecycleService>>,
  events: SharedEventDrain
}
impl ActiveAdapter for Adapter {
  fn identity(&self) -> &BuildIdentity {
    &self.identity
  }
  fn matches_requirement(&self, _: &GameRequirement) -> bool {
    true
  }
  fn interfaces(&self) -> Vec<InterfacePublication> {
    let mut publications = vec![InterfacePublication {
      namespace: FRAMEWORK_NAMESPACE.into(),
      major: 1,
      provider: self.framework.clone()
    }];
    if let Some(service) = &self.interception {
      publications.push(InterfacePublication {
        namespace: andromeda_abi::interception::INTERCEPTION_NAMESPACE.into(),
        major: 1,
        provider: service.clone()
      });
    }
    if let Some(service) = &self.lifecycle {
      publications.push(InterfacePublication {
        namespace: andromeda_abi::object_lifecycle::OBJECT_LIFECYCLE_NAMESPACE.into(),
        major: 1,
        provider: service.clone()
      });
    }
    publications
  }
  fn event_drain(&self) -> Option<SharedEventDrain> {
    Some(self.events.clone())
  }
  fn deactivate(&self) {}
}
struct Factory(Arc<Adapter>);
impl AdapterFactory for Factory {
  fn id(&self) -> &GameId {
    &self.0.identity.game_id
  }
  fn prepare(&self, _: &ProcessObservation, _: &AdapterServices) -> ProbeResult {
    ProbeResult::Verified(self.0.clone())
  }
}
struct Ui;
impl andromeda_common::adapters::UiRequestSink for Ui {
  fn request(&self, _: andromeda_common::adapters::UiRequest) {}
}
struct Block {
  entered: Barrier,
  finish: Barrier,
  fail: AtomicBool,
  calls: AtomicU64
}
unsafe extern "C" fn blocked(user: *mut c_void, _: *const AnFrameworkTickV1) -> AnStatus {
  let block = unsafe { &*(user as *const Block) };
  block.calls.fetch_add(1, Ordering::Relaxed);
  block.entered.wait();
  block.finish.wait();
  if block.fail.load(Ordering::Acquire) {
    AN_STATUS_FAULT
  } else {
    AN_OK
  }
}
unsafe extern "C" fn healthy(user: *mut c_void, _: *const AnFrameworkTickV1) -> AnStatus {
  unsafe { &*(user as *const AtomicU64) }.fetch_add(1, Ordering::Relaxed);
  AN_OK
}

fn install() -> Arc<FrameworkService> {
  install_with_interception(None)
}
pub(super) fn install_with_interception(
  interception: Option<Arc<andromeda_common::interception::InterceptionService>>
) -> Arc<FrameworkService> {
  install_with_services(interception, None)
}
pub(super) fn install_with_lifecycle(
  lifecycle: Arc<andromeda_common::object_lifecycle::ObjectLifecycleService>
) -> Arc<FrameworkService> {
  install_with_services(None, Some(lifecycle))
}
fn install_with_services(
  interception: Option<Arc<andromeda_common::interception::InterceptionService>>,
  lifecycle: Option<Arc<andromeda_common::object_lifecycle::ObjectLifecycleService>>
) -> Arc<FrameworkService> {
  let framework = FrameworkService::new(Default::default(), crate::plugins::session_access()).unwrap();
  let mut services: Vec<SharedEventDrain> = vec![framework.clone()];
  if let Some(service) = &interception {
    services.push(service.clone());
  }
  if let Some(service) = &lifecycle {
    services.push(service.clone());
  }
  let adapter = Arc::new(Adapter {
    identity: BuildIdentity {
      game_id: GameId::new("fixture.other_engine").unwrap(),
      version: "1".into(),
      fingerprint: "fixture".into()
    },
    framework: framework.clone(),
    interception,
    lifecycle,
    events: Arc::new(andromeda_common::adapters::EventDrainGroup::new(services))
  });
  crate::adapters::install_test_factory(
    Arc::new(Factory(adapter)),
    ProcessObservation {
      executable_name: "another-game.exe".into(),
      architecture: "amd64".into(),
      fingerprint: None,
      version_hint: None
    },
    AdapterServices::new(
      crate::plugins::common_api::services().clone(),
      crate::plugins::session_access(),
      Arc::new(Ui)
    ),
    crate::plugins::session_runtime_access()
  );
  framework
}
pub(super) fn subscribe(session: &Session, callback: AnFrameworkCallback, user: usize) -> AnFrameworkSubscription {
  let table = unsafe {
    &*(crate::adapters::query_interface(session.context(), FRAMEWORK_NAMESPACE, 1, 0, 64).unwrap()
      as *const AnFrameworkV1)
  };
  let mut handle = AnFrameworkSubscription::default();
  assert_eq!(
    unsafe { table.subscribe_update.unwrap()(session.context(), Some(callback), user as *mut c_void, &mut handle, 32) },
    AN_OK
  );
  handle
}

#[test]
fn native_callbacks_defer_stop_without_blocking_render_and_fail_closed() {
  let _guard = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let framework = install();
  let a = mock_candidate("framework-a", 0xf001);
  let a_session = a.session.clone();
  let b = mock_candidate("framework-b", 0xf002);
  let b_session = b.session.clone();
  let block = Arc::new(Block {
    entered: Barrier::new(2),
    finish: Barrier::new(2),
    fail: AtomicBool::new(false),
    calls: AtomicU64::new(0)
  });
  let control = Arc::new(AtomicU64::new(0));
  subscribe(&a_session, blocked, Arc::as_ptr(&block) as usize);
  subscribe(&b_session, healthy, Arc::as_ptr(&control) as usize);
  assert_eq!(
    unsafe { framework.tick() }.unwrap(),
    0,
    "no callbacks before host start"
  );
  // Thread selection above is only a fixture drive: use that same engine thread
  // for the rest of this test and run the host's render owner independently.
  let context = egui::Context::default();
  lock_manager().pending.extend([a, b]);
  draw_lifecycle_frame(&context);
  let main_thread = std::thread::current().id();
  let f = framework.clone();
  // A separate native engine is allowed to choose its own update thread. The
  // first zero-work call above bound this instance, so this wrong-thread drive
  // must be rejected rather than stealing affinity.
  assert_eq!(
    std::thread::spawn(move || unsafe { f.tick() }).join().unwrap(),
    Err(AN_STATUS_NOT_READY)
  );
  let render_context = context.clone();
  let block_controller = block.clone();
  let controller = std::thread::spawn(move || {
    block_controller.entered.wait();
    crate::plugins::request_disable("framework-a");
    let before = MOCK_FRAMES.load(Ordering::Acquire);
    draw_lifecycle_frame(&render_context);
    assert_eq!(MOCK_STOPS.load(Ordering::Acquire), 0);
    assert_eq!(lock_manager().plugins["framework-a"].lifecycle, Lifecycle::Draining);
    assert_eq!(
      crate::plugins::installed_plugins()
        .into_iter()
        .find(|v| v.id == "framework-a")
        .unwrap()
        .state,
      crate::plugins::PluginState::Loaded
    );
    assert!(
      MOCK_FRAMES.load(Ordering::Acquire) > before,
      "healthy rendering progresses while native callback is blocked"
    );
    block_controller.finish.wait();
  });
  assert_eq!(std::thread::current().id(), main_thread);
  assert_eq!(unsafe { framework.tick() }.unwrap(), 2);
  controller.join().unwrap();
  draw_lifecycle_frame(&context);
  assert_eq!(MOCK_STOPS.load(Ordering::Acquire), 1);
  assert_eq!(lock_manager().plugins["framework-a"].lifecycle, Lifecycle::Disabled);
  assert_eq!(
    crate::plugins::installed_plugins()
      .into_iter()
      .find(|v| v.id == "framework-a")
      .unwrap()
      .state,
    crate::plugins::PluginState::Unloaded
  );
  let stopped = block.calls.load(Ordering::Acquire);
  assert_eq!(unsafe { framework.tick() }.unwrap(), 1);
  assert_eq!(block.calls.load(Ordering::Acquire), stopped);
  assert!(control.load(Ordering::Acquire) >= 2);
  // A failed native callback invalidates ordinary host access immediately, then
  // the render owner quarantines it without calling an unsafe stop function.
  unsafe extern "C" fn fail(_: *mut c_void, _: *const AnFrameworkTickV1) -> AnStatus {
    AN_STATUS_FAULT
  }
  subscribe(&b_session, fail, 0);
  unsafe { framework.tick() }.unwrap();
  assert_eq!(checked_session_id(b_session.context()), Err(AN_STATUS_REVOKED));
  draw_lifecycle_frame(&context);
  assert_eq!(lock_manager().plugins["framework-b"].lifecycle, Lifecycle::Quarantined);
  assert_eq!(MOCK_STOPS.load(Ordering::Acquire), 1);
  println!(
    "FRAMEWORK_HOST_BODY_DONE other_game=verified stop=deferred render=progressed post_stop=quiet fault=quarantined"
  );
  reset_test_state();
}
