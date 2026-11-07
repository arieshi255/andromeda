use super::*;
use andromeda_common::adapters::{
  callback_scope_guard, AdapterEventDrain, AdapterEventOutcome, AdapterEventPass, SharedEventDrain
};
use semver::{Version, VersionReq};
use std::collections::BTreeMap;

static COMMON: AtomicU64 = AtomicU64::new(0);
static CLOSED_AT_STOP: AtomicU64 = AtomicU64::new(0);
static CACHED_FRAME: AtomicU64 = AtomicU64::new(0);
static CACHED_SCOPE: AtomicU64 = AtomicU64::new(0);
static UNEXPECTED_DRAW: AtomicU64 = AtomicU64::new(0);
static ORIGINAL_LIFECYCLE_OBSERVATIONS: OnceLock<Mutex<Vec<(std::thread::ThreadId, u64)>>> = OnceLock::new();
static DRAIN: OnceLock<Mutex<Option<Arc<Drain>>>> = OnceLock::new();
#[derive(Clone)]
struct Bound {
  context: usize,
  active: bool,
  closed: bool,
  calls: u64,
  delivered: [u64; 128]
}
struct Drain {
  sessions: Mutex<BTreeMap<u64, Bound>>,
  callback_threads: Mutex<Vec<std::thread::ThreadId>>,
  ui_query_threads: Mutex<Vec<std::thread::ThreadId>>,
  head: AtomicU64,
  ui_denied: AtomicU64,
  fail: AtomicU64,
  rebind_fail_once: AtomicU64
}
impl Drain {
  fn new() -> Self {
    Self {
      sessions: Mutex::new(BTreeMap::new()),
      callback_threads: Mutex::new(Vec::new()),
      ui_query_threads: Mutex::new(Vec::new()),
      head: AtomicU64::new(0),
      ui_denied: AtomicU64::new(0),
      fail: AtomicU64::new(0),
      rebind_fail_once: AtomicU64::new(0)
    }
  }
  fn calls(&self, id: u64) -> u64 {
    self.sessions.lock().unwrap()[&id].calls
  }
}
struct Pass<'a> {
  owner: &'a Drain,
  candidates: Vec<(u64, usize)>,
  next: usize,
  head: u64
}
impl AdapterEventPass for Pass<'_> {
  fn step(&mut self) -> Result<Option<AdapterEventOutcome>, AnStatus> {
    while self.next < self.candidates.len() {
      let (id, slot) = self.candidates[self.next];
      self.next += 1;
      let context = {
        let mut sessions = self.owner.sessions.lock().unwrap();
        let session = sessions.get_mut(&id).unwrap();
        if !session.active || session.closed || session.delivered[slot] >= self.head {
          continue;
        }
        session.delivered[slot] = self.head;
        session.calls += 1;
        session.context
      };
      self
        .owner
        .callback_threads
        .lock()
        .unwrap()
        .push(std::thread::current().id());
      let _callback_scope = callback_scope_guard(id);
      let mut output = ptr::null();
      assert_eq!(
        unsafe { host_query(context as *mut c_void, an_str("ui.immediate"), 1, 0, 12, &mut output) },
        AN_OK
      );
      self
        .owner
        .ui_query_threads
        .lock()
        .unwrap()
        .push(std::thread::current().id());
      assert!(!output.is_null());
      let ui = unsafe { &*(output as *const andromeda_abi::AnUiV1) };
      unsafe extern "C" fn body(_: u64, _: u64, _: *mut c_void) -> AnStatus {
        UNEXPECTED_DRAW.fetch_add(1, Ordering::Relaxed);
        AN_OK
      }
      assert_eq!(
        unsafe {
          ui.panel.unwrap()(
            CACHED_FRAME.load(Ordering::Acquire),
            CACHED_SCOPE.load(Ordering::Acquire),
            0x401,
            an_str("stale frame"),
            Some(body),
            ptr::null_mut()
          )
        },
        AN_STATUS_STALE
      );
      self.owner.ui_denied.fetch_add(1, Ordering::Relaxed);
      return Ok(Some(AdapterEventOutcome {
        session_generation: id,
        slot: slot as u32,
        generation: 1,
        sequence: self.head,
        status: if self.owner.fail.load(Ordering::Acquire) == id {
          AN_STATUS_FAULT
        } else {
          AN_OK
        }
      }));
    }
    Ok(None)
  }
}
impl AdapterEventDrain for Drain {
  fn bind_session(&self, id: u64, context: usize) -> Result<(), AnStatus> {
    self.sessions.lock().unwrap().insert(
      id,
      Bound {
        context,
        active: false,
        closed: false,
        calls: 0,
        delivered: [0; 128]
      }
    );
    Ok(())
  }
  fn activate_session(&self, id: u64) -> AnStatus {
    let mut sessions = self.sessions.lock().unwrap();
    let session = sessions.get_mut(&id).unwrap();
    assert!(!session.closed);
    session.active = true;
    AN_OK
  }
  fn close_session(&self, id: u64) {
    if let Some(session) = self.sessions.lock().unwrap().get_mut(&id) {
      session.closed = true;
      session.active = false;
    }
  }
  fn rebind_session(&self, id: u64, _previous: std::thread::ThreadId, _replacement: std::thread::ThreadId) -> AnStatus {
    if self
      .rebind_fail_once
      .compare_exchange(id, 0, Ordering::AcqRel, Ordering::Acquire)
      .is_ok()
    {
      AN_STATUS_FAULT
    } else {
      AN_OK
    }
  }
  fn begin_pass(&self) -> Result<Box<dyn AdapterEventPass + '_>, AnStatus> {
    let ids = self.sessions.lock().unwrap().keys().copied().collect::<Vec<_>>();
    let mut candidates = Vec::new();
    for slot in 0..128 {
      for id in &ids {
        candidates.push((*id, slot));
      }
    }
    Ok(Box::new(Pass {
      owner: self,
      candidates,
      next: 0,
      head: self.head.load(Ordering::Acquire)
    }))
  }
}
struct Adapter {
  identity: BuildIdentity,
  drain: Arc<Drain>
}
impl ActiveAdapter for Adapter {
  fn identity(&self) -> &BuildIdentity {
    &self.identity
  }
  fn matches_requirement(&self, _: &GameRequirement) -> bool {
    true
  }
  fn interfaces(&self) -> Vec<InterfacePublication> {
    Vec::new()
  }
  fn event_drain(&self) -> Option<SharedEventDrain> {
    Some(self.drain.clone())
  }
  fn deactivate(&self) {
    let ids = self.drain.sessions.lock().unwrap().keys().copied().collect::<Vec<_>>();
    for id in ids {
      self.drain.close_session(id);
    }
  }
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
unsafe extern "C" fn common(_: *mut c_void, _: *const AnLifecycleStateV1) -> AnStatus {
  COMMON.fetch_add(1, Ordering::Relaxed);
  AN_OK
}
unsafe extern "C" fn original_lifecycle(_: *mut c_void, state: *const AnLifecycleStateV1) -> AnStatus {
  COMMON.fetch_add(1, Ordering::Relaxed);
  let state = unsafe { &*state };
  if state.capability_revision == 99 {
    ORIGINAL_LIFECYCLE_OBSERVATIONS
      .get_or_init(|| Mutex::new(Vec::new()))
      .lock()
      .unwrap()
      .push((std::thread::current().id(), state.capability_revision));
  }
  AN_OK
}
unsafe extern "C" fn many_start(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
  let status = unsafe { mock_start(context, host) };
  if status != AN_OK {
    return status;
  }
  let host = unsafe { &*host };
  let mut output = ptr::null();
  let status = unsafe {
    host_query(
      host.session_context,
      an_str("common.lifecycle"),
      1,
      0,
      std::mem::size_of::<andromeda_abi::lifecycle::AnLifecycleV1>() as u32,
      &mut output
    )
  };
  if status != AN_OK {
    return status;
  }
  let table = unsafe { &*(output as *const andromeda_abi::lifecycle::AnLifecycleV1) };
  let mut original = AnSubscription::default();
  let status = unsafe {
    table.subscribe.unwrap()(
      host.session_context,
      Some(original_lifecycle),
      ptr::null_mut(),
      &mut original,
      16
    )
  };
  if status != AN_OK {
    return status;
  }
  for _ in 0..127 {
    let mut handle = AnSubscription::default();
    let status =
      unsafe { table.subscribe.unwrap()(host.session_context, Some(common), ptr::null_mut(), &mut handle, 16) };
    if status != AN_OK {
      return status;
    }
  }
  AN_OK
}
unsafe extern "C" fn checked_stop(context: *mut c_void, reason: u32) -> AnStatus {
  let host = unsafe { &*(context as *const AnHostV1) };
  let id = checked_session_id(host.session_context).unwrap();
  let drain = DRAIN.get().unwrap().lock().unwrap().as_ref().unwrap().clone();
  assert!(drain.sessions.lock().unwrap()[&id].closed);
  CLOSED_AT_STOP.fetch_add(1, Ordering::Relaxed);
  unsafe { mock_stop(context, reason) }
}

unsafe extern "C" fn many_frame(context: *mut c_void, frame: u64, scope: u64) -> AnStatus {
  CACHED_FRAME.store(frame, Ordering::Release);
  CACHED_SCOPE.store(scope, Ordering::Release);
  unsafe { mock_frame(context, frame, scope) }
}
unsafe extern "C" fn entry(major: u32, host: *const AnHeader, output: *mut c_void, capacity: u32) -> AnStatus {
  let status = unsafe { mock_entry(major, host, output, capacity) };
  if status == AN_OK {
    let descriptor = unsafe { &mut *(output as *mut andromeda_abi::AnPluginV1) };
    descriptor.start = Some(many_start);
    descriptor.frame = Some(many_frame);
    descriptor.stop = Some(checked_stop);
  }
  status
}

#[test]
fn adapter_events_share_budget_and_close_before_stop_and_quarantine() {
  let _guard = TEST_LOCK.lock().unwrap();
  reset_test_state();
  COMMON.store(0, Ordering::Relaxed);
  CLOSED_AT_STOP.store(0, Ordering::Relaxed);
  CACHED_FRAME.store(0, Ordering::Relaxed);
  CACHED_SCOPE.store(0, Ordering::Relaxed);
  UNEXPECTED_DRAW.store(0, Ordering::Relaxed);
  ORIGINAL_LIFECYCLE_OBSERVATIONS
    .get_or_init(|| Mutex::new(Vec::new()))
    .lock()
    .unwrap()
    .clear();
  let drain = Arc::new(Drain::new());
  *DRAIN.get_or_init(|| Mutex::new(None)).lock().unwrap() = Some(drain.clone());
  let adapter = Arc::new(Adapter {
    identity: BuildIdentity {
      game_id: GameId::new("fixture.events").unwrap(),
      version: "1".into(),
      fingerprint: "fixture".into()
    },
    drain: drain.clone()
  });
  crate::adapters::install_test_factory(
    Arc::new(Factory(adapter)),
    ProcessObservation {
      executable_name: "fixture.exe".into(),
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
  let mut a = mock_candidate("events-a", 0x1001);
  let aid = a.session.id;
  require_lifecycle(&mut a);
  a.module.entry = EntryAddress(entry as *const () as usize);
  let mut b = mock_candidate("events-b", 0x1002);
  let bid = b.session.id;
  require_lifecycle(&mut b);
  b.module.entry = EntryAddress(entry as *const () as usize);
  let mut c = mock_candidate("events-c", 0x1003);
  let cid = c.session.id;
  require_lifecycle(&mut c);
  c.module.entry = EntryAddress(entry as *const () as usize);
  let mut failed = mock_candidate("events-failed-start", 0x1004);
  let failed_id = failed.session.id;
  failed.module.entry = EntryAddress(mock_entry_start_failure as *const () as usize);
  assert!(drain.begin_pass().unwrap().step().unwrap().is_none());
  lock_manager().pending.extend([a, b, c, failed]);
  drain.head.store(1, Ordering::Release);
  let context = egui::Context::default();
  draw_lifecycle_frame(&context);
  assert_eq!(COMMON.load(Ordering::Acquire), 32);
  assert_eq!(drain.calls(aid) + drain.calls(bid) + drain.calls(cid), 32);
  assert_eq!(drain.calls(failed_id), 0);
  assert!(drain.sessions.lock().unwrap()[&failed_id].closed);
  assert_eq!(drain.ui_denied.load(Ordering::Acquire), 32);

  let owner_a = lifecycle_render_thread_id();
  let (ready_tx, ready_rx) = std::sync::mpsc::channel();
  let (go_tx, go_rx) = std::sync::mpsc::channel();
  let context_on_b = context.clone();
  let b_thread = std::thread::spawn(move || {
    ready_tx.send(std::thread::current().id()).unwrap();
    go_rx.recv().unwrap();
    for _ in 0..8 {
      let _ = context_on_b.run(egui::RawInput::default(), |context| draw_plugins(context));
    }
  });
  let owner_b = ready_rx.recv().unwrap();
  drain.rebind_fail_once.store(bid, Ordering::Release);
  notify_render_owner_change(owner_a, owner_b);
  {
    let manager = lock_manager();
    assert_eq!(manager.render_owner, Some(owner_a));
    assert_eq!(manager.handoff_fence, Some((owner_a, owner_b)));
  }
  notify_render_owner_change(owner_a, owner_b);
  assert_eq!(lock_manager().render_owner, Some(owner_b));
  assert_eq!(
    LifecycleRuntime::new().publish(1, 99),
    AN_OK,
    "new lifecycle revision must publish before the replacement pass"
  );
  drain.head.store(2, Ordering::Release);
  go_tx.send(()).unwrap();
  b_thread.join().unwrap();
  assert!(drain.callback_threads.lock().unwrap().contains(&owner_b));
  assert!(drain.ui_denied.load(Ordering::Acquire) > 32);
  assert!(drain.ui_query_threads.lock().unwrap().contains(&owner_b));
  assert!(
    ORIGINAL_LIFECYCLE_OBSERVATIONS
      .get_or_init(|| Mutex::new(Vec::new()))
      .lock()
      .unwrap()
      .iter()
      .any(|(thread, revision)| *thread == owner_b && *revision == 99),
    "the original lifecycle subscription must observe the new revision on B"
  );
  notify_render_owner_change(owner_b, owner_a);

  crate::plugins::request_disable("events-a");
  draw_lifecycle_frame(&context);
  assert_eq!(CLOSED_AT_STOP.load(Ordering::Acquire), 1);
  let stopped = drain.calls(aid);
  let healthy = drain.calls(bid);
  drain.head.store(2, Ordering::Release);
  draw_lifecycle_frame(&context);
  assert_eq!(drain.calls(aid), stopped);
  assert!(
    drain.calls(bid) > healthy,
    "fresh publication after completed stop still reaches healthy control"
  );
  drain.fail.store(bid, Ordering::Release);
  let control = drain.calls(cid);
  draw_lifecycle_frame(&context);
  assert!(
    drain.calls(cid) > control,
    "one quarantined session cannot suppress healthy delivery"
  );
  assert_eq!(lock_manager().plugins["events-b"].lifecycle, Lifecycle::Quarantined);
  assert_eq!(
    MOCK_STOPS.load(Ordering::Acquire),
    1,
    "quarantine must not call unsafe stop"
  );
  println!(
    "ADAPTER_EVENT_HOST_BODY_DONE budget=shared64 ui_lookup=allowed stale_drawing=blocked stop_before_cleanup=verified healthy=progressed quarantine=closed"
  );
  assert_eq!(UNEXPECTED_DRAW.load(Ordering::Acquire), 0);
  println!(
    "LIFECYCLE_THREAD_TRACE render_a={owner_a:?} render_b={owner_b:?} lifecycle={:?} adapter={:?} stale-ui-draws=0 stop-after-close=1",
    ORIGINAL_LIFECYCLE_OBSERVATIONS.get().unwrap().lock().unwrap(),
    drain.callback_threads.lock().unwrap()
  );
}

#[test]
fn dependency_event_failure_suppresses_dependent_adapter_callback_same_pass() {
  let _guard = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let drain = Arc::new(Drain::new());
  *DRAIN.get_or_init(|| Mutex::new(None)).lock().unwrap() = Some(drain.clone());
  let adapter = Arc::new(Adapter {
    identity: BuildIdentity {
      game_id: GameId::new("fixture.dependency.events").unwrap(),
      version: "1".into(),
      fingerprint: "fixture".into()
    },
    drain: drain.clone()
  });
  crate::adapters::install_test_factory(
    Arc::new(Factory(adapter)),
    ProcessObservation {
      executable_name: "fixture.exe".into(),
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

  let mut dependency = mock_candidate("a.events.dependency", 0x1101);
  dependency.manifest.version = Some(Version::new(1, 0, 0));
  dependency.version = Some(Version::new(1, 0, 0));
  require_lifecycle(&mut dependency);
  dependency.module.entry = EntryAddress(entry as usize);
  let dependency_id = dependency.session.id;
  let mut dependent = mock_candidate("z.events.dependent", 0x1102);
  dependent.manifest.version = Some(Version::new(1, 0, 0));
  dependent.version = Some(Version::new(1, 0, 0));
  dependent
    .manifest
    .dependencies
    .insert("a.events.dependency".into(), VersionReq::parse("^1.0").unwrap());
  dependent
    .dependencies
    .insert("a.events.dependency".into(), VersionReq::parse("^1.0").unwrap());
  require_lifecycle(&mut dependent);
  dependent.module.entry = EntryAddress(entry as usize);
  let dependent_id = dependent.session.id;
  lock_manager().pending.extend([dependent, dependency]);
  drain.fail.store(dependency_id, Ordering::Release);
  drain.head.store(1, Ordering::Release);

  draw_lifecycle_frame(&egui::Context::default());

  assert!(drain.calls(dependency_id) > 0);
  assert_eq!(drain.calls(dependent_id), 0);
  assert_eq!(
    lock_manager().plugins["z.events.dependent"].lifecycle,
    Lifecycle::Disabled
  );
}

struct Ui;
impl andromeda_common::adapters::UiRequestSink for Ui {
  fn request(&self, _: andromeda_common::adapters::UiRequest) {}
}
