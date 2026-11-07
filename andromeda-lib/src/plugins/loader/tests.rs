use super::{
  catalog, catalog::*, discovery::*, dispatch::*, interfaces::*, model::*, native_loader::*, render_lane, session::*,
  ui_actions
};
use andromeda_abi::lifecycle::{AnLifecycleStateV1, AnSubscription};
use andromeda_abi::{
  AnHeader, AnHostV1, AnMemoryV1, AnPluginFrameFn, AnPluginStartFn, AnPluginStopFn, AnScanV1, AnStatus, AnStr,
  ABI_MAJOR, ABI_MINOR, AN_OK, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY,
  AN_STATUS_REVOKED, AN_STATUS_STALE, AN_STATUS_VERSION
};
use andromeda_common::adapters::{
  ActiveAdapter, AdapterFactory, AdapterServices, BuildIdentity, GameId, GameRequirement, InterfaceProvider,
  InterfacePublication, InterfaceTable, OptionalSessionAttachment, ProbeResult, ProcessObservation, SessionAccess
};
use andromeda_common::lifecycle::LifecycleRuntime;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize};
use std::sync::{Arc, Condvar, OnceLock};
use std::{
  fs,
  mem::{offset_of, MaybeUninit},
  ptr
};
use windows::core::PCSTR;
use windows::Win32::System::LibraryLoader::GetProcAddress;

static MOCK_STARTS: AtomicU64 = AtomicU64::new(0);
#[path = "chat_plugin_tests.rs"]
mod chat_plugin_tests;
#[path = "commands_plugin_tests.rs"]
mod commands_plugin_tests;
#[path = "commands_tests.rs"]
mod commands_tests;
#[path = "dependency_tests.rs"]
mod dependency_tests;
#[path = "enable_tests.rs"]
mod enable_tests;
#[path = "event_tests.rs"]
mod event_tests;
#[path = "framework_tests.rs"]
mod framework_tests;
#[path = "hot_update_tests.rs"]
mod hot_update_tests;
#[path = "interception_tests.rs"]
mod interception_tests;
#[path = "migration_tests.rs"]
mod migration_tests;
#[path = "native_package_tests.rs"]
mod native_package_tests;
#[path = "object_lifecycle_tests.rs"]
mod object_lifecycle_tests;
#[path = "plugin_message_tests.rs"]
mod plugin_message_tests;
#[path = "ui_action_tests.rs"]
mod ui_action_tests;
static MOCK_ENTRIES: AtomicU64 = AtomicU64::new(0);
static MOCK_FRAMES: AtomicU64 = AtomicU64::new(0);
static MOCK_STOPS: AtomicU64 = AtomicU64::new(0);
static MOCK_FRAME_STATUS: AtomicI32 = AtomicI32::new(AN_OK);
static MOCK_HOST_CALLS: AtomicU64 = AtomicU64::new(0);
static START_FAIL_CALLBACKS: AtomicU64 = AtomicU64::new(0);
static LIFECYCLE_A_CALLBACKS: AtomicU64 = AtomicU64::new(0);
static LIFECYCLE_B_CALLBACKS: AtomicU64 = AtomicU64::new(0);
static LIFECYCLE_B_QUERY_OK: AtomicU64 = AtomicU64::new(0);
#[derive(Clone, Default)]
struct LifecycleMigrationRecord {
  sessions: Vec<u64>,
  threads: Vec<std::thread::ThreadId>,
  sequences: Vec<u64>,
  readiness_bits: Vec<u64>,
  capability_revisions: Vec<u64>,
  query_statuses: Vec<AnStatus>,
  host_context: usize
}
impl LifecycleMigrationRecord {
  fn clear(&mut self) {
    *self = Self::default();
  }
}
static LIFECYCLE_MIGRATION_RECORD: OnceLock<Mutex<LifecycleMigrationRecord>> = OnceLock::new();
static MOCK_REENTRANT_DRAW: AtomicBool = AtomicBool::new(false);
static BLOCK_FRAME: AtomicBool = AtomicBool::new(false);
static TEST_LOCK: Mutex<()> = Mutex::new(());
static FRAME_GATE: OnceLock<(Mutex<(bool, bool)>, Condvar)> = OnceLock::new();
static LIFECYCLE_RENDER_THREAD: OnceLock<std::sync::mpsc::Sender<(egui::Context, std::sync::mpsc::Sender<()>)>> =
  OnceLock::new();
static LIFECYCLE_RENDER_THREAD_ID: OnceLock<std::thread::ThreadId> = OnceLock::new();

#[repr(C, align(8))]
struct AlignedOutput {
  descriptor: MaybeUninit<andromeda_abi::AnPluginV1>,
  canary: [u8; 16]
}

fn reset_test_state() {
  super::initialize_test_host();
  crate::adapters::reset_for_test();
  super::render_lane::clear();
  let mut manager = lock_manager();
  for candidate in manager.pending.drain(..) {
    candidate.session.revoke();
  }
  for record in manager.plugins.values() {
    record.session.revoke();
  }
  for transition in manager.hot_updates.values() {
    if let Some(old) = &transition.old {
      old.session.revoke();
    }
  }
  for tombstone in &manager.tombstones {
    tombstone.session.revoke();
  }
  let previous_lifecycle_owner = manager.render_owner;
  drop(manager);
  if let (Some(previous), Some(replacement)) = (previous_lifecycle_owner, LIFECYCLE_RENDER_THREAD_ID.get().copied()) {
    let runtime = LifecycleRuntime::new();
    if runtime.rebind_selected_thread(previous, replacement) == AN_STATUS_NOT_READY {
      // A preceding non-lifecycle fixture may already have left the global
      // lifecycle owner on the dedicated thread; make that state explicit.
      let _ = runtime.rebind_selected_thread(replacement, replacement);
    }
  }
  let mut manager = lock_manager();
  manager.plugins.clear();
  manager.blocked_plugins.clear();
  manager.activation_sources.clear();
  manager.staging_ids.clear();
  manager.hot_updates.clear();
  manager.hot_update_ready.clear();
  manager.tombstones.clear();
  manager.inventory.clear();
  manager.disable_requests.clear();
  manager.enable_requests.clear();
  manager.ui_requests.clear();
  manager.render_owner = None;
  manager.handoff_fence = None;
  manager.handoff_progress = None;
  manager.restart_notice_pending = false;
  drop(manager);
  let sessions = lock_sessions().values().cloned().collect::<Vec<_>>();
  for session in sessions {
    session.revoke();
  }
  lock_sessions().clear();
  crate::plugins::common_api::reset_test_counters();
  // Session ids are process-lifetime identities. Do not reset this counter:
  // the common-services singleton retains revoked ids permanently.
  MOCK_STARTS.store(0, Ordering::Relaxed);
  MOCK_ENTRIES.store(0, Ordering::Relaxed);
  MOCK_FRAMES.store(0, Ordering::Relaxed);
  MOCK_STOPS.store(0, Ordering::Relaxed);
  MOCK_HOST_CALLS.store(0, Ordering::Relaxed);
  MOCK_REENTRANT_DRAW.store(false, Ordering::Relaxed);
  BLOCK_FRAME.store(false, Ordering::Relaxed);
  MOCK_FRAME_STATUS.store(AN_OK, Ordering::Relaxed);
  START_FAIL_CALLBACKS.store(0, Ordering::Relaxed);
  LIFECYCLE_A_CALLBACKS.store(0, Ordering::Relaxed);
  LIFECYCLE_B_CALLBACKS.store(0, Ordering::Relaxed);
  LIFECYCLE_B_QUERY_OK.store(0, Ordering::Relaxed);
  LIFECYCLE_MIGRATION_RECORD
    .get_or_init(|| Mutex::new(LifecycleMigrationRecord::default()))
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner())
    .clear();
  let (state, _) = FRAME_GATE.get_or_init(|| (Mutex::new((false, false)), Condvar::new()));
  *state.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = (false, false);
}

fn draw_real_frame(context: &egui::Context) {
  let _ = context.run(egui::RawInput::default(), |context| draw_plugins(context));
}

fn draw_lifecycle_frame(context: &egui::Context) {
  let sender = LIFECYCLE_RENDER_THREAD.get_or_init(|| {
    let (commands, receiver) = std::sync::mpsc::channel::<(egui::Context, std::sync::mpsc::Sender<()>)>();
    std::thread::Builder::new()
      .name("andromeda-lifecycle-render-test".to_string())
      .spawn(move || {
        let _ = LIFECYCLE_RENDER_THREAD_ID.set(std::thread::current().id());
        while let Ok((context, done)) = receiver.recv() {
          let _ = context.run(egui::RawInput::default(), |context| draw_plugins(context));
          let _ = done.send(());
        }
      })
      .expect("lifecycle render test thread");
    commands
  });
  let (done, finished) = std::sync::mpsc::channel();
  sender.send((context.clone(), done)).expect("lifecycle render command");
  finished.recv().expect("lifecycle render completion");
}

fn thread_id_from_short_lived_thread() -> std::thread::ThreadId {
  let (sender, receiver) = std::sync::mpsc::channel();
  std::thread::spawn(move || sender.send(std::thread::current().id()).unwrap())
    .join()
    .expect("thread-id fixture must finish");
  receiver.recv().expect("thread-id fixture must report")
}

fn lifecycle_render_thread_id() -> std::thread::ThreadId {
  *LIFECYCLE_RENDER_THREAD_ID.get().expect("lifecycle render owner")
}

unsafe fn fixture_getter<T>(record: &PluginRecord, name: &[u8]) -> T {
  let address = unsafe {
    GetProcAddress(
      windows::Win32::Foundation::HMODULE(record.module._handle as *mut std::ffi::c_void),
      PCSTR(name.as_ptr())
    )
  }
  .expect("fixture export");
  unsafe { std::mem::transmute_copy(&address) }
}

unsafe extern "C" fn mock_start(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
  MOCK_STARTS.fetch_add(1, Ordering::Relaxed);
  let host = unsafe { &*host };
  let message = AnStr {
    ptr: b"start".as_ptr(),
    len: 5
  };
  let log_status = host.log.map(|log| unsafe { log(host.session_context, 1, message) });
  let mut output = ptr::null();
  let query_status = host.query_interface.map(|query| unsafe {
    query(
      host.session_context,
      an_str("common.runtime"),
      ABI_MAJOR,
      0,
      size_of::<AnHeader>() as u32,
      &mut output
    )
  });
  if log_status != Some(AN_OK) || query_status != Some(AN_OK) || output.is_null() || context.is_null() {
    return AN_STATUS_FAULT;
  }
  MOCK_HOST_CALLS.fetch_add(2, Ordering::Relaxed);
  AN_OK
}

unsafe extern "C" fn start_failure_callback(_userdata: *mut c_void, _state: *const AnLifecycleStateV1) -> AnStatus {
  START_FAIL_CALLBACKS.fetch_add(1, Ordering::Relaxed);
  AN_OK
}

unsafe extern "C" fn mock_start_failure(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
  let host = unsafe { &*host };
  let mut output = ptr::null();
  let status = unsafe {
    host.query_interface.expect("query interface")(
      host.session_context,
      an_str("common.lifecycle"),
      ABI_MAJOR,
      0,
      size_of::<andromeda_abi::lifecycle::AnLifecycleV1>() as u32,
      &mut output
    )
  };
  if status != AN_OK || output.is_null() {
    return AN_STATUS_FAULT;
  }
  let lifecycle = unsafe { &*(output as *const andromeda_abi::lifecycle::AnLifecycleV1) };
  let mut subscription = AnSubscription::default();
  let subscribe_status = unsafe {
    lifecycle.subscribe.expect("subscribe")(
      host.session_context,
      Some(start_failure_callback),
      context,
      &mut subscription,
      size_of::<AnSubscription>() as u32
    )
  };
  if subscribe_status != AN_OK {
    return AN_STATUS_FAULT;
  }
  AN_STATUS_FAULT
}

unsafe extern "C" fn lifecycle_a_callback(_userdata: *mut c_void, _state: *const AnLifecycleStateV1) -> AnStatus {
  LIFECYCLE_A_CALLBACKS.fetch_add(1, Ordering::AcqRel);
  request_disable("mock.lifecycle.b");
  AN_OK
}

unsafe extern "C" fn lifecycle_b_callback(userdata: *mut c_void, _state: *const AnLifecycleStateV1) -> AnStatus {
  LIFECYCLE_B_CALLBACKS.fetch_add(1, Ordering::AcqRel);
  let host = unsafe { &*(userdata as *const AnHostV1) };
  let mut output = ptr::null();
  let status = unsafe {
    host.query_interface.expect("query interface")(
      host.session_context,
      an_str("common.runtime"),
      ABI_MAJOR,
      0,
      size_of::<AnHeader>() as u32,
      &mut output
    )
  };
  if status == AN_OK && !output.is_null() {
    LIFECYCLE_B_QUERY_OK.fetch_add(1, Ordering::AcqRel);
    AN_OK
  } else {
    AN_STATUS_FAULT
  }
}

unsafe extern "C" fn lifecycle_migration_callback(userdata: *mut c_void, state: *const AnLifecycleStateV1) -> AnStatus {
  if userdata.is_null() || state.is_null() {
    return AN_STATUS_FAULT;
  }
  let state = unsafe { &*state };
  let host = unsafe { &*(userdata as *const AnHostV1) };
  let mut output = ptr::null();
  let query_status = unsafe {
    host.query_interface.expect("query interface")(
      host.session_context,
      an_str("common.runtime"),
      ABI_MAJOR,
      0,
      size_of::<AnHeader>() as u32,
      &mut output
    )
  };
  let record = LIFECYCLE_MIGRATION_RECORD.get_or_init(|| Mutex::new(LifecycleMigrationRecord::default()));
  let mut record = record.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
  record.sessions.push(state.session_generation);
  record.threads.push(std::thread::current().id());
  record.sequences.push(state.sequence);
  record.readiness_bits.push(state.readiness_bits);
  record.capability_revisions.push(state.capability_revision);
  record.query_statuses.push(query_status);
  record.host_context = userdata as usize;
  if query_status == AN_OK && !output.is_null() {
    AN_OK
  } else {
    AN_STATUS_FAULT
  }
}

unsafe fn subscribe_lifecycle(
  context: *mut c_void,
  host: *const AnHostV1,
  callback: andromeda_abi::lifecycle::AnLifecycleCallbackFn
) -> AnStatus {
  let host = unsafe { &*host };
  let mut output = ptr::null();
  let status = unsafe {
    host.query_interface.expect("query interface")(
      host.session_context,
      an_str("common.lifecycle"),
      ABI_MAJOR,
      0,
      size_of::<andromeda_abi::lifecycle::AnLifecycleV1>() as u32,
      &mut output
    )
  };
  if status != AN_OK || output.is_null() {
    return status;
  }
  let lifecycle = unsafe { &*(output as *const andromeda_abi::lifecycle::AnLifecycleV1) };
  let mut subscription = AnSubscription::default();
  unsafe {
    lifecycle.subscribe.expect("subscribe")(
      host.session_context,
      Some(callback),
      context,
      &mut subscription,
      size_of::<AnSubscription>() as u32
    )
  }
}

unsafe extern "C" fn mock_start_lifecycle_a(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
  MOCK_STARTS.fetch_add(1, Ordering::Relaxed);
  unsafe { subscribe_lifecycle(context, host, lifecycle_a_callback) }
}

unsafe extern "C" fn mock_start_lifecycle_b(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
  MOCK_STARTS.fetch_add(1, Ordering::Relaxed);
  unsafe { subscribe_lifecycle(context, host, lifecycle_b_callback) }
}

unsafe extern "C" fn mock_start_lifecycle_migration(context: *mut c_void, host: *const AnHostV1) -> AnStatus {
  MOCK_STARTS.fetch_add(1, Ordering::Relaxed);
  unsafe { subscribe_lifecycle(context, host, lifecycle_migration_callback) }
}

unsafe extern "C" fn mock_frame(context: *mut c_void, _frame: u64, _scope: u64) -> AnStatus {
  MOCK_FRAMES.fetch_add(1, Ordering::Relaxed);
  let host = unsafe { &*(context as *const AnHostV1) };
  let message = AnStr {
    ptr: b"frame".as_ptr(),
    len: 5
  };
  let log_status = host.log.map(|log| unsafe { log(host.session_context, 2, message) });
  let mut output = ptr::null();
  let query_status = host.query_interface.map(|query| unsafe {
    query(
      host.session_context,
      an_str("ui.immediate"),
      ABI_MAJOR,
      0,
      size_of::<AnHeader>() as u32,
      &mut output
    )
  });
  MOCK_HOST_CALLS.fetch_add(2, Ordering::Relaxed);
  if BLOCK_FRAME.load(Ordering::Acquire) {
    let (state, wake) = FRAME_GATE.get_or_init(|| (Mutex::new((false, false)), Condvar::new()));
    let mut state = state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    state.0 = true;
    wake.notify_all();
    while !state.1 {
      state = wake.wait(state).unwrap_or_else(|poisoned| poisoned.into_inner());
    }
  }
  if MOCK_REENTRANT_DRAW.load(Ordering::Relaxed) {
    draw_plugins(&egui::Context::default());
  }
  if log_status != Some(AN_OK) || query_status != Some(AN_OK) || output.is_null() {
    return AN_STATUS_FAULT;
  }
  MOCK_FRAME_STATUS.load(Ordering::Relaxed)
}

unsafe extern "C" fn mock_stop(_context: *mut c_void, _reason: u32) -> AnStatus {
  MOCK_STOPS.fetch_add(1, Ordering::Relaxed);
  AN_OK
}

unsafe extern "C" fn mock_entry(
  requested_major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  MOCK_ENTRIES.fetch_add(1, Ordering::Relaxed);
  if requested_major != ABI_MAJOR {
    return AN_STATUS_VERSION;
  }
  if output.is_null() || capacity < size_of::<andromeda_abi::AnPluginV1>() as u32 {
    return andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL;
  }
  let raw = output.cast::<u8>();
  unsafe {
    ptr::write_unaligned(
      raw.cast::<AnHeader>(),
      AnHeader {
        struct_size: size_of::<andromeda_abi::AnPluginV1>() as u32,
        major: ABI_MAJOR,
        minor: ABI_MINOR
      }
    );
    ptr::write_unaligned(
      raw
        .add(offset_of!(andromeda_abi::AnPluginV1, plugin_context))
        .cast::<*mut c_void>(),
      host as *mut c_void
    );
    ptr::write_unaligned(
      raw
        .add(offset_of!(andromeda_abi::AnPluginV1, start))
        .cast::<Option<AnPluginStartFn>>(),
      Some(mock_start as AnPluginStartFn)
    );
    ptr::write_unaligned(
      raw
        .add(offset_of!(andromeda_abi::AnPluginV1, frame))
        .cast::<Option<AnPluginFrameFn>>(),
      Some(mock_frame as AnPluginFrameFn)
    );
    ptr::write_unaligned(
      raw
        .add(offset_of!(andromeda_abi::AnPluginV1, stop))
        .cast::<Option<AnPluginStopFn>>(),
      Some(mock_stop as AnPluginStopFn)
    );
  }
  AN_OK
}

unsafe extern "C" fn mock_entry_start_failure(
  requested_major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  let status = unsafe { mock_entry(requested_major, host, output, capacity) };
  if status == AN_OK {
    unsafe {
      (*output.cast::<andromeda_abi::AnPluginV1>()).start = Some(mock_start_failure);
    }
  }
  status
}

unsafe extern "C" fn mock_entry_lifecycle_a(
  requested_major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  let status = unsafe { mock_entry(requested_major, host, output, capacity) };
  if status == AN_OK {
    unsafe {
      (*output.cast::<andromeda_abi::AnPluginV1>()).start = Some(mock_start_lifecycle_a);
    }
  }
  status
}

unsafe extern "C" fn mock_entry_lifecycle_b(
  requested_major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  let status = unsafe { mock_entry(requested_major, host, output, capacity) };
  if status == AN_OK {
    unsafe {
      (*output.cast::<andromeda_abi::AnPluginV1>()).start = Some(mock_start_lifecycle_b);
    }
  }
  status
}

unsafe extern "C" fn mock_entry_lifecycle_migration(
  requested_major: u32,
  host: *const AnHeader,
  output: *mut c_void,
  capacity: u32
) -> AnStatus {
  let status = unsafe { mock_entry(requested_major, host, output, capacity) };
  if status == AN_OK {
    unsafe {
      (*output.cast::<andromeda_abi::AnPluginV1>()).start = Some(mock_start_lifecycle_migration);
    }
  }
  status
}

#[test]
fn pe_probe_rejects_non_pe_and_wrong_architecture() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let path = std::env::temp_dir().join("andromeda-plugin-not-pe.bin");
  fs::write(&path, b"not a pe").unwrap();
  assert!(validate_pe_amd64(&path).is_err());
  let _ = fs::remove_file(path);
}

#[test]
fn descriptor_prefix_rejects_truncated_callback_and_accepts_same_major_tail() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let mut output = AlignedOutput {
    descriptor: MaybeUninit::uninit(),
    canary: [0xA5; 16]
  };
  assert_eq!(
    unsafe {
      mock_entry(
        ABI_MAJOR,
        ptr::null(),
        output.descriptor.as_mut_ptr().cast(),
        size_of::<andromeda_abi::AnPluginV1>() as u32
      )
    },
    AN_OK
  );
  assert!(output.canary.iter().all(|byte| *byte == 0xA5));
  let raw = output.descriptor.as_mut_ptr().cast::<u8>();
  assert!(descriptor_from_raw(raw, size_of::<andromeda_abi::AnPluginV1>() as u32).is_ok());
  let short = offset_of!(andromeda_abi::AnPluginV1, stop) as u32;
  unsafe {
    ptr::write_unaligned(
      raw.cast::<AnHeader>(),
      AnHeader {
        struct_size: short,
        major: ABI_MAJOR,
        minor: ABI_MINOR
      }
    );
  }
  assert_eq!(
    descriptor_from_raw(raw, short).unwrap_err(),
    andromeda_abi::AN_STATUS_UNSUPPORTED
  );
}

#[test]
fn session_queries_revoke_and_game_requirements_fail_closed() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let session = create_session().expect("session creation");
  let mut output = ptr::null();
  with_callback_scope(session.id, CallbackKind::Frame, || {
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str("ui.immediate"),
          ABI_MAJOR,
          0,
          size_of::<AnHeader>() as u32,
          &mut output
        )
      },
      AN_OK
    );
    assert!(!output.is_null());
  });
  assert!(!required_interfaces_available(
    &session,
    &[RequiredInterface {
      name: "fixture.sandbox.table".to_string(),
      major: 1,
      min_minor: 0,
      min_size: size_of::<AnHeader>() as u32
    }]
  ));
  session.revoke();
  output = 1usize as *const c_void;
  assert_eq!(
    unsafe {
      host_query(
        session.context(),
        an_str("ui.immediate"),
        ABI_MAJOR,
        0,
        size_of::<AnHeader>() as u32,
        &mut output
      )
    },
    AN_STATUS_REVOKED
  );
  assert_eq!(
    output, 1usize as *const c_void,
    "denied calls must not write plugin output after revocation"
  );
}

#[test]
fn host_strings_are_bounded_and_strict_utf8() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let session = create_session().expect("session creation");
  let invalid = AnStr {
    ptr: [0xff].as_ptr(),
    len: 1
  };
  assert_eq!(
    unsafe { host_log(session.context(), 1, invalid) },
    AN_STATUS_INVALID_ARGUMENT
  );
  let too_large_bytes = vec![b'x'; MAX_HOST_STRING as usize + 1];
  let too_large = AnStr {
    ptr: too_large_bytes.as_ptr(),
    len: too_large_bytes.len() as u64
  };
  assert_eq!(
    unsafe { host_log(session.context(), 1, too_large) },
    AN_STATUS_INVALID_ARGUMENT
  );
  let mut output = 1usize as *const c_void;
  with_callback_scope(session.id, CallbackKind::Frame, || {
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          invalid,
          ABI_MAJOR,
          0,
          size_of::<AnHeader>() as u32,
          &mut output
        )
      },
      AN_STATUS_INVALID_ARGUMENT
    );
  });
  assert!(output.is_null());
}

#[test]
fn inventory_retains_manifest_discovery_failures_and_game_gating() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let root = std::env::temp_dir().join(format!(
    "andromeda-inventory-{}",
    NEXT_SESSION_ID.fetch_add(1, Ordering::Relaxed)
  ));
  let _ = fs::remove_dir_all(&root);
  fs::create_dir_all(&root).unwrap();
  fs::write(root.join("00-invalid.json"), b"not json").unwrap();
  fs::write(root.join("logo.png"), super::presentation::TEST_PNG).unwrap();
  fs::write(
    root.join("10-missing.json"),
    br#"{"id":"missing.plugin","name":"Missing","description":"Plugin description survives a load failure.","logo":"logo.png","games":[{"id":"game.alpha","name":"Alpha"}],"binary":"missing.dll","abi_major":1}"#
  )
  .unwrap();
  fs::write(
    root.join("20-duplicate-a.json"),
    br#"{"id":"duplicate.plugin","binary":"a.dll","abi_major":1}"#
  )
  .unwrap();
  fs::write(
    root.join("21-duplicate-b.json"),
    br#"{"id":"duplicate.plugin","binary":"b.dll","abi_major":1}"#
  )
  .unwrap();
  fs::write(
    root.join("30-bad-abi.json"),
    br#"{"id":"old.plugin","binary":"old.dll","abi_major":99}"#
  )
  .unwrap();

  load_worker(root.clone());
  let views = installed_plugins();
  assert_eq!(views.len(), 5);
  assert!(views.windows(2).all(|pair| pair[0].id <= pair[1].id));
  let invalid = views.iter().find(|view| view.id == "00-invalid.json").unwrap();
  assert_eq!(invalid.state, PluginState::Failed);
  assert!(!invalid.resident);
  let missing = views.iter().find(|view| view.id == "missing.plugin").unwrap();
  assert_eq!(missing.name, "Missing");
  assert_eq!(missing.game_support, "Alpha");
  assert_eq!(
    missing
      .logo
      .as_ref()
      .expect("discovered logo survives DLL failure")
      .size,
    [2, 1]
  );
  assert_eq!(
    missing.description.as_deref(),
    Some("Plugin description survives a load failure.")
  );
  assert_eq!(missing.state, PluginState::Failed);
  assert!(missing.detail.is_some());
  let duplicates = views
    .iter()
    .filter(|view| view.id == "duplicate.plugin")
    .collect::<Vec<_>>();
  assert_eq!(duplicates.len(), 2);
  assert!(duplicates
    .iter()
    .all(|duplicate| duplicate.state == PluginState::Incompatible));
  assert!(duplicates
    .iter()
    .all(|duplicate| duplicate.detail.as_deref().unwrap().contains("duplicate plugin id")));
  assert!(lock_manager().pending.is_empty());
  let bad_abi = views.iter().find(|view| view.id == "old.plugin").unwrap();
  assert_eq!(bad_abi.state, PluginState::Incompatible);
  assert_eq!(bad_abi.description, None, "older manifests need no presentation fields");
  assert!(bad_abi.logo.is_none());
  assert_eq!(bad_abi.game_support, "Game independent");

  let gated_id = format!("gated.plugin.{}", NEXT_SESSION_ID.load(Ordering::Relaxed));
  let mut gated = mock_candidate(&gated_id, 0x70);
  gated.manifest.games = Some(vec![GameConstraint {
    name: None,
    id: None,
    version: None,
    fingerprint: None
  }]);
  activate_candidate(gated);
  let gated_view = installed_plugins()
    .into_iter()
    .find(|view| view.id == gated_id)
    .unwrap();
  assert_eq!(gated_view.state, PluginState::Incompatible);
  assert_eq!(gated_view.detail.as_deref(), Some("game requirement unavailable"));
  assert!(!gated_view.state.is_loaded());
  assert!(gated_view.resident);

  fs::remove_dir_all(root).unwrap();
}

#[test]
fn active_frame_and_cooperative_disable_keep_module_and_stop_once() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  MOCK_STARTS.store(0, Ordering::Relaxed);
  MOCK_FRAMES.store(0, Ordering::Relaxed);
  MOCK_STOPS.store(0, Ordering::Relaxed);
  MOCK_FRAME_STATUS.store(AN_OK, Ordering::Relaxed);
  let id = format!("mock.lifecycle.{}", NEXT_SESSION_ID.load(Ordering::Relaxed));
  let session = create_session().expect("session creation");
  activate_candidate(LoadedCandidate {
    manifest: PluginManifest {
      id: id.clone(),
      binary: PathBuf::from("mock.dll"),
      abi_major: ABI_MAJOR,
      name: None,
      description: None,
      logo: None,
      required_interfaces: vec![RequiredInterface {
        name: "ui.immediate".to_string(),
        major: ABI_MAJOR,
        min_minor: 0,
        min_size: size_of::<AnHeader>() as u32
      }],
      games: None,
      fingerprint: None,
      version: None,
      hot_update: false,
      dependencies: std::collections::BTreeMap::new()
    },
    module: LoadedModule {
      _handle: 0x55,
      entry: EntryAddress(mock_entry as usize)
    },
    session: session.clone(),
    inventory_key: format!("test:{id}"),
    version: None,
    dependencies: std::collections::BTreeMap::new()
  });
  assert_eq!(MOCK_STARTS.load(Ordering::Relaxed), 1);
  let context = egui::Context::default();
  draw_real_frame(&context);
  assert_eq!(MOCK_FRAMES.load(Ordering::Relaxed), 1);
  assert_eq!(MOCK_HOST_CALLS.load(Ordering::Relaxed), 4);
  let view = installed_plugins()
    .into_iter()
    .find(|view| view.id == id)
    .expect("active inventory row");
  assert_eq!(view.state, PluginState::Loaded);
  assert!(view.state.is_loaded());
  assert!(view.resident);
  request_disable(&id);
  draw_real_frame(&context);
  assert_eq!(MOCK_STOPS.load(Ordering::Relaxed), 1);
  assert!(session.is_revoked());
  let message = AnStr {
    ptr: b"after-stop".as_ptr(),
    len: 10
  };
  assert_eq!(unsafe { host_log(session.context(), 1, message) }, AN_STATUS_REVOKED);
  let mut output = 1usize as *const c_void;
  assert_eq!(
    unsafe {
      host_query(
        session.context(),
        an_str("ui.immediate"),
        ABI_MAJOR,
        0,
        size_of::<AnHeader>() as u32,
        &mut output
      )
    },
    AN_STATUS_REVOKED
  );
  assert_eq!(
    output, 1usize as *const c_void,
    "denied calls must not write plugin output after stop"
  );
  let manager = lock_manager();
  let record = manager.plugins.get(&id).expect("disabled record retained");
  assert_eq!(record.lifecycle, Lifecycle::Disabled);
  assert_eq!(record.module._handle, 0x55);
  let view = manager
    .inventory
    .get(&format!("test:{id}"))
    .expect("disabled inventory row");
  assert_eq!(view.state, PluginState::Unloaded);
  assert!(view.resident);
}

#[test]
fn frame_failure_quarantines_without_stop() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  MOCK_STARTS.store(0, Ordering::Relaxed);
  MOCK_FRAMES.store(0, Ordering::Relaxed);
  MOCK_STOPS.store(0, Ordering::Relaxed);
  MOCK_FRAME_STATUS.store(AN_STATUS_FAULT, Ordering::Relaxed);
  let id = format!("mock.quarantine.{}", NEXT_SESSION_ID.load(Ordering::Relaxed));
  let session = create_session().expect("session creation");
  activate_candidate(LoadedCandidate {
    manifest: PluginManifest {
      id: id.clone(),
      binary: PathBuf::from("mock.dll"),
      abi_major: ABI_MAJOR,
      name: None,
      description: None,
      logo: None,
      required_interfaces: Vec::new(),
      games: None,
      fingerprint: None,
      version: None,
      hot_update: false,
      dependencies: std::collections::BTreeMap::new()
    },
    module: LoadedModule {
      _handle: 0x56,
      entry: EntryAddress(mock_entry as usize)
    },
    session: session.clone(),
    inventory_key: format!("test:{id}"),
    version: None,
    dependencies: std::collections::BTreeMap::new()
  });
  draw_real_frame(&egui::Context::default());
  assert_eq!(MOCK_FRAMES.load(Ordering::Relaxed), 1);
  assert_eq!(MOCK_STOPS.load(Ordering::Relaxed), 0);
  assert!(session.is_revoked());
  let manager = lock_manager();
  assert_eq!(manager.plugins.get(&id).unwrap().lifecycle, Lifecycle::Quarantined);
  MOCK_FRAME_STATUS.store(AN_OK, Ordering::Relaxed);
}

#[test]
fn start_failure_cancels_lifecycle_subscription_without_delivery() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  START_FAIL_CALLBACKS.store(0, Ordering::Relaxed);
  LIFECYCLE_A_CALLBACKS.store(0, Ordering::Relaxed);
  LIFECYCLE_B_CALLBACKS.store(0, Ordering::Relaxed);
  let id = format!("mock.start-failure.{}", NEXT_SESSION_ID.load(Ordering::Relaxed));
  let session = create_session().expect("session creation");
  let mut candidate = mock_candidate(&id, 0x57);
  candidate.module.entry = EntryAddress(mock_entry_start_failure as usize);
  candidate.session = session.clone();
  activate_candidate(candidate);
  assert_eq!(START_FAIL_CALLBACKS.load(Ordering::Acquire), 0);
  assert!(session.is_revoked());
  let manager = lock_manager();
  let record = manager.plugins.get(&id).expect("failed record retained");
  assert_eq!(record.lifecycle, Lifecycle::Quarantined);
  assert_eq!(record.stop_calls, 0);
}

#[cfg(windows)]
#[test]
fn fallible_session_binding_retains_failed_module_and_continues_discovery() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let Ok(source) = std::env::var("ANDROMEDA_PHASE2_PLUGIN_DIR") else {
    return;
  };
  let root = std::env::temp_dir().join(format!(
    "andromeda-phase2-binding-{}",
    NEXT_SESSION_ID.load(Ordering::Relaxed)
  ));
  fs::create_dir_all(&root).unwrap();
  fs::copy(
    PathBuf::from(&source).join("phase2_plugin.dll"),
    root.join("healthy.dll")
  )
  .unwrap();
  fs::write(
    root.join("00-failed.json"),
    br#"{"id":"andromeda.phase2.binding.failed","name":"binding failed","binary":"healthy.dll","abi_major":1}"#
  )
  .unwrap();
  fs::write(
    root.join("01-healthy.json"),
    br#"{"id":"andromeda.phase2.binding.healthy","name":"healthy","binary":"healthy.dll","abi_major":1}"#
  )
  .unwrap();
  fail_next_session_creation();
  let worker = std::thread::spawn(move || load_worker(root.clone()));
  worker
    .join()
    .expect("discovery worker must continue after session failure");
  let failed = installed_plugins()
    .into_iter()
    .find(|view| view.id == "andromeda.phase2.binding.failed")
    .expect("failed session inventory");
  assert_eq!(failed.state, PluginState::Failed);
  assert!(failed.resident);
  let healthy = installed_plugins()
    .into_iter()
    .find(|view| view.id == "andromeda.phase2.binding.healthy")
    .expect("healthy candidate inventory");
  assert!(healthy.resident);
  assert_eq!(lock_manager().pending.len(), 1);
}

#[test]
fn pending_disable_between_lifecycle_callbacks_stops_target_before_event_and_frame() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let mut a = mock_candidate("mock.lifecycle.a", 0x71);
  a.module.entry = EntryAddress(mock_entry_lifecycle_a as *const () as usize);
  let a_session = a.session.clone();
  let mut b = mock_candidate("mock.lifecycle.b", 0x72);
  b.module.entry = EntryAddress(mock_entry_lifecycle_b as *const () as usize);
  let b_session = b.session.clone();
  lock_manager().pending.extend([a, b]);
  draw_lifecycle_frame(&egui::Context::default());
  assert!(a_session.lifecycle_interest());
  assert_eq!(LIFECYCLE_A_CALLBACKS.load(Ordering::Acquire), 1);
  assert_eq!(LIFECYCLE_B_CALLBACKS.load(Ordering::Acquire), 0);
  let manager = lock_manager();
  let b_record = manager.plugins.get("mock.lifecycle.b").expect("disabled B record");
  assert_eq!(b_record.lifecycle, Lifecycle::Disabled);
  assert_eq!(b_record.frame_calls, 0);
  assert_eq!(b_record.stop_calls, 1);
  assert!(b_session.is_revoked());
}

fn mock_candidate(id: &str, handle: usize) -> LoadedCandidate {
  LoadedCandidate {
    manifest: PluginManifest {
      id: id.to_string(),
      binary: PathBuf::from("mock.dll"),
      abi_major: ABI_MAJOR,
      name: None,
      description: None,
      logo: None,
      required_interfaces: Vec::new(),
      games: None,
      fingerprint: None,
      version: None,
      hot_update: false,
      dependencies: std::collections::BTreeMap::new()
    },
    module: LoadedModule {
      _handle: handle,
      entry: EntryAddress(mock_entry as *const () as usize)
    },
    session: create_session().expect("session creation"),
    inventory_key: format!("test:{id}"),
    version: None,
    dependencies: std::collections::BTreeMap::new()
  }
}

fn require_lifecycle(candidate: &mut LoadedCandidate) {
  candidate.manifest.required_interfaces.push(RequiredInterface {
    name: "common.lifecycle".to_string(),
    major: andromeda_abi::lifecycle::LIFECYCLE_ABI_MAJOR,
    min_minor: 0,
    min_size: size_of::<andromeda_abi::lifecycle::AnLifecycleV1>() as u32
  });
}

#[test]
fn pending_lifecycle_consumer_activates_after_owner_replacement() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let mut bound = mock_candidate("mock.bound.lifecycle", 0x73);
  bound.module.entry = EntryAddress(mock_entry_lifecycle_b as *const () as usize);
  require_lifecycle(&mut bound);
  lock_manager().pending.push_back(bound);
  draw_lifecycle_frame(&egui::Context::default());
  let previous = lifecycle_render_thread_id();
  assert_eq!(MOCK_STARTS.load(Ordering::Acquire), 1);

  let mut pending = mock_candidate("mock.pending.lifecycle", 0x74);
  require_lifecycle(&mut pending);
  let pending_session = pending.session.clone();
  lock_manager().pending.push_back(pending);
  let replacement = std::thread::current().id();
  notify_render_owner_change(previous, replacement);
  let starts_before = MOCK_STARTS.load(Ordering::Acquire);
  let frames_before = MOCK_FRAMES.load(Ordering::Acquire);
  draw_real_frame(&egui::Context::default());

  assert_eq!(MOCK_STARTS.load(Ordering::Acquire), starts_before + 1);
  assert!(MOCK_FRAMES.load(Ordering::Acquire) > frames_before);
  assert_eq!(MOCK_STOPS.load(Ordering::Acquire), 0);
  assert!(!pending_session.is_revoked());
  let manager = lock_manager();
  let record = manager.plugins.get("mock.pending.lifecycle").expect("pending record");
  assert_eq!(record.lifecycle, Lifecycle::Active);
  assert!(!record.restart_required);
  assert!(record.frame_calls > 0);
  assert_eq!(record.stop_calls, 0);
}

#[test]
fn pending_optional_lifecycle_consumer_activates_after_owner_replacement() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let mut bound = mock_candidate("mock.bound.optional.lifecycle", 0x76);
  bound.module.entry = EntryAddress(mock_entry_lifecycle_b as *const () as usize);
  assert!(bound.manifest.required_interfaces.is_empty());
  lock_manager().pending.push_back(bound);
  draw_lifecycle_frame(&egui::Context::default());
  let previous = lifecycle_render_thread_id();
  assert_eq!(MOCK_ENTRIES.load(Ordering::Acquire), 1);
  assert_eq!(MOCK_STARTS.load(Ordering::Acquire), 1);
  assert_eq!(LIFECYCLE_B_CALLBACKS.load(Ordering::Acquire), 1);

  let mut pending = mock_candidate("mock.pending.optional.lifecycle", 0x77);
  pending.module.entry = EntryAddress(mock_entry_lifecycle_b as *const () as usize);
  assert!(pending.manifest.required_interfaces.is_empty());
  let pending_session = pending.session.clone();
  lock_manager().pending.push_back(pending);
  notify_render_owner_change(previous, std::thread::current().id());

  let entries_before = MOCK_ENTRIES.load(Ordering::Acquire);
  let starts_before = MOCK_STARTS.load(Ordering::Acquire);
  let frames_before = MOCK_FRAMES.load(Ordering::Acquire);
  let callbacks_before = LIFECYCLE_B_CALLBACKS.load(Ordering::Acquire);
  let stops_before = MOCK_STOPS.load(Ordering::Acquire);
  draw_real_frame(&egui::Context::default());
  assert_eq!(MOCK_ENTRIES.load(Ordering::Acquire), entries_before + 1);
  assert_eq!(MOCK_STARTS.load(Ordering::Acquire), starts_before + 1);
  assert!(MOCK_FRAMES.load(Ordering::Acquire) > frames_before);
  assert!(LIFECYCLE_B_CALLBACKS.load(Ordering::Acquire) > callbacks_before);
  assert!(LIFECYCLE_B_QUERY_OK.load(Ordering::Acquire) > 0);
  assert_eq!(MOCK_STOPS.load(Ordering::Acquire), stops_before);
  assert!(!pending_session.is_revoked());
  {
    let manager = lock_manager();
    let record = manager
      .plugins
      .get("mock.pending.optional.lifecycle")
      .expect("optional pending record");
    assert_eq!(record.lifecycle, Lifecycle::Active);
    assert!(!record.restart_required);
    assert!(record.frame_calls > 0);
    assert_eq!(record.stop_calls, 0);
  }

  let mut later = mock_candidate("mock.later.optional.lifecycle", 0x78);
  later.module.entry = EntryAddress(mock_entry_lifecycle_b as *const () as usize);
  assert!(later.manifest.required_interfaces.is_empty());
  let later_session = later.session.clone();
  lock_manager().pending.push_back(later);
  draw_real_frame(&egui::Context::default());
  assert_eq!(MOCK_ENTRIES.load(Ordering::Acquire), entries_before + 2);
  assert_eq!(MOCK_STARTS.load(Ordering::Acquire), starts_before + 2);
  assert!(MOCK_FRAMES.load(Ordering::Acquire) > frames_before);
  assert!(LIFECYCLE_B_CALLBACKS.load(Ordering::Acquire) > callbacks_before);
  assert!(LIFECYCLE_B_QUERY_OK.load(Ordering::Acquire) > 0);
  assert_eq!(MOCK_STOPS.load(Ordering::Acquire), stops_before);
  assert!(!later_session.is_revoked());
  let manager = lock_manager();
  let record = manager
    .plugins
    .get("mock.later.optional.lifecycle")
    .expect("later optional pending record");
  assert_eq!(record.lifecycle, Lifecycle::Active);
  assert!(!record.restart_required);
  assert!(record.frame_calls > 0);
  assert_eq!(record.stop_calls, 0);
}

#[cfg(windows)]
fn run_phase2_child(filter: &str, variable: Option<&str>) -> std::process::Output {
  let executable = std::env::current_exe().expect("current test executable");
  println!("PHASE2_CHILD_COMMAND={:?} {:?} --exact --nocapture", executable, filter);
  let mut command = std::process::Command::new(&executable);
  command
    .arg(filter)
    .arg("--exact")
    .arg("--nocapture")
    .env_remove("ANDROMEDA_PHASE2_PREINIT_CHILD")
    .env_remove("ANDROMEDA_PHASE2_PUBLICATION_CHILD");
  if let Some(variable) = variable {
    command.env(variable, "1");
  }
  command.output().expect("spawn phase2 child")
}

#[cfg(windows)]
fn phase2_child_proof(output: &std::process::Output, body_marker: &str) -> Result<(), String> {
  let stdout = String::from_utf8_lossy(&output.stdout);
  let stderr = String::from_utf8_lossy(&output.stderr);
  let combined = format!("{stdout}{stderr}");
  if !output.status.success() {
    return Err(format!("child exited unsuccessfully: {}", output.status));
  }
  if !combined.contains("running 1 test") {
    return Err("child did not run exactly one test".to_string());
  }
  if !combined.contains("test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured;") {
    return Err("child did not report one passing test".to_string());
  }
  if combined.matches(body_marker).count() != 1 {
    return Err("child body completion marker was not unique".to_string());
  }
  Ok(())
}

#[cfg(windows)]
fn print_phase2_child_capture(output: &std::process::Output) {
  println!("PHASE2_CHILD_STDOUT_BEGIN");
  print!("{}", String::from_utf8_lossy(&output.stdout));
  println!("PHASE2_CHILD_STDOUT_END");
  println!("PHASE2_CHILD_STDERR_BEGIN");
  print!("{}", String::from_utf8_lossy(&output.stderr));
  println!("PHASE2_CHILD_STDERR_END");
}

#[cfg(windows)]
fn require_phase2_child_proof(output: &std::process::Output, body_marker: &str, done_marker: &str) {
  print_phase2_child_capture(output);
  phase2_child_proof(output, body_marker).unwrap_or_else(|error| panic!("invalid child proof: {error}"));
  println!("{done_marker}");
}

#[cfg(windows)]
#[test]
fn phase2_completion_before_host_init_is_retained_only_in_a_fresh_child() {
  if std::env::var_os("ANDROMEDA_PHASE2_PREINIT_CHILD").is_some() {
    let session = LifecycleRuntime::new()
      .open_session(0xfeed_0001)
      .expect("pre-init lifecycle session");
    crate::ui::report_frame_completion(crate::ui::FrameCompletion::Skipped);
    crate::ui::report_frame_completion(crate::ui::FrameCompletion::Error);
    assert_eq!(session.snapshot().unwrap().readiness_bits, 0);

    let mut candidate = mock_candidate("mock.preinit.lifecycle", 0x75);
    candidate.module.entry = EntryAddress(mock_entry_lifecycle_b as *const () as usize);
    require_lifecycle(&mut candidate);
    lock_manager().pending.push_back(candidate);
    crate::ui::report_frame_completion(crate::ui::FrameCompletion::Completed);
    let before_init = session.snapshot().expect("render fact before host init");
    assert_eq!(
      before_init.readiness_bits,
      andromeda_abi::lifecycle::AN_LIFECYCLE_RENDER_AVAILABLE
    );
    draw_lifecycle_frame(&egui::Context::default());
    assert_eq!(MOCK_STARTS.load(Ordering::Acquire), 0);
    assert_eq!(LIFECYCLE_B_CALLBACKS.load(Ordering::Acquire), 0);
    assert_eq!(lock_manager().pending.len(), 1);

    super::initialize_test_host();
    let after_init = session.snapshot().expect("host init after retained render fact");
    assert_eq!(
      after_init.readiness_bits,
      andromeda_abi::lifecycle::AN_LIFECYCLE_HOST_INIT_COMPLETE |
        andromeda_abi::lifecycle::AN_LIFECYCLE_RENDER_AVAILABLE
    );
    draw_lifecycle_frame(&egui::Context::default());
    assert_eq!(MOCK_STARTS.load(Ordering::Acquire), 1);
    assert_eq!(LIFECYCLE_B_CALLBACKS.load(Ordering::Acquire), 1);
    assert_eq!(lock_manager().pending.len(), 0);
    println!("PHASE2_CHILD_BODY_DONE=preinit");
    return;
  }

  let output = run_phase2_child(
    "plugins::loader::tests::phase2_completion_before_host_init_is_retained_only_in_a_fresh_child",
    Some("ANDROMEDA_PHASE2_PREINIT_CHILD")
  );
  require_phase2_child_proof(&output, "PHASE2_CHILD_BODY_DONE=preinit", "PHASE2_CHILD_DONE=preinit");
}

#[cfg(windows)]
#[test]
fn phase2_publication_coordinator_concurrent_child_retains_latest_bits_and_revision() {
  if std::env::var_os("ANDROMEDA_PHASE2_PUBLICATION_CHILD").is_some() {
    let coordinator = Arc::new(crate::host_publication::new_test_coordinator());
    let barrier = Arc::new(std::sync::Barrier::new(8));
    let workers = (0..8)
      .map(|_| {
        let coordinator = coordinator.clone();
        let barrier = barrier.clone();
        std::thread::spawn(move || {
          barrier.wait();
          coordinator
            .publish_capability_change()
            .expect("concurrent capability publication")
        })
      })
      .collect::<Vec<_>>();
    let mut revisions = workers
      .into_iter()
      .map(|worker| worker.join().unwrap())
      .collect::<Vec<_>>();
    revisions.sort_unstable();
    assert_eq!(revisions, (1..=8).collect::<Vec<_>>());

    let milestone_barrier = Arc::new(std::sync::Barrier::new(8));
    let milestone_workers = (0..8)
      .map(|_| {
        let coordinator = coordinator.clone();
        let barrier = milestone_barrier.clone();
        std::thread::spawn(move || {
          barrier.wait();
          assert_eq!(
            coordinator.publish_milestone(
              andromeda_abi::lifecycle::AN_LIFECYCLE_HOST_INIT_COMPLETE |
                andromeda_abi::lifecycle::AN_LIFECYCLE_RENDER_AVAILABLE
            ),
            AN_OK
          );
        })
      })
      .collect::<Vec<_>>();
    for worker in milestone_workers {
      worker.join().unwrap();
    }

    let session = LifecycleRuntime::new()
      .open_session(0xfeed_0002)
      .expect("publication snapshot session");
    let before_noop = session.snapshot().expect("publication snapshot");
    assert_eq!(before_noop.capability_revision, 8);
    assert_eq!(
      before_noop.readiness_bits,
      andromeda_abi::lifecycle::AN_LIFECYCLE_HOST_INIT_COMPLETE |
        andromeda_abi::lifecycle::AN_LIFECYCLE_RENDER_AVAILABLE
    );
    assert_eq!(
      coordinator.publish_milestone(andromeda_abi::lifecycle::AN_LIFECYCLE_RENDER_AVAILABLE),
      AN_OK
    );
    let after_noop = session.snapshot().expect("no-op publication snapshot");
    assert_eq!(after_noop.sequence, before_noop.sequence);
    assert_eq!(after_noop.capability_revision, before_noop.capability_revision);

    assert_eq!(coordinator.publish_capability_change().unwrap(), 9);
    let latest = session.snapshot().expect("latest publication snapshot");
    assert_eq!(latest.capability_revision, 9);
    assert_eq!(
      latest.readiness_bits,
      andromeda_abi::lifecycle::AN_LIFECYCLE_HOST_INIT_COMPLETE |
        andromeda_abi::lifecycle::AN_LIFECYCLE_RENDER_AVAILABLE
    );
    println!("PHASE2_CHILD_BODY_DONE=publication");
    return;
  }

  let output = run_phase2_child(
    "plugins::loader::tests::phase2_publication_coordinator_concurrent_child_retains_latest_bits_and_revision",
    Some("ANDROMEDA_PHASE2_PUBLICATION_CHILD")
  );
  require_phase2_child_proof(
    &output,
    "PHASE2_CHILD_BODY_DONE=publication",
    "PHASE2_CHILD_DONE=publication"
  );
}

#[cfg(windows)]
#[test]
fn phase2_child_proof_rejects_zero_test_negative_control() {
  let output = run_phase2_child(
    "plugins::loader::tests::phase2_child_proof_filter_that_does_not_exist",
    None
  );
  print_phase2_child_capture(&output);
  assert!(
    phase2_child_proof(&output, "PHASE2_CHILD_BODY_DONE=negative").is_err(),
    "zero-test child output must not satisfy the positive proof helper"
  );
  let combined = format!(
    "{}{}",
    String::from_utf8_lossy(&output.stdout),
    String::from_utf8_lossy(&output.stderr)
  );
  assert!(combined.contains("running 0 tests"));
  assert!(combined.contains("test result: ok. 0 passed;"));
  println!("PHASE2_CHILD_ZERO_TEST_REJECTED=1");
}

#[test]
fn reentrant_draw_is_rejected_while_dispatching() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  activate_candidate(mock_candidate("mock.reentrant", 0x62));
  MOCK_REENTRANT_DRAW.store(true, Ordering::Relaxed);
  draw_real_frame(&egui::Context::default());
  assert_eq!(MOCK_FRAMES.load(Ordering::Relaxed), 1);
  assert_eq!(
    lock_manager().plugins.get("mock.reentrant").unwrap().lifecycle,
    Lifecycle::Active
  );
}

#[cfg(windows)]
#[test]
fn common_tables_operate_on_real_process_memory_and_module_image() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let session = create_session().expect("session creation");
  let mut memory_ptr = ptr::null();
  with_callback_scope(session.id, CallbackKind::Frame, || {
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str("common.memory"),
          ABI_MAJOR,
          0,
          size_of::<AnHeader>() as u32,
          &mut memory_ptr
        )
      },
      AN_OK
    );
  });
  let memory = unsafe { &*(memory_ptr as *const AnMemoryV1) };
  let mut short_memory = andromeda_abi::AnMemoryRegionV1 {
    header: AnHeader {
      struct_size: 0xA5A5_A5A5,
      major: 0xA5A5_A5A5,
      minor: 0xA5A5_A5A5
    },
    base: 0xA5A5_A5A5_A5A5_A5A5,
    size: 0xA5A5_A5A5_A5A5_A5A5,
    protection: 0xA5A5_A5A5,
    state: 0xA5A5_A5A5,
    kind: 0xA5A5_A5A5,
    reserved: 0xA5A5_A5A5
  };
  let short_memory_before = short_memory;
  assert_eq!(
    unsafe {
      (memory.query.unwrap())(
        session.context(),
        1,
        &mut short_memory,
        (size_of::<andromeda_abi::AnMemoryRegionV1>() - 1) as u32
      )
    },
    andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL
  );
  assert_eq!(short_memory.header.struct_size, short_memory_before.header.struct_size);
  assert_eq!(short_memory.header.major, short_memory_before.header.major);
  assert_eq!(short_memory.header.minor, short_memory_before.header.minor);
  assert_eq!(short_memory.base, short_memory_before.base);
  assert_eq!(short_memory.size, short_memory_before.size);
  assert_eq!(short_memory.protection, short_memory_before.protection);
  assert_eq!(short_memory.state, short_memory_before.state);
  assert_eq!(short_memory.kind, short_memory_before.kind);
  assert_eq!(short_memory.reserved, short_memory_before.reserved);
  let mut incompatible = 1usize as *const c_void;
  with_callback_scope(session.id, CallbackKind::Frame, || {
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str("common.memory"),
          ABI_MAJOR,
          0,
          (size_of::<AnMemoryV1>() + 1) as u32,
          &mut incompatible
        )
      },
      AN_STATUS_VERSION
    );
  });
  assert!(incompatible.is_null());
  let mut target = [1u8; 8];
  let address = target.as_mut_ptr() as u64;
  let mut region = MaybeUninit::<andromeda_abi::AnMemoryRegionV1>::uninit();
  assert_eq!(
    unsafe {
      (memory.query.unwrap())(
        session.context(),
        address,
        region.as_mut_ptr(),
        size_of::<andromeda_abi::AnMemoryRegionV1>() as u32
      )
    },
    AN_OK
  );
  let mut read_back = [0u8; 4];
  let mut transferred = 0u64;
  assert_eq!(
    unsafe {
      (memory.read.unwrap())(
        session.context(),
        address,
        read_back.as_mut_ptr(),
        read_back.len() as u64,
        &mut transferred
      )
    },
    AN_OK
  );
  assert_eq!(transferred, 4);
  assert_eq!(read_back, [1; 4]);
  assert_eq!(
    unsafe { (memory.write.unwrap())(session.context(), address, [9u8, 8].as_ptr(), 2, &mut transferred) },
    AN_OK
  );
  assert_eq!(transferred, 2);
  assert_eq!(&target[..2], &[9, 8]);

  let mut scan_ptr = ptr::null();
  with_callback_scope(session.id, CallbackKind::Frame, || {
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str("common.scan"),
          ABI_MAJOR,
          0,
          size_of::<AnHeader>() as u32,
          &mut scan_ptr
        )
      },
      AN_OK
    );
  });
  let scan = unsafe { &*(scan_ptr as *const AnScanV1) };
  let mut module = MaybeUninit::<andromeda_abi::AnModuleV1>::uninit();
  assert_eq!(
    unsafe {
      (scan.module_open.unwrap())(
        session.context(),
        AnStr::default(),
        module.as_mut_ptr(),
        size_of::<andromeda_abi::AnModuleV1>() as u32
      )
    },
    AN_OK
  );
  let mut short_module = andromeda_abi::AnModuleV1 {
    header: AnHeader {
      struct_size: 0xA5A5_A5A5,
      major: 0xA5A5_A5A5,
      minor: 0xA5A5_A5A5
    },
    handle: 0xA5A5_A5A5_A5A5_A5A5,
    generation: 0xA5A5_A5A5_A5A5_A5A5,
    base: 0xA5A5_A5A5_A5A5_A5A5,
    size: 0xA5A5_A5A5_A5A5_A5A5,
    timestamp: 0xA5A5_A5A5,
    machine: 0xA5A5_A5A5,
    sha256: [0xA5; 32]
  };
  let short_module_before = short_module;
  assert_eq!(
    unsafe {
      (scan.module_open.unwrap())(
        session.context(),
        AnStr::default(),
        &mut short_module,
        (size_of::<andromeda_abi::AnModuleV1>() - 1) as u32
      )
    },
    andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL
  );
  assert_eq!(short_module.header.struct_size, short_module_before.header.struct_size);
  assert_eq!(short_module.header.major, short_module_before.header.major);
  assert_eq!(short_module.header.minor, short_module_before.header.minor);
  assert_eq!(short_module.handle, short_module_before.handle);
  assert_eq!(short_module.generation, short_module_before.generation);
  assert_eq!(short_module.base, short_module_before.base);
  assert_eq!(short_module.size, short_module_before.size);
  assert_eq!(short_module.timestamp, short_module_before.timestamp);
  assert_eq!(short_module.machine, short_module_before.machine);
  assert_eq!(short_module.sha256, short_module_before.sha256);
  let module_raw = module.as_ptr().cast::<u8>();
  let handle = unsafe {
    ptr::read_unaligned(
      module_raw
        .add(offset_of!(andromeda_abi::AnModuleV1, handle))
        .cast::<u64>()
    )
  };
  let generation = unsafe {
    ptr::read_unaligned(
      module_raw
        .add(offset_of!(andromeda_abi::AnModuleV1, generation))
        .cast::<u64>()
    )
  };
  let pattern = [b'M', b'Z'];
  let mask = [1u8, 1u8];
  let mut results = [0u64; 1];
  let mut count = 0u32;
  assert_eq!(
    unsafe {
      (scan.scan.unwrap())(
        session.context(),
        handle,
        generation,
        0,
        4096,
        pattern.as_ptr(),
        mask.as_ptr(),
        2,
        1,
        results.as_mut_ptr(),
        1,
        &mut count
      )
    },
    AN_OK
  );
  assert_eq!(count, 1);
  let mut count_error_results = [0xA5A5_A5A5_A5A5_A5A5_u64; 2];
  let count_error_before = count_error_results;
  let mut observed = 0u32;
  let count_status = unsafe {
    (scan.scan.unwrap())(
      session.context(),
      handle,
      generation,
      0,
      4096,
      pattern.as_ptr(),
      mask.as_ptr(),
      2,
      2,
      count_error_results.as_mut_ptr(),
      count_error_results.len() as u32,
      &mut observed
    )
  };
  assert_eq!(count_status, andromeda_abi::AN_STATUS_NOT_FOUND);
  assert_eq!(observed, 1);
  assert_eq!(count_error_results, count_error_before);
  assert_eq!(
    unsafe { (scan.module_close.unwrap())(session.context(), handle, generation) },
    AN_OK
  );
  assert_eq!(
    unsafe { (scan.module_close.unwrap())(session.context(), handle, generation) },
    AN_STATUS_STALE
  );
  session.revoke();
  assert_eq!(
    unsafe { (memory.read.unwrap())(session.context(), address, read_back.as_mut_ptr(), 1, &mut transferred) },
    AN_STATUS_REVOKED
  );
}

#[cfg(windows)]
#[test]
fn staged_example_dlls_negotiate_through_real_egui_frames() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let Ok(directory) = std::env::var("ANDROMEDA_TEST_PLUGIN_DIR") else {
    return;
  };

  let loader_thread = std::thread::spawn(move || load_worker(PathBuf::from(directory)));
  loader_thread
    .join()
    .expect("plugin loader worker test thread must finish");

  let context = egui::Context::default();
  draw_real_frame(&context);
  {
    let manager = lock_manager();
    for id in ["andromeda.example.c", "andromeda.example.rust"] {
      let record = manager.plugins.get(id).expect("staged example plugin record");
      assert_eq!(record.lifecycle, Lifecycle::Active, "{id} should negotiate and start");
      assert_eq!(record.frame_calls, 1, "{id} should receive one real egui frame");
    }
  }
  let (reads, writes, opens, closes, scans) = crate::plugins::common_api::test_counters();
  assert!(reads >= 2, "both DLLs must perform common.memory reads; got {reads}");
  assert!(writes >= 2, "both DLLs must perform common.memory writes; got {writes}");
  assert!(opens >= 2, "both DLLs must open the main module; got {opens}");
  assert!(closes >= 2, "both DLLs must close the main module; got {closes}");
  assert!(scans >= 2, "both DLLs must scan the main module; got {scans}");
  for id in ["andromeda.example.c", "andromeda.example.rust"] {
    let view = installed_plugins()
      .into_iter()
      .find(|view| view.id == id)
      .expect("active inventory row");
    assert_eq!(view.state, PluginState::Loaded, "{id} inventory state");
    assert!(view.state.is_loaded());
    assert!(view.resident);
  }

  request_disable("andromeda.example.c");
  request_disable("andromeda.example.rust");
  draw_real_frame(&context);
  let stopped_frames = {
    let manager = lock_manager();
    ["andromeda.example.c", "andromeda.example.rust"].map(|id| {
      let record = manager.plugins.get(id).expect("disabled example plugin record");
      assert_eq!(record.lifecycle, Lifecycle::Disabled);
      assert_eq!(record.stop_calls, 1, "{id} should stop exactly once");
      record.frame_calls
    })
  };
  for id in ["andromeda.example.c", "andromeda.example.rust"] {
    let view = installed_plugins()
      .into_iter()
      .find(|view| view.id == id)
      .expect("disabled inventory row");
    assert_eq!(view.state, PluginState::Unloaded, "{id} inventory state");
    assert!(!view.state.is_loaded());
    assert!(view.resident);
  }
  draw_real_frame(&context);
  let manager = lock_manager();
  for (id, frame_calls) in [
    ("andromeda.example.c", stopped_frames[0]),
    ("andromeda.example.rust", stopped_frames[1])
  ] {
    assert_eq!(
      manager.plugins.get(id).unwrap().frame_calls,
      frame_calls,
      "{id} must not frame after disable"
    );
  }
}

#[cfg(windows)]
#[test]
fn phase2_standard_c_fixture_runs_lifecycle_through_manager() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let Ok(directory) = std::env::var("ANDROMEDA_PHASE2_PLUGIN_DIR") else {
    return;
  };
  load_worker(PathBuf::from(directory));
  let context = egui::Context::default();
  draw_lifecycle_frame(&context);
  crate::ui::report_frame_completion(crate::ui::FrameCompletion::Skipped);
  crate::ui::report_frame_completion(crate::ui::FrameCompletion::Error);
  draw_lifecycle_frame(&context);
  crate::ui::report_frame_completion(crate::ui::FrameCompletion::Completed);
  draw_lifecycle_frame(&context);
  {
    let manager = lock_manager();
    let record = manager
      .plugins
      .get("andromeda.phase2.lifecycle.c")
      .expect("phase2 fixture record");
    assert_eq!(record.lifecycle, Lifecycle::Active);
    assert_eq!(record.frame_calls, 3);
    let callbacks: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(record, b"phase2_fixture_callbacks\0") };
    let readiness: unsafe extern "C" fn() -> u64 = unsafe { fixture_getter(record, b"phase2_fixture_readiness\0") };
    let ui_violation: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(record, b"phase2_fixture_ui_violation\0") };
    let cached_ui_status: unsafe extern "C" fn() -> AnStatus =
      unsafe { fixture_getter(record, b"phase2_fixture_cached_ui_status\0") };
    let ui_callback_entries: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(record, b"phase2_fixture_ui_callback_entries\0") };
    let entry_calls: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(record, b"phase2_fixture_entry_calls\0") };
    let start_calls: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(record, b"phase2_fixture_start_calls\0") };
    let callback_entries: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(record, b"phase2_fixture_callback_entries\0") };
    let forbidden_entries: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(record, b"phase2_fixture_forbidden_callback_entries\0") };
    let forbidden_start_entries: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(record, b"phase2_fixture_forbidden_start_entries\0") };
    let event_before_frame: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(record, b"phase2_fixture_event_before_frame\0") };
    let entry_status: unsafe extern "C" fn() -> AnStatus =
      unsafe { fixture_getter(record, b"phase2_fixture_entry_lifecycle_status\0") };
    let start_status: unsafe extern "C" fn() -> AnStatus =
      unsafe { fixture_getter(record, b"phase2_fixture_start_subscription_status\0") };
    let entry_thread: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(record, b"phase2_fixture_entry_thread\0") };
    let start_thread: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(record, b"phase2_fixture_start_thread\0") };
    let entry_order: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(record, b"phase2_fixture_entry_order\0") };
    let start_order: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(record, b"phase2_fixture_start_order\0") };
    let event_order: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(record, b"phase2_fixture_event_order\0") };
    let first_frame_order: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(record, b"phase2_fixture_first_frame_order\0") };
    let callback_thread: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(record, b"phase2_fixture_callback_thread\0") };
    let frame_thread: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(record, b"phase2_fixture_frame_thread\0") };
    assert_eq!(unsafe { callbacks() }, 2);
    assert_eq!(unsafe { callback_entries() }, 2);
    assert_eq!(unsafe { entry_calls() }, 1);
    assert_eq!(unsafe { start_calls() }, 1);
    assert_eq!(unsafe { entry_status() }, AN_OK);
    assert_eq!(unsafe { start_status() }, AN_OK);
    assert_eq!(unsafe { event_before_frame() }, 1);
    assert_eq!(unsafe { forbidden_entries() }, 0);
    assert_eq!(unsafe { forbidden_start_entries() }, 0);
    assert_eq!(unsafe { entry_thread() }, unsafe { start_thread() });
    assert!(unsafe { entry_order() } < unsafe { start_order() });
    assert!(unsafe { start_order() } < unsafe { event_order() });
    assert!(unsafe { event_order() } < unsafe { first_frame_order() });
    assert_eq!(unsafe { readiness() }, 3);
    assert_eq!(unsafe { cached_ui_status() }, AN_STATUS_STALE);
    assert_eq!(unsafe { ui_violation() }, 0);
    assert_eq!(unsafe { callback_thread() }, unsafe { frame_thread() });
    assert_eq!(unsafe { ui_callback_entries() }, 0);
  }
  {
    let manager = lock_manager();
    let record = manager
      .plugins
      .get("andromeda.phase2.failed.c")
      .expect("failed-start fixture record");
    assert_eq!(record.lifecycle, Lifecycle::Quarantined);
    assert_eq!(record.frame_calls, 0);
    assert_eq!(record.stop_calls, 0);
    let callbacks: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(record, b"phase2_fixture_callbacks\0") };
    assert_eq!(unsafe { callbacks() }, 0);
  }
  {
    let manager = lock_manager();
    let record = manager
      .plugins
      .get("andromeda.phase2.callback-fail.c")
      .expect("callback-failure fixture record");
    assert_eq!(record.lifecycle, Lifecycle::Quarantined);
    assert!(record.session.is_revoked());
    assert_eq!(record.frame_calls, 0);
    assert_eq!(record.stop_calls, 0);
    let callbacks: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(record, b"phase2_fixture_callbacks\0") };
    let callback_entries: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(record, b"phase2_fixture_callback_entries\0") };
    let forbidden_entries: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(record, b"phase2_fixture_forbidden_callback_entries\0") };
    let forbidden_start_entries: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(record, b"phase2_fixture_forbidden_start_entries\0") };
    assert_eq!(unsafe { callbacks() }, 1);
    assert_eq!(unsafe { callback_entries() }, 1);
    assert_eq!(unsafe { forbidden_entries() }, 0);
    assert_eq!(unsafe { forbidden_start_entries() }, 0);
  }
  {
    let manager = lock_manager();
    let record = manager
      .plugins
      .get("andromeda.phase2.control.c")
      .expect("healthy control fixture record");
    assert_eq!(record.lifecycle, Lifecycle::Active);
    assert_eq!(record.frame_calls, 3);
    let callbacks: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(record, b"phase2_fixture_callbacks\0") };
    assert_eq!(unsafe { callbacks() }, 2);
  }
  let capability_revision = crate::host_publication::publish_test_capability_change().expect("capability revision");
  assert!(capability_revision > 0);
  draw_lifecycle_frame(&context);
  {
    let manager = lock_manager();
    let record = manager
      .plugins
      .get("andromeda.phase2.lifecycle.c")
      .expect("healthy fixture after capability update");
    let callbacks: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(record, b"phase2_fixture_callbacks\0") };
    assert_eq!(unsafe { callbacks() }, 3);
    let failed = manager
      .plugins
      .get("andromeda.phase2.failed.c")
      .expect("failed fixture after capability update");
    let failed_callbacks: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(failed, b"phase2_fixture_callbacks\0") };
    assert_eq!(unsafe { failed_callbacks() }, 0);
    assert_eq!(failed.frame_calls, 0);
    let failed_callback_entries: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(failed, b"phase2_fixture_callback_entries\0") };
    assert_eq!(unsafe { failed_callback_entries() }, 0);
    let callback_fail = manager
      .plugins
      .get("andromeda.phase2.callback-fail.c")
      .expect("failed callback fixture after capability update");
    let callback_fail_callbacks: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(callback_fail, b"phase2_fixture_callbacks\0") };
    assert_eq!(unsafe { callback_fail_callbacks() }, 1);
    assert_eq!(callback_fail.frame_calls, 0);
    let control = manager
      .plugins
      .get("andromeda.phase2.control.c")
      .expect("healthy control after capability update");
    assert_eq!(control.lifecycle, Lifecycle::Active);
    assert_eq!(control.frame_calls, 4);
    let control_callbacks: unsafe extern "C" fn() -> u32 =
      unsafe { fixture_getter(control, b"phase2_fixture_callbacks\0") };
    assert_eq!(unsafe { control_callbacks() }, 3);
  }
  request_disable("andromeda.phase2.lifecycle.c");
  let post_stop_revision =
    crate::host_publication::publish_test_capability_change().expect("post-stop capability revision");
  assert!(post_stop_revision > capability_revision);
  draw_lifecycle_frame(&context);
  draw_lifecycle_frame(&context);
  let manager = lock_manager();
  let record = manager
    .plugins
    .get("andromeda.phase2.lifecycle.c")
    .expect("stopped fixture record");
  assert_eq!(record.lifecycle, Lifecycle::Disabled);
  assert_eq!(record.stop_calls, 1);
  let stop_unsubscribe: unsafe extern "C" fn() -> AnStatus =
    unsafe { fixture_getter(record, b"phase2_fixture_stop_unsubscribe_status\0") };
  let stop_quiescence: unsafe extern "C" fn() -> AnStatus =
    unsafe { fixture_getter(record, b"phase2_fixture_stop_quiescence_status\0") };
  let stop_release: unsafe extern "C" fn() -> AnStatus =
    unsafe { fixture_getter(record, b"phase2_fixture_stop_release_status\0") };
  let stop_flags: unsafe extern "C" fn() -> u32 = unsafe { fixture_getter(record, b"phase2_fixture_stop_flags\0") };
  assert_eq!(unsafe { stop_unsubscribe() }, AN_OK);
  assert_eq!(unsafe { stop_quiescence() }, AN_OK);
  assert_eq!(unsafe { stop_release() }, AN_OK);
  assert_eq!(unsafe { stop_flags() }, 3);
  let control = manager
    .plugins
    .get("andromeda.phase2.control.c")
    .expect("active healthy control after stop");
  assert_eq!(control.lifecycle, Lifecycle::Active);
  assert_eq!(control.frame_calls, 6);
  let control_callbacks: unsafe extern "C" fn() -> u32 =
    unsafe { fixture_getter(control, b"phase2_fixture_callbacks\0") };
  assert_eq!(unsafe { control_callbacks() }, 4);
}

#[path = "adapter_tests.rs"]
mod adapter_tests;

#[path = "tests/native_api.rs"]
mod native_api;
