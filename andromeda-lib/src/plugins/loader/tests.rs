use super::{catalog::*, discovery::*, dispatch::*, interfaces::*, model::*, native_loader::*, session::*};
use andromeda_abi::{
  ABI_MAJOR, ABI_MINOR, AN_OK, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND, AN_STATUS_NOT_READY,
  AN_STATUS_REVOKED, AN_STATUS_STALE, AN_STATUS_VERSION, AnFfxivPlayerV1, AnHeader, AnHostV1, AnMemoryV1,
  AnPluginFrameFn, AnPluginStartFn, AnPluginStopFn, AnScanV1, AnStatus, AnStr
};
use andromeda_common::adapters::{
  ActiveAdapter, AdapterFactory, AdapterServices, BuildIdentity, GameId, GameRequirement, InterfaceProvider,
  InterfacePublication, InterfaceTable, ProbeResult, ProcessObservation, SessionAccess
};
use std::sync::atomic::{AtomicBool, AtomicI32};
use std::sync::{Arc, Condvar, OnceLock};
use std::{
  fs,
  mem::{MaybeUninit, offset_of},
  ptr
};

static MOCK_STARTS: AtomicU64 = AtomicU64::new(0);
static MOCK_FRAMES: AtomicU64 = AtomicU64::new(0);
static MOCK_STOPS: AtomicU64 = AtomicU64::new(0);
static MOCK_FRAME_STATUS: AtomicI32 = AtomicI32::new(AN_OK);
static MOCK_HOST_CALLS: AtomicU64 = AtomicU64::new(0);
static MOCK_REENTRANT_DRAW: AtomicBool = AtomicBool::new(false);
static BLOCK_FRAME: AtomicBool = AtomicBool::new(false);
static TEST_LOCK: Mutex<()> = Mutex::new(());
static FRAME_GATE: OnceLock<(Mutex<(bool, bool)>, Condvar)> = OnceLock::new();

#[repr(C, align(8))]
struct AlignedOutput {
  descriptor: MaybeUninit<andromeda_abi::AnPluginV1>,
  canary: [u8; 16]
}

fn reset_test_state() {
  crate::adapters::reset_for_test();
  let mut manager = lock_manager();
  manager.pending.clear();
  manager.plugins.clear();
  manager.inventory.clear();
  manager.disable_requests.clear();
  manager.render_owner = None;
  manager.restart_notice_pending = false;
  drop(manager);
  lock_sessions().clear();
  crate::plugins::common_api::reset_test_counters();
  // Session ids are process-lifetime identities. Do not reset this counter:
  // the common-services singleton retains revoked ids permanently.
  MOCK_STARTS.store(0, Ordering::Relaxed);
  MOCK_FRAMES.store(0, Ordering::Relaxed);
  MOCK_STOPS.store(0, Ordering::Relaxed);
  MOCK_HOST_CALLS.store(0, Ordering::Relaxed);
  MOCK_REENTRANT_DRAW.store(false, Ordering::Relaxed);
  BLOCK_FRAME.store(false, Ordering::Relaxed);
  MOCK_FRAME_STATUS.store(AN_OK, Ordering::Relaxed);
  let (state, _) = FRAME_GATE.get_or_init(|| (Mutex::new((false, false)), Condvar::new()));
  *state.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = (false, false);
}

fn draw_real_frame(context: &egui::Context) {
  let _ = context.run(egui::RawInput::default(), |context| draw_plugins(context));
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
  let session = create_session();
  let mut output = ptr::null();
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
  assert!(!required_interfaces_available(
    &session,
    &[RequiredInterface {
      name: "game.ffxiv.player".to_string(),
      major: 1,
      min_minor: 0,
      min_size: size_of::<AnHeader>() as u32
    }]
  ));
  session.revoke();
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
  assert!(output.is_null());
}

#[test]
fn host_strings_are_bounded_and_strict_utf8() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let session = create_session();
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
  fs::write(
    root.join("10-missing.json"),
    br#"{"id":"missing.plugin","name":"Missing","binary":"missing.dll","abi_major":1}"#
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
  assert_eq!(missing.state, PluginState::Failed);
  assert!(missing.detail.is_some());
  let duplicate = views
    .iter()
    .find(|view| view.id.starts_with("duplicate.plugin#duplicate-"))
    .unwrap();
  assert_eq!(duplicate.state, PluginState::Incompatible);
  assert!(duplicate.detail.as_deref().unwrap().contains("duplicate plugin id"));
  let bad_abi = views.iter().find(|view| view.id == "old.plugin").unwrap();
  assert_eq!(bad_abi.state, PluginState::Incompatible);

  let gated_id = format!("gated.plugin.{}", NEXT_SESSION_ID.load(Ordering::Relaxed));
  let mut gated = mock_candidate(&gated_id, 0x70);
  gated.manifest.games = Some(vec![GameConstraint {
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
  let session = create_session();
  activate_candidate(LoadedCandidate {
    manifest: PluginManifest {
      id: id.clone(),
      binary: PathBuf::from("mock.dll"),
      abi_major: ABI_MAJOR,
      name: None,
      required_interfaces: vec![RequiredInterface {
        name: "ui.immediate".to_string(),
        major: ABI_MAJOR,
        min_minor: 0,
        min_size: size_of::<AnHeader>() as u32
      }],
      games: None,
      fingerprint: None
    },
    module: LoadedModule {
      _handle: 0x55,
      entry: EntryAddress(mock_entry as usize)
    },
    session: session.clone(),
    inventory_key: format!("test:{id}")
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
  assert!(output.is_null());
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
  let session = create_session();
  activate_candidate(LoadedCandidate {
    manifest: PluginManifest {
      id: id.clone(),
      binary: PathBuf::from("mock.dll"),
      abi_major: ABI_MAJOR,
      name: None,
      required_interfaces: Vec::new(),
      games: None,
      fingerprint: None
    },
    module: LoadedModule {
      _handle: 0x56,
      entry: EntryAddress(mock_entry as usize)
    },
    session: session.clone(),
    inventory_key: format!("test:{id}")
  });
  draw_real_frame(&egui::Context::default());
  assert_eq!(MOCK_FRAMES.load(Ordering::Relaxed), 1);
  assert_eq!(MOCK_STOPS.load(Ordering::Relaxed), 0);
  assert!(session.is_revoked());
  let manager = lock_manager();
  assert_eq!(manager.plugins.get(&id).unwrap().lifecycle, Lifecycle::Quarantined);
  MOCK_FRAME_STATUS.store(AN_OK, Ordering::Relaxed);
}

fn mock_candidate(id: &str, handle: usize) -> LoadedCandidate {
  LoadedCandidate {
    manifest: PluginManifest {
      id: id.to_string(),
      binary: PathBuf::from("mock.dll"),
      abi_major: ABI_MAJOR,
      name: None,
      required_interfaces: Vec::new(),
      games: None,
      fingerprint: None
    },
    module: LoadedModule {
      _handle: handle,
      entry: EntryAddress(mock_entry as *const () as usize)
    },
    session: create_session(),
    inventory_key: format!("test:{id}")
  }
}

#[test]
fn render_owner_rejects_other_thread_before_pending_negotiation() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let first = mock_candidate("mock.owner.first", 0x60);
  lock_manager().pending.push_back(first);
  let context = egui::Context::default();
  draw_real_frame(&context);
  assert_eq!(MOCK_STARTS.load(Ordering::Relaxed), 1);

  lock_manager()
    .pending
    .push_back(mock_candidate("mock.owner.second", 0x61));
  let other_thread = std::thread::spawn(|| draw_real_frame(&egui::Context::default()));
  other_thread.join().unwrap();
  assert_eq!(MOCK_STARTS.load(Ordering::Relaxed), 1);
  assert_eq!(lock_manager().pending.len(), 1);

  draw_real_frame(&context);
  assert_eq!(MOCK_STARTS.load(Ordering::Relaxed), 2);
  assert!(lock_manager().pending.is_empty());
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

#[test]
fn render_owner_handoff_quarantines_checked_out_plugin_without_cleanup() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let candidate = mock_candidate("mock.handoff", 0x63);
  let session = candidate.session.clone();
  lock_manager().pending.push_back(candidate);
  BLOCK_FRAME.store(true, Ordering::Release);
  let (owner_tx, owner_rx) = std::sync::mpsc::channel();
  let owner_thread = std::thread::spawn(move || {
    owner_tx.send(std::thread::current().id()).unwrap();
    draw_real_frame(&egui::Context::default());
  });
  let previous = owner_rx.recv().unwrap();
  let (state, wake) = FRAME_GATE.get().unwrap();
  let mut state = state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
  while !state.0 {
    state = wake.wait(state).unwrap_or_else(|poisoned| poisoned.into_inner());
  }
  drop(state);

  let replacement = std::thread::current().id();
  notify_render_owner_change(previous, replacement);
  let (state, wake) = FRAME_GATE.get().unwrap();
  let mut state = state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
  state.1 = true;
  wake.notify_all();
  drop(state);
  owner_thread.join().unwrap();
  BLOCK_FRAME.store(false, Ordering::Release);

  draw_real_frame(&egui::Context::default());
  let manager = lock_manager();
  let record = manager.plugins.get("mock.handoff").unwrap();
  assert_eq!(record.lifecycle, Lifecycle::Quarantined);
  assert!(record.restart_required);
  assert_eq!(record.frame_calls, 1);
  assert_eq!(record.stop_calls, 0);
  assert_eq!(record.module._handle, 0x63);
  let view = manager
    .inventory
    .get("test:mock.handoff")
    .expect("handoff inventory row");
  assert_eq!(view.state, PluginState::RestartRequired);
  assert!(view.resident);
  assert!(!manager.restart_notice_pending);
  drop(manager);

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
  assert!(output.is_null());
}

#[test]
fn same_render_owner_notification_preserves_dispatch() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  activate_candidate(mock_candidate("mock.same-owner", 0x64));
  let context = egui::Context::default();
  draw_real_frame(&context);
  let owner = std::thread::current().id();
  notify_render_owner_change(owner, owner);
  draw_real_frame(&context);
  let manager = lock_manager();
  let record = manager.plugins.get("mock.same-owner").unwrap();
  assert_eq!(record.lifecycle, Lifecycle::Active);
  assert_eq!(record.frame_calls, 2);
  assert!(!manager.restart_notice_pending);
}

#[cfg(windows)]
#[test]
fn common_tables_operate_on_real_process_memory_and_module_image() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let session = create_session();
  let mut memory_ptr = ptr::null();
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

#[test]
fn gated_ffxiv_table_exposes_typed_fixture_without_affecting_common_tables() {
  let _lock = TEST_LOCK.lock().unwrap();
  reset_test_state();
  let snapshot = andromeda_abi::AnFfxivPlayerSnapshotV1 {
    header: AnHeader {
      struct_size: size_of::<andromeda_abi::AnFfxivPlayerSnapshotV1>() as u32,
      major: ABI_MAJOR,
      minor: ABI_MINOR
    },
    sampled_at_ns: 1234,
    sequence: 7,
    module_generation: 11,
    entity_id: 22,
    health: 80,
    max_health: 100,
    mana: 40,
    max_mana: 60,
    current_world: 42,
    home_world: 7,
    class_job: 19,
    level: 90,
    reserved: [0; 2],
    flags: andromeda_abi::FFXIV_PLAYER_FLAG_BEST_EFFORT,
    name_len: 7,
    name_utf8: {
      let mut value = [0u8; 64];
      value[..7].copy_from_slice(b"Warrior");
      value
    }
  };
  crate::plugins::game_api::install_test_fixture(snapshot, AN_OK, true);
  let session = create_session();

  let mut output = 1usize as *const c_void;
  assert_eq!(
    unsafe {
      host_query(
        session.context(),
        an_str("game.ffxiv.player"),
        ABI_MAJOR,
        0,
        size_of::<AnHeader>() as u32,
        &mut output
      )
    },
    AN_OK
  );
  let table = unsafe { &*(output as *const AnFfxivPlayerV1) };
  let mut wrong_prefix = 1usize as *const c_void;
  assert_eq!(
    unsafe {
      host_query(
        session.context(),
        an_str("game.ffxiv.player"),
        ABI_MAJOR + 1,
        0,
        size_of::<AnHeader>() as u32,
        &mut wrong_prefix
      )
    },
    AN_STATUS_VERSION
  );
  assert!(wrong_prefix.is_null());
  let mut result = MaybeUninit::<andromeda_abi::AnFfxivPlayerSnapshotV1>::uninit();
  assert_eq!(
    unsafe {
      (table.snapshot.unwrap())(
        session.context(),
        result.as_mut_ptr(),
        size_of::<andromeda_abi::AnFfxivPlayerSnapshotV1>() as u32
      )
    },
    AN_OK
  );
  let result = unsafe { result.assume_init() };
  assert_eq!(result.health, 80);
  assert_eq!(result.max_health, 100);
  assert_eq!(result.entity_id, 22);
  assert_eq!(result.name_len, 7);
  assert_eq!(&result.name_utf8[..7], b"Warrior");

  let mut short = [0xA5u8; size_of::<andromeda_abi::AnFfxivPlayerSnapshotV1>() + 8];
  let short_before = short;
  assert_eq!(
    unsafe {
      (table.snapshot.unwrap())(
        session.context(),
        short.as_mut_ptr().cast(),
        (size_of::<andromeda_abi::AnFfxivPlayerSnapshotV1>() - 1) as u32
      )
    },
    andromeda_abi::AN_STATUS_BUFFER_TOO_SMALL
  );
  assert_eq!(short, short_before);

  let mut wrong_snapshot = snapshot;
  wrong_snapshot.header.major = ABI_MAJOR + 1;
  crate::plugins::game_api::install_test_fixture(wrong_snapshot, AN_OK, true);
  let mut wrong_output = [0xA5u8; size_of::<andromeda_abi::AnFfxivPlayerSnapshotV1>() + 8];
  let wrong_before = wrong_output;
  assert_eq!(
    unsafe {
      (table.snapshot.unwrap())(
        session.context(),
        wrong_output.as_mut_ptr().cast(),
        size_of::<andromeda_abi::AnFfxivPlayerSnapshotV1>() as u32
      )
    },
    AN_STATUS_VERSION
  );
  assert_eq!(wrong_output, wrong_before);

  for name in ["common.memory", "common.scan", "ui.immediate"] {
    let mut common_output = ptr::null();
    assert_eq!(
      unsafe {
        host_query(
          session.context(),
          an_str(name),
          ABI_MAJOR,
          0,
          size_of::<AnHeader>() as u32,
          &mut common_output
        )
      },
      AN_OK
    );
    assert!(!common_output.is_null());
  }

  session.revoke();
  let mut revoked_output = MaybeUninit::<andromeda_abi::AnFfxivPlayerSnapshotV1>::uninit();
  assert_eq!(
    unsafe {
      (table.snapshot.unwrap())(
        session.context(),
        revoked_output.as_mut_ptr(),
        size_of::<andromeda_abi::AnFfxivPlayerSnapshotV1>() as u32
      )
    },
    AN_STATUS_REVOKED
  );

  crate::plugins::game_api::install_test_fixture(snapshot, AN_STATUS_NOT_READY, false);
  let replacement = create_session();
  let mut unavailable = 1usize as *const c_void;
  assert_eq!(
    unsafe {
      host_query(
        replacement.context(),
        an_str("game.ffxiv.player"),
        ABI_MAJOR,
        0,
        size_of::<AnHeader>() as u32,
        &mut unavailable
      )
    },
    AN_STATUS_NOT_FOUND
  );
  assert!(unavailable.is_null());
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

#[path = "adapter_tests.rs"]
mod adapter_tests;
