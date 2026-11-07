//! A game-neutral command consumer driven by another engine adapter.
use super::*;
use andromeda_abi::commands::*;
use andromeda_common::adapters::SharedEventDrain;
use andromeda_common::commands::{CommandDispatchOutcome, CommandService};
use std::sync::atomic::{AtomicI32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex};

struct Adapter {
  identity: BuildIdentity,
  commands: Arc<CommandService>
}

impl ActiveAdapter for Adapter {
  fn identity(&self) -> &BuildIdentity {
    &self.identity
  }

  fn matches_requirement(&self, _: &GameRequirement) -> bool {
    true
  }

  fn interfaces(&self) -> Vec<InterfacePublication> {
    vec![self.commands.interface_publication()]
  }

  fn event_drain(&self) -> Option<SharedEventDrain> {
    Some(self.commands.clone())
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

pub(super) fn install() -> Arc<CommandService> {
  let commands = CommandService::new(Default::default(), crate::plugins::session_access()).unwrap();
  let adapter = Arc::new(Adapter {
    identity: BuildIdentity {
      game_id: GameId::new("fixture.other_engine.commands").unwrap(),
      version: "1".into(),
      fingerprint: "fixture".into()
    },
    commands: commands.clone()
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
  commands
}

fn table(session: &Session) -> &'static AnCommandsV1 {
  unsafe {
    &*(crate::adapters::query_interface(session.context(), COMMANDS_NAMESPACE, 1, 0, 48).unwrap()
      as *const AnCommandsV1)
  }
}

fn register(session: &Session, token: &str, callback: AnCommandCallback, user: usize) -> AnCommandSubscription {
  let mut handle = AnCommandSubscription::default();
  assert_eq!(
    unsafe {
      table(session).register_command.unwrap()(
        session.context(),
        an_str(token),
        Some(callback),
        user as *mut c_void,
        &mut handle,
        32
      )
    },
    AN_OK
  );
  handle
}

struct Positive {
  calls: AtomicU64,
  errors: AtomicU64
}

unsafe extern "C" fn positive(user: *mut c_void, invocation: *const AnCommandInvocationV1) -> AnStatus {
  let state = unsafe { &*(user as *const Positive) };
  state.calls.fetch_add(1, Ordering::AcqRel);
  let valid = unsafe {
    invocation
      .as_ref()
      .filter(|invocation| {
        invocation.header.struct_size == 48 &&
          invocation.header.major == 1 &&
          invocation.header.minor == 0 &&
          invocation.reserved == 0 &&
          invocation.token.len == 11 &&
          invocation.arguments.len == 22 &&
          !invocation.token.ptr.is_null() &&
          !invocation.arguments.ptr.is_null() &&
          std::slice::from_raw_parts(invocation.token.ptr, 11) == b"mixed_token" &&
          std::slice::from_raw_parts(invocation.arguments.ptr, 22) == b"  exact bytes: [a=b]  "
      })
      .is_some()
  };
  if valid {
    AN_OK
  } else {
    state.errors.fetch_add(1, Ordering::AcqRel);
    AN_STATUS_FAULT
  }
}

struct Block {
  entered: Barrier,
  finish: Barrier,
  calls: AtomicU64
}

struct CachedUiCommandProbe {
  commands: Arc<CommandService>,
  frame: AtomicU64,
  scope: AtomicU64,
  ui_table: AtomicUsize,
  command_thread: Mutex<Option<std::thread::ThreadId>>,
  ui_status: AtomicI32,
  after_status: AtomicI32
}

unsafe extern "C" fn cached_ui_command(user: *mut c_void, _invocation: *const AnCommandInvocationV1) -> AnStatus {
  let probe = unsafe { &*(user as *const CachedUiCommandProbe) };
  *probe.command_thread.lock().unwrap() = Some(std::thread::current().id());
  let label = andromeda_abi::AnStr {
    ptr: b"native command cached UI".as_ptr(),
    len: 24
  };
  let table = probe.ui_table.load(Ordering::Acquire);
  assert_ne!(table, 0, "the command must use the cached UI table");
  let status = unsafe {
    (*(table as *const andromeda_abi::AnUiV1)).label.unwrap()(
      probe.frame.load(Ordering::Acquire),
      probe.scope.load(Ordering::Acquire),
      label
    )
  };
  probe.ui_status.store(status, Ordering::Release);
  AN_OK
}

unsafe extern "C" fn dispatch_cached_ui_command(frame: u64, scope: u64, user: *mut c_void) -> AnStatus {
  let probe = unsafe { &*(user as *const CachedUiCommandProbe) };
  probe.frame.store(frame, Ordering::Release);
  probe.scope.store(scope, Ordering::Release);
  assert_eq!(
    probe.commands.dispatch("cached-ui", "synchronous"),
    CommandDispatchOutcome::Consumed
  );
  let label = andromeda_abi::AnStr {
    ptr: b"frame UI remains valid".as_ptr(),
    len: 22
  };
  let table = probe.ui_table.load(Ordering::Acquire);
  assert_ne!(table, 0, "the frame must cache the UI table before dispatch");
  let status = unsafe { (*(table as *const andromeda_abi::AnUiV1)).label.unwrap()(frame, scope, label) };
  probe.after_status.store(status, Ordering::Release);
  AN_OK
}

#[test]
fn cached_ui_table_is_denied_inside_synchronous_native_command_without_moving_caller() {
  let _guard = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let commands = install();
  let candidate = mock_candidate("commands-cached-ui", 0xfc03);
  let session = candidate.session.clone();
  let probe = Arc::new(CachedUiCommandProbe {
    commands: commands.clone(),
    frame: AtomicU64::new(0),
    scope: AtomicU64::new(0),
    ui_table: AtomicUsize::new(0),
    command_thread: Mutex::new(None),
    ui_status: AtomicI32::new(AN_STATUS_FAULT),
    after_status: AtomicI32::new(AN_STATUS_FAULT)
  });
  let _handle = register(&session, "cached-ui", cached_ui_command, Arc::as_ptr(&probe) as usize);
  lock_manager().pending.push_back(candidate);
  draw_lifecycle_frame(&egui::Context::default());

  let context = egui::Context::default();
  let probe_on_thread = probe.clone();
  let worker = std::thread::spawn(move || {
    let caller = std::thread::current().id();
    let mut panel_status = AN_STATUS_FAULT;
    let _ = context.run(egui::RawInput::default(), |ctx| {
      with_callback_scope(session.id, CallbackKind::Frame, || {
        crate::ui::plugin_api::with_scope(ctx, session.id, |frame, root| {
          let title = andromeda_abi::AnStr {
            ptr: b"cached UI command".as_ptr(),
            len: 17
          };
          let mut output = std::ptr::null();
          assert_eq!(
            unsafe {
              host_query(
                session.context(),
                andromeda_abi::AnStr {
                  ptr: b"ui.immediate".as_ptr(),
                  len: 12
                },
                andromeda_abi::ABI_MAJOR,
                0,
                std::mem::size_of::<andromeda_abi::AnUiV1>() as u32,
                &mut output
              )
            },
            AN_OK
          );
          probe_on_thread.ui_table.store(output as usize, Ordering::Release);
          panel_status = unsafe {
            (crate::ui::plugin_api::TABLE.panel.unwrap())(
              frame,
              root,
              700,
              title,
              Some(dispatch_cached_ui_command),
              Arc::as_ptr(&probe_on_thread) as *mut c_void
            )
          };
        });
      });
    });
    (caller, panel_status)
  });
  let (caller, panel_status) = worker.join().unwrap();
  assert_eq!(panel_status, AN_OK);
  assert_eq!(*probe.command_thread.lock().unwrap(), Some(caller));
  assert_eq!(probe.ui_status.load(Ordering::Acquire), AN_STATUS_STALE);
  assert_eq!(probe.after_status.load(Ordering::Acquire), AN_OK);
}

unsafe extern "C" fn blocked(user: *mut c_void, invocation: *const AnCommandInvocationV1) -> AnStatus {
  let state = unsafe { &*(user as *const Block) };
  assert!(!invocation.is_null(), "blocked command received an invocation");
  state.calls.fetch_add(1, Ordering::AcqRel);
  state.entered.wait();
  state.finish.wait();
  AN_OK
}

#[test]
fn other_engine_commands_bind_activate_dispatch_and_defer_stop_until_quiescent() {
  let _guard = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let commands = install();
  let positive_state = Arc::new(Positive {
    calls: AtomicU64::new(0),
    errors: AtomicU64::new(0)
  });
  let block_state = Arc::new(Block {
    entered: Barrier::new(2),
    finish: Barrier::new(2),
    calls: AtomicU64::new(0)
  });
  let positive_candidate = mock_candidate("commands-positive", 0xfc01);
  let positive_session = positive_candidate.session.clone();
  let blocked_candidate = mock_candidate("commands-blocked", 0xfc02);
  let blocked_session = blocked_candidate.session.clone();
  let _positive_handle = register(
    &positive_session,
    "MiXeD_ToKeN",
    positive,
    Arc::as_ptr(&positive_state) as usize
  );
  let _blocked_handle = register(
    &blocked_session,
    "blocked-token",
    blocked,
    Arc::as_ptr(&block_state) as usize
  );

  assert_eq!(
    commands.dispatch("mixed_token", "  exact bytes: [a=b]  "),
    CommandDispatchOutcome::Unhandled,
    "bound but inactive sessions cannot receive commands"
  );
  assert_eq!(positive_state.calls.load(Ordering::Acquire), 0);

  lock_manager().pending.extend([positive_candidate, blocked_candidate]);
  let context = egui::Context::default();
  draw_lifecycle_frame(&context);
  assert_eq!(
    commands.dispatch("MIXED_TOKEN", "  exact bytes: [a=b]  "),
    CommandDispatchOutcome::Consumed
  );
  assert_eq!(
    positive_state.calls.load(Ordering::Acquire),
    1,
    "positive callback was observed"
  );
  assert_eq!(positive_state.errors.load(Ordering::Acquire), 0);

  let running_commands = commands.clone();
  let running = std::thread::spawn(move || running_commands.dispatch("blocked-token", "payload"));
  let native_thread = running.thread().id();
  block_state.entered.wait();
  crate::plugins::request_disable("commands-blocked");
  draw_lifecycle_frame(&context);
  assert_eq!(
    MOCK_STOPS.load(Ordering::Acquire),
    0,
    "host stop is deferred while a command callback is admitted"
  );
  assert_eq!(
    lock_manager().plugins["commands-blocked"].lifecycle,
    Lifecycle::Draining
  );
  assert_eq!(block_state.calls.load(Ordering::Acquire), 1);

  block_state.finish.wait();
  assert_eq!(running.join().unwrap(), CommandDispatchOutcome::Unhandled);
  draw_lifecycle_frame(&context);
  assert_eq!(MOCK_STOPS.load(Ordering::Acquire), 1);
  assert_eq!(
    lock_manager().plugins["commands-blocked"].lifecycle,
    Lifecycle::Disabled
  );
  assert!(
    blocked_session.adapter_quiescent(),
    "blocked registration reached quiescence"
  );
  assert_eq!(
    commands.dispatch("blocked-token", "payload"),
    CommandDispatchOutcome::Unhandled,
    "stopped command consumer is quiet"
  );
  assert_eq!(block_state.calls.load(Ordering::Acquire), 1);
  assert_eq!(
    commands.dispatch("mixed_token", "  exact bytes: [a=b]  "),
    CommandDispatchOutcome::Consumed,
    "another active consumer remains serviceable after peer stop"
  );
  assert_eq!(positive_state.calls.load(Ordering::Acquire), 2);
  println!(
    "NATIVE_THREAD_TRACE native={native_thread:?} render={:?} held-stop=0 drained-stop=1",
    lifecycle_render_thread_id()
  );

  println!(
    "COMMANDS_HOST_BODY_DONE other_engine=verified published=bound_active positive=observed token=lowercase args=exact blocked=deferred quiet=proven"
  );
  reset_test_state();
}
