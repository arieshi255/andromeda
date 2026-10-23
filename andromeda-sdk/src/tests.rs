use super::*;
use crate::abi::*;
use crate::interface::{UiTableRaw, borrowed_str, bytes_from_an_str};
use core::ffi::c_void;
use core::marker::PhantomData;
use core::mem::{offset_of, size_of};
use core::ptr;
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use std::sync::Mutex;

static LABELS: AtomicU32 = AtomicU32::new(0);
static BUTTONS: AtomicU32 = AtomicU32::new(0);
static PANELS: AtomicU32 = AtomicU32::new(0);
static MODULE_CLOSES: AtomicU32 = AtomicU32::new(0);
static MOCK_REVOKED: AtomicBool = AtomicBool::new(false);
static MOCK_FFXIV_STATUS: AtomicI32 = AtomicI32::new(AN_OK);
static MOCK_FFXIV_EXTENDED: AtomicBool = AtomicBool::new(false);
static MOCK_FFXIV_AVAILABLE: AtomicBool = AtomicBool::new(true);
static MOCK_MEMORY_ERROR_STATUS: AtomicI32 = AtomicI32::new(AN_OK);
static MOCK_MEMORY_ERROR_COUNT: AtomicU32 = AtomicU32::new(0);
static MOCK_MEMORY_FORCE_SUCCESS_COUNT: AtomicBool = AtomicBool::new(false);
static MOCK_SCAN_ERROR_STATUS: AtomicI32 = AtomicI32::new(AN_OK);
static MOCK_SCAN_ERROR_COUNT: AtomicU32 = AtomicU32::new(0);
static MOCK_SCAN_FORCE_SUCCESS_COUNT: AtomicBool = AtomicBool::new(false);
static MOCK_SERVICES_LOCK: Mutex<()> = Mutex::new(());
static MOCK_MEMORY: Mutex<[u8; 64]> = Mutex::new([1; 64]);

unsafe extern "C" fn mock_panel(
  frame_token: u64,
  scope_token: u64,
  _id: u64,
  _title: AnStr,
  body: Option<abi::AnUiScopeFn>,
  user: *mut c_void
) -> AnStatus {
  PANELS.fetch_add(1, Ordering::Relaxed);
  unsafe { body.expect("panel body")(frame_token, scope_token + 1, user) }
}

unsafe extern "C" fn mock_label(_frame_token: u64, _scope_token: u64, _text: AnStr) -> AnStatus {
  LABELS.fetch_add(1, Ordering::Relaxed);
  AN_OK
}

unsafe extern "C" fn mock_button(
  _frame_token: u64,
  _scope_token: u64,
  _id: u64,
  _text: AnStr,
  clicked: *mut u8
) -> AnStatus {
  BUTTONS.fetch_add(1, Ordering::Relaxed);
  if clicked.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  unsafe { *clicked = 1 };
  AN_OK
}

unsafe extern "C" fn mock_checkbox(
  _frame_token: u64,
  _scope_token: u64,
  _id: u64,
  _text: AnStr,
  value: *mut u8
) -> AnStatus {
  if value.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  unsafe { *value = 1 };
  AN_OK
}

unsafe extern "C" fn mock_slider(
  _frame_token: u64,
  _scope_token: u64,
  _id: u64,
  _text: AnStr,
  value: *mut f32,
  _min: f32,
  _max: f32
) -> AnStatus {
  if value.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  unsafe { *value = 0.75 };
  AN_OK
}

static MOCK_UI: AnUiV1 = AnUiV1 {
  header: AnHeader {
    struct_size: size_of::<AnUiV1>() as u32,
    major: ABI_MAJOR,
    minor: ABI_MINOR
  },
  panel: Some(mock_panel),
  label: Some(mock_label),
  button: Some(mock_button),
  checkbox: Some(mock_checkbox),
  slider_f32: Some(mock_slider)
};

static MOCK_MEMORY_TABLE: AnMemoryV1 = AnMemoryV1 {
  header: AnHeader {
    struct_size: size_of::<AnMemoryV1>() as u32,
    major: ABI_MAJOR,
    minor: ABI_MINOR
  },
  query: Some(mock_memory_query),
  read: Some(mock_memory_read),
  write: Some(mock_memory_write)
};

static MOCK_SCAN_TABLE: AnScanV1 = AnScanV1 {
  header: AnHeader {
    struct_size: size_of::<AnScanV1>() as u32,
    major: ABI_MAJOR,
    minor: ABI_MINOR
  },
  module_open: Some(mock_module_open),
  module_close: Some(mock_module_close),
  scan: Some(mock_scan)
};

static MOCK_FFXIV_TABLE: AnFfxivPlayerV1 = AnFfxivPlayerV1 {
  header: AnHeader {
    struct_size: size_of::<AnFfxivPlayerV1>() as u32,
    major: ABI_MAJOR,
    minor: ABI_MINOR
  },
  snapshot: Some(mock_ffxiv_snapshot)
};

#[repr(C)]
struct ExtendedFfxivTable {
  table: AnFfxivPlayerV1,
  trailing: u64
}

static MOCK_FFXIV_EXTENDED_TABLE: ExtendedFfxivTable = ExtendedFfxivTable {
  table: AnFfxivPlayerV1 {
    header: AnHeader {
      struct_size: size_of::<ExtendedFfxivTable>() as u32,
      major: ABI_MAJOR,
      minor: ABI_MINOR
    },
    snapshot: Some(mock_ffxiv_snapshot)
  },
  trailing: 0xC0DE
};

fn mock_revoked(context: *mut c_void) -> bool {
  context as usize == 1 && MOCK_REVOKED.load(Ordering::Acquire)
}

unsafe extern "C" fn mock_memory_query(
  context: *mut c_void,
  _address: u64,
  output: *mut AnMemoryRegionV1,
  capacity: u32
) -> AnStatus {
  if mock_revoked(context) {
    return AN_STATUS_REVOKED;
  }
  if output.is_null() || capacity < size_of::<AnMemoryRegionV1>() as u32 {
    return AN_STATUS_BUFFER_TOO_SMALL;
  }
  unsafe {
    ptr::write_unaligned(
      output,
      AnMemoryRegionV1 {
        header: AnHeader {
          struct_size: size_of::<AnMemoryRegionV1>() as u32,
          major: ABI_MAJOR,
          minor: ABI_MINOR
        },
        base: 0x1000,
        size: 64,
        protection: 4,
        state: 0x1000,
        kind: 0x20000,
        reserved: 0
      }
    );
  }
  AN_OK
}

unsafe extern "C" fn mock_memory_read(
  context: *mut c_void,
  _address: u64,
  buffer: *mut u8,
  len: u64,
  transferred: *mut u64
) -> AnStatus {
  if mock_revoked(context) {
    return AN_STATUS_REVOKED;
  }
  if transferred.is_null() || (len != 0 && buffer.is_null()) {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  let forced_status = MOCK_MEMORY_ERROR_STATUS.load(Ordering::Acquire);
  if forced_status != AN_OK {
    unsafe {
      *transferred = MOCK_MEMORY_ERROR_COUNT.load(Ordering::Acquire) as u64;
    }
    return forced_status;
  }
  if MOCK_MEMORY_FORCE_SUCCESS_COUNT.load(Ordering::Acquire) {
    unsafe {
      *transferred = MOCK_MEMORY_ERROR_COUNT.load(Ordering::Acquire) as u64;
    }
    return AN_OK;
  }
  let count = len.min(4);
  unsafe {
    *transferred = count;
  }
  let memory = MOCK_MEMORY.lock().unwrap();
  unsafe {
    ptr::copy_nonoverlapping(memory.as_ptr(), buffer, count as usize);
  }
  if count < len { abi::AN_STATUS_PARTIAL } else { AN_OK }
}

unsafe extern "C" fn mock_memory_write(
  context: *mut c_void,
  _address: u64,
  buffer: *const u8,
  len: u64,
  transferred: *mut u64
) -> AnStatus {
  if mock_revoked(context) {
    return AN_STATUS_REVOKED;
  }
  if transferred.is_null() || (len != 0 && buffer.is_null()) {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  let forced_status = MOCK_MEMORY_ERROR_STATUS.load(Ordering::Acquire);
  if forced_status != AN_OK {
    unsafe {
      *transferred = MOCK_MEMORY_ERROR_COUNT.load(Ordering::Acquire) as u64;
    }
    return forced_status;
  }
  if MOCK_MEMORY_FORCE_SUCCESS_COUNT.load(Ordering::Acquire) {
    unsafe {
      *transferred = MOCK_MEMORY_ERROR_COUNT.load(Ordering::Acquire) as u64;
    }
    return AN_OK;
  }
  let count = len.min(64);
  unsafe {
    *transferred = count;
  }
  let mut memory = MOCK_MEMORY.lock().unwrap();
  unsafe {
    ptr::copy_nonoverlapping(buffer, memory.as_mut_ptr(), count as usize);
  }
  if count < len { abi::AN_STATUS_PARTIAL } else { AN_OK }
}

unsafe extern "C" fn mock_module_open(
  context: *mut c_void,
  _name: AnStr,
  output: *mut AnModuleV1,
  capacity: u32
) -> AnStatus {
  if mock_revoked(context) {
    return AN_STATUS_REVOKED;
  }
  if output.is_null() || capacity < size_of::<AnModuleV1>() as u32 {
    return AN_STATUS_BUFFER_TOO_SMALL;
  }
  unsafe {
    ptr::write_unaligned(
      output,
      AnModuleV1 {
        header: AnHeader {
          struct_size: size_of::<AnModuleV1>() as u32,
          major: ABI_MAJOR,
          minor: ABI_MINOR
        },
        handle: 7,
        generation: 9,
        base: 0x400000,
        size: 0x1000,
        timestamp: 123,
        machine: 0x8664,
        sha256: [0xAB; 32]
      }
    );
  }
  AN_OK
}

unsafe extern "C" fn mock_module_close(context: *mut c_void, handle: u64, generation: u64) -> AnStatus {
  if mock_revoked(context) {
    return AN_STATUS_REVOKED;
  }
  if handle != 7 || generation != 9 {
    return AN_STATUS_STALE;
  }
  MODULE_CLOSES.fetch_add(1, Ordering::Relaxed);
  AN_OK
}

unsafe extern "C" fn mock_scan(
  context: *mut c_void,
  handle: u64,
  generation: u64,
  _start_offset: u64,
  _length: u64,
  pattern: *const u8,
  mask: *const u8,
  pattern_len: u32,
  expected_count: u32,
  results: *mut u64,
  capacity: u32,
  out_count: *mut u32
) -> AnStatus {
  if mock_revoked(context) {
    return AN_STATUS_REVOKED;
  }
  if handle != 7 || generation != 9 || out_count.is_null() || results.is_null() || capacity == 0 {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  unsafe {
    *out_count = 0;
  }
  let forced_status = MOCK_SCAN_ERROR_STATUS.load(Ordering::Acquire);
  if forced_status != AN_OK {
    unsafe {
      *out_count = MOCK_SCAN_ERROR_COUNT.load(Ordering::Acquire);
    }
    return forced_status;
  }
  if MOCK_SCAN_FORCE_SUCCESS_COUNT.load(Ordering::Acquire) {
    unsafe {
      *out_count = MOCK_SCAN_ERROR_COUNT.load(Ordering::Acquire);
    }
    return AN_OK;
  }
  if pattern_len == 1 && unsafe { *pattern == 0 } && unsafe { *mask == 1 } {
    unsafe {
      *out_count = 1;
    }
    if expected_count != 1 || capacity < 1 {
      return AN_STATUS_AMBIGUOUS;
    }
    unsafe {
      *results = 0x400123;
    }
    AN_OK
  } else {
    AN_STATUS_NOT_FOUND
  }
}

unsafe extern "C" fn mock_ffxiv_snapshot(
  context: *mut c_void,
  output: *mut AnFfxivPlayerSnapshotV1,
  capacity: u32
) -> AnStatus {
  if mock_revoked(context) {
    return AN_STATUS_REVOKED;
  }
  let status = MOCK_FFXIV_STATUS.load(Ordering::Acquire);
  if status != AN_OK {
    return status;
  }
  if output.is_null() || capacity < size_of::<AnFfxivPlayerSnapshotV1>() as u32 {
    return AN_STATUS_BUFFER_TOO_SMALL;
  }
  let mut name = [0u8; 64];
  name[..7].copy_from_slice(b"Warrior");
  unsafe {
    ptr::write_unaligned(
      output,
      AnFfxivPlayerSnapshotV1 {
        header: AnHeader {
          struct_size: size_of::<AnFfxivPlayerSnapshotV1>() as u32,
          major: ABI_MAJOR,
          minor: ABI_MINOR
        },
        sampled_at_ns: 123_456,
        sequence: 9,
        module_generation: 17,
        entity_id: 0x1234,
        health: 80,
        max_health: 100,
        mana: 40,
        max_mana: 60,
        current_world: 42,
        home_world: 7,
        class_job: 19,
        level: 90,
        reserved: [0; 2],
        flags: abi::FFXIV_PLAYER_FLAG_BEST_EFFORT,
        name_len: 7,
        name_utf8: name
      }
    );
  }
  AN_OK
}

unsafe extern "C" fn mock_query(
  context: *mut c_void,
  name: AnStr,
  requested_major: u32,
  min_minor: u32,
  min_size: u32,
  output: *mut *const c_void
) -> AnStatus {
  if output.is_null() || requested_major != ABI_MAJOR || min_minor > ABI_MINOR || min_size > size_of::<AnUiV1>() as u32
  {
    return AN_STATUS_VERSION;
  }
  if mock_revoked(context) {
    return AN_STATUS_REVOKED;
  }
  let Ok(name) = (unsafe { bytes_from_an_str(name) }) else {
    return AN_STATUS_INVALID_ARGUMENT;
  };
  if name == b"ui.immediate" {
    unsafe { *output = (&MOCK_UI as *const AnUiV1).cast() };
    AN_OK
  } else if name == b"common.memory" {
    unsafe { *output = (&MOCK_MEMORY_TABLE as *const AnMemoryV1).cast() };
    AN_OK
  } else if name == b"common.scan" {
    unsafe { *output = (&MOCK_SCAN_TABLE as *const AnScanV1).cast() };
    AN_OK
  } else if name == b"game.ffxiv.player" {
    if !MOCK_FFXIV_AVAILABLE.load(Ordering::Acquire) {
      return AN_STATUS_NOT_FOUND;
    }
    if MOCK_FFXIV_EXTENDED.load(Ordering::Acquire) {
      unsafe { *output = (&MOCK_FFXIV_EXTENDED_TABLE.table as *const AnFfxivPlayerV1).cast() };
    } else {
      unsafe { *output = (&MOCK_FFXIV_TABLE as *const AnFfxivPlayerV1).cast() };
    }
    AN_OK
  } else {
    AN_STATUS_NOT_FOUND
  }
}

fn mock_host() -> AnHostV1 {
  AnHostV1 {
    header: AnHeader {
      struct_size: size_of::<AnHostV1>() as u32,
      major: ABI_MAJOR,
      minor: ABI_MINOR
    },
    session_context: ptr::null_mut(),
    log: None,
    query_interface: Some(mock_query)
  }
}

#[test]
fn common_memory_and_scan_services_copy_results_and_preserve_counts() {
  let _lock = MOCK_SERVICES_LOCK.lock().unwrap();
  MODULE_CLOSES.store(0, Ordering::Relaxed);
  MOCK_REVOKED.store(false, Ordering::Release);
  MOCK_MEMORY_ERROR_STATUS.store(AN_OK, Ordering::Release);
  MOCK_MEMORY_ERROR_COUNT.store(0, Ordering::Release);
  MOCK_MEMORY_FORCE_SUCCESS_COUNT.store(false, Ordering::Release);
  MOCK_SCAN_ERROR_STATUS.store(AN_OK, Ordering::Release);
  MOCK_SCAN_ERROR_COUNT.store(0, Ordering::Release);
  MOCK_SCAN_FORCE_SUCCESS_COUNT.store(false, Ordering::Release);
  let mut host_raw = mock_host();
  host_raw.session_context = ptr::null_mut();
  let host = unsafe { Host::from_raw(&host_raw) }.expect("valid host");
  let memory = host.memory().expect("memory service");
  let region = unsafe { memory.query(0x1000) }.expect("memory region");
  assert_eq!(region.base, 0x1000);
  assert_eq!(region.size, 64);

  let mut bytes = [0u8; 8];
  let partial = unsafe { memory.read(0x1000, &mut bytes) }.unwrap_err();
  assert_eq!(
    partial,
    MemoryError::Partial {
      status: Status(abi::AN_STATUS_PARTIAL),
      transferred: 4
    }
  );
  assert_eq!(&bytes[..4], &[1, 1, 1, 1]);
  assert_eq!(unsafe { memory.write(0x1000, &[9, 8]) }.unwrap(), 2);
  let mut persisted = [0u8; 2];
  assert_eq!(unsafe { memory.read(0x1000, &mut persisted) }.unwrap(), 2);
  assert_eq!(persisted, [9, 8]);

  let scan = host.scan().expect("scan service");
  let module = scan.module_open("mock.dll").expect("module lease");
  assert_eq!(module.handle(), 7);
  assert_eq!(module.generation(), 9);
  assert_eq!(module.sha256(), &[0xAB; 32]);
  let matches = unsafe { scan.scan(&module, 0, 64, &[0], &[1], 1) }.expect("literal zero scan");
  assert_eq!(matches, vec![0x400123]);
  let missing = unsafe { scan.scan(&module, 0, 64, &[1], &[1], 1) }.unwrap_err();
  assert_eq!(
    missing,
    ScanError::Count {
      status: Status(AN_STATUS_NOT_FOUND),
      observed: 0
    }
  );
  module.close().expect("explicit close");
  assert_eq!(MODULE_CLOSES.load(Ordering::Relaxed), 1);

  let mut revoked_host_raw = mock_host();
  revoked_host_raw.session_context = 1usize as *mut c_void;
  let revoked_host = unsafe { Host::from_raw(&revoked_host_raw) }.expect("valid revoked host");
  let revoked_memory = revoked_host.memory().expect("memory service before revoke");
  let revoked_scan = revoked_host.scan().expect("scan service before revoke");
  MOCK_REVOKED.store(true, Ordering::Release);
  let mut one = [0u8; 1];
  assert_eq!(
    unsafe { revoked_memory.read(0, &mut one) }.unwrap_err(),
    MemoryError::Failed {
      status: Status(AN_STATUS_REVOKED),
      transferred: 0
    }
  );
  assert!(matches!(
    revoked_scan.module_open("mock.dll"),
    Err(ScanError::Status(Status(AN_STATUS_REVOKED)))
  ));
  MOCK_REVOKED.store(false, Ordering::Release);
}

#[test]
fn memory_and_scan_errors_preserve_nonzero_host_counts_without_results() {
  let _lock = MOCK_SERVICES_LOCK.lock().unwrap();
  MOCK_REVOKED.store(false, Ordering::Release);
  assert_eq!(MemoryError::Status(Status(AN_STATUS_FAULT)).transferred(), Some(0));
  assert_eq!(ScanError::Status(Status(AN_STATUS_FAULT)).observed(), Some(0));
  let host_raw = mock_host();
  let host = unsafe { Host::from_raw(&host_raw) }.expect("valid host");
  let memory = host.memory().expect("memory service");
  let mut bytes = [0u8; 8];

  MOCK_MEMORY_ERROR_STATUS.store(AN_STATUS_FAULT, Ordering::Release);
  MOCK_MEMORY_ERROR_COUNT.store(3, Ordering::Release);
  assert_eq!(
    unsafe { memory.read(0, &mut bytes) }.unwrap_err(),
    MemoryError::Failed {
      status: Status(AN_STATUS_FAULT),
      transferred: 3
    }
  );
  MOCK_MEMORY_ERROR_STATUS.store(-1234, Ordering::Release);
  MOCK_MEMORY_ERROR_COUNT.store(2, Ordering::Release);
  assert_eq!(
    unsafe { memory.write(0, &[1, 2, 3, 4]) }.unwrap_err(),
    MemoryError::Failed {
      status: Status(-1234),
      transferred: 2
    }
  );

  MOCK_MEMORY_ERROR_STATUS.store(AN_OK, Ordering::Release);
  let scan = host.scan().expect("scan service");
  let module = scan.module_open("mock.dll").expect("module lease");
  MOCK_SCAN_ERROR_STATUS.store(abi::AN_STATUS_PARTIAL, Ordering::Release);
  MOCK_SCAN_ERROR_COUNT.store(1, Ordering::Release);
  assert_eq!(
    unsafe { scan.scan(&module, 0, 64, &[0], &[1], 1) }.unwrap_err(),
    ScanError::Count {
      status: Status(abi::AN_STATUS_PARTIAL),
      observed: 1
    }
  );
  MOCK_SCAN_ERROR_STATUS.store(-4321, Ordering::Release);
  MOCK_SCAN_ERROR_COUNT.store(2, Ordering::Release);
  assert_eq!(
    unsafe { scan.scan(&module, 0, 64, &[0], &[1], 1) }.unwrap_err(),
    ScanError::Count {
      status: Status(-4321),
      observed: 2
    }
  );
  MOCK_SCAN_ERROR_STATUS.store(AN_OK, Ordering::Release);
  MOCK_SCAN_ERROR_COUNT.store(0, Ordering::Release);
  module.close().expect("module close");
}

#[test]
fn invalid_success_counts_become_faults_without_exposing_outputs() {
  let _lock = MOCK_SERVICES_LOCK.lock().unwrap();
  MOCK_REVOKED.store(false, Ordering::Release);
  let host_raw = mock_host();
  let host = unsafe { Host::from_raw(&host_raw) }.expect("valid host");
  let memory = host.memory().expect("memory service");
  MOCK_MEMORY_ERROR_STATUS.store(AN_OK, Ordering::Release);
  MOCK_MEMORY_ERROR_COUNT.store(0, Ordering::Release);
  MOCK_MEMORY_FORCE_SUCCESS_COUNT.store(true, Ordering::Release);
  MOCK_MEMORY_ERROR_COUNT.store(4, Ordering::Release);
  let mut bytes = [0u8; 8];
  // The mock reports only four bytes for an eight-byte successful request.
  assert_eq!(
    unsafe { memory.read(0, &mut bytes) }.unwrap_err(),
    MemoryError::Failed {
      status: Status(AN_STATUS_FAULT),
      transferred: 4
    }
  );

  let scan = host.scan().expect("scan service");
  let module = scan.module_open("mock.dll").expect("module lease");
  MOCK_SCAN_ERROR_STATUS.store(AN_OK, Ordering::Release);
  MOCK_SCAN_FORCE_SUCCESS_COUNT.store(true, Ordering::Release);
  MOCK_SCAN_ERROR_COUNT.store(2, Ordering::Release);
  // The callback reports more results than the requested capacity with AN_OK.
  let result = unsafe { scan.scan(&module, 0, 64, &[1], &[1], 1) };
  assert_eq!(
    result.unwrap_err(),
    ScanError::Count {
      status: Status(AN_STATUS_FAULT),
      observed: 2
    }
  );
  MOCK_SCAN_FORCE_SUCCESS_COUNT.store(false, Ordering::Release);
  module.close().expect("module close");
}

#[test]
fn ffxiv_player_snapshot_is_normalized_and_failures_are_preserved() {
  let _lock = MOCK_SERVICES_LOCK.lock().unwrap();
  MOCK_REVOKED.store(false, Ordering::Release);
  MOCK_FFXIV_STATUS.store(AN_OK, Ordering::Release);
  MOCK_FFXIV_EXTENDED.store(true, Ordering::Release);
  MOCK_FFXIV_AVAILABLE.store(true, Ordering::Release);
  let host_raw = mock_host();
  let host = unsafe { Host::from_raw(&host_raw) }.expect("valid host");
  let player = host.ffxiv_player().expect("FFXIV player interface");
  let snapshot = player.snapshot().expect("player snapshot");
  assert_eq!(snapshot.sampled_at_ns, 123_456);
  assert_eq!(snapshot.sequence, 9);
  assert_eq!(snapshot.module_generation, 17);
  assert_eq!(snapshot.entity_id, 0x1234);
  assert_eq!(snapshot.health, 80);
  assert_eq!(snapshot.max_health, 100);
  assert_eq!(snapshot.mana, 40);
  assert_eq!(snapshot.max_mana, 60);
  assert_eq!(snapshot.current_world, 42);
  assert_eq!(snapshot.home_world, 7);
  assert_eq!(snapshot.class_job, 19);
  assert_eq!(snapshot.level, 90);
  assert_eq!(snapshot.flags, abi::FFXIV_PLAYER_FLAG_BEST_EFFORT);
  assert_eq!(snapshot.name, "Warrior");

  MOCK_FFXIV_STATUS.store(AN_STATUS_NOT_READY, Ordering::Release);
  assert_eq!(player.snapshot().unwrap_err(), Status(AN_STATUS_NOT_READY));

  MOCK_FFXIV_STATUS.store(AN_OK, Ordering::Release);
  let mut short = [0xA5u8; size_of::<AnFfxivPlayerSnapshotV1>() + 8];
  let before = short;
  let status = unsafe {
    (MOCK_FFXIV_TABLE.snapshot.unwrap())(
      ptr::null_mut(),
      short.as_mut_ptr().cast(),
      (size_of::<AnFfxivPlayerSnapshotV1>() - 1) as u32
    )
  };
  assert_eq!(status, AN_STATUS_BUFFER_TOO_SMALL);
  assert_eq!(short, before);

  let mut revoked_raw = mock_host();
  revoked_raw.session_context = 1usize as *mut c_void;
  let revoked_host = unsafe { Host::from_raw(&revoked_raw) }.expect("valid revoked host");
  let revoked_player = revoked_host.ffxiv_player().expect("cached player table");
  MOCK_REVOKED.store(true, Ordering::Release);
  assert_eq!(revoked_player.snapshot().unwrap_err(), Status(AN_STATUS_REVOKED));
  MOCK_REVOKED.store(false, Ordering::Release);
  MOCK_FFXIV_EXTENDED.store(false, Ordering::Release);
  MOCK_FFXIV_AVAILABLE.store(true, Ordering::Release);
}

#[test]
fn ffxiv_player_interface_can_be_unavailable_and_major_mismatch_fails() {
  let _lock = MOCK_SERVICES_LOCK.lock().unwrap();
  MOCK_FFXIV_STATUS.store(AN_OK, Ordering::Release);
  MOCK_FFXIV_EXTENDED.store(false, Ordering::Release);
  MOCK_FFXIV_AVAILABLE.store(false, Ordering::Release);
  let host_raw = mock_host();
  let host = unsafe { Host::from_raw(&host_raw) }.expect("valid host");
  assert!(matches!(host.ffxiv_player(), Err(Status(AN_STATUS_NOT_FOUND))));
  let mut output = ptr::null();
  assert_eq!(
    unsafe {
      (mock_query)(
        ptr::null_mut(),
        borrowed_str("game.missing"),
        ABI_MAJOR,
        0,
        size_of::<AnHeader>() as u32,
        &mut output
      )
    },
    AN_STATUS_NOT_FOUND
  );
  MOCK_FFXIV_AVAILABLE.store(true, Ordering::Release);
  assert!(host.ffxiv_player().is_ok());
  assert_eq!(
    unsafe {
      (mock_query)(
        ptr::null_mut(),
        borrowed_str("game.ffxiv.player"),
        ABI_MAJOR + 1,
        0,
        size_of::<AnHeader>() as u32,
        &mut output
      )
    },
    AN_STATUS_VERSION
  );
}

#[test]
fn sdk_widgets_update_state_and_nested_scope() {
  LABELS.store(0, Ordering::Relaxed);
  BUTTONS.store(0, Ordering::Relaxed);
  PANELS.store(0, Ordering::Relaxed);
  let host = mock_host();
  let host = unsafe { Host::from_raw(&host) }.expect("valid host");
  let mut frame = host.ui().expect("UI table").frame(11, 20);
  let mut clicked = false;
  let mut enabled = false;
  let mut amount = 0.0;
  frame
    .panel(Id::new(100).unwrap(), "Panel", |scope| {
      scope.label("label")?;
      if scope.button(Id::new(1).unwrap(), "button")? {
        clicked = true;
      }
      scope.checkbox(Id::new(2).unwrap(), "enabled", &mut enabled)?;
      scope.slider_f32(Id::new(3).unwrap(), "amount", &mut amount, 0.0, 1.0)
    })
    .expect("nested panel");
  assert!(clicked);
  assert!(enabled);
  assert_eq!(amount, 0.75);
  assert!(LABELS.load(Ordering::Relaxed) >= 1);
  assert!(BUTTONS.load(Ordering::Relaxed) >= 1);
  assert!(PANELS.load(Ordering::Relaxed) >= 1);
  assert_eq!(Id::new(0), None);
}

#[test]
fn panel_panic_becomes_fault_status() {
  let host = mock_host();
  let host = unsafe { Host::from_raw(&host) }.expect("valid host");
  let mut frame = host.ui().expect("UI table").frame(1, 2);
  let result = frame.panel(Id::new(1).unwrap(), "panic", |_scope| -> Result<()> {
    panic!("test panic must not cross C callback")
  });
  assert_eq!(result, Err(Status(AN_STATUS_FAULT)));
}

#[test]
fn omitted_newer_ui_field_degrades_without_newest_size_dereference() {
  let mut allocation = vec![0u8; offset_of!(AnUiV1, label)];
  unsafe {
    ptr::write_unaligned(
      allocation.as_mut_ptr().cast::<AnHeader>(),
      AnHeader {
        struct_size: allocation.len() as u32,
        major: ABI_MAJOR,
        minor: ABI_MINOR
      }
    );
    ptr::write_unaligned(
      allocation
        .as_mut_ptr()
        .add(offset_of!(AnUiV1, panel))
        .cast::<Option<abi::AnUiPanelFn>>(),
      Some(mock_panel)
    );
  }
  let table = UiTable {
    raw: UiTableRaw {
      ptr: allocation.as_ptr().cast(),
      size: allocation.len() as u32
    },
    _lifetime: PhantomData,
    _not_send: PhantomData
  };
  let mut frame = table.frame(3, 4);
  assert_eq!(frame.label("omitted"), Err(Status(AN_STATUS_UNSUPPORTED)));
  assert_eq!(
    frame.button(Id::new(1).unwrap(), "omitted"),
    Err(Status(AN_STATUS_UNSUPPORTED))
  );
}

#[derive(Default)]
struct PanicPlugin;

impl Plugin for PanicPlugin {
  fn frame(&mut self, _ui: &mut UiFrame<'_>) -> Result<()> {
    panic!("test plugin panic")
  }
}

#[test]
fn entry_rejects_major_prefix_and_capacity_without_writes() {
  let host = mock_host();
  let mut output = [0xa5u8; size_of::<AnPluginV1>()];
  let output_ptr = output.as_mut_ptr().cast::<c_void>();
  assert_eq!(
    unsafe { entry::<PanicPlugin>(ABI_MAJOR + 1, &host.header, output_ptr, output.len() as u32) },
    AN_STATUS_VERSION
  );
  assert!(output.iter().all(|value| *value == 0xa5));
  assert_eq!(
    unsafe { entry::<PanicPlugin>(ABI_MAJOR, &host.header, output_ptr, (output.len() - 1) as u32) },
    AN_STATUS_BUFFER_TOO_SMALL
  );
  assert!(output.iter().all(|value| *value == 0xa5));
  let mut short_host = host;
  short_host.header.struct_size = size_of::<AnHeader>() as u32 - 1;
  assert_eq!(
    unsafe { entry::<PanicPlugin>(ABI_MAJOR, &short_host.header, output_ptr, output.len() as u32) },
    AN_STATUS_VERSION
  );
  assert!(output.iter().all(|value| *value == 0xa5));
}

#[test]
fn entry_callbacks_catch_plugin_panic() {
  let host = mock_host();
  let mut output = [0u8; size_of::<AnPluginV1>()];
  assert_eq!(
    unsafe { entry::<PanicPlugin>(ABI_MAJOR, &host.header, output.as_mut_ptr().cast(), output.len() as u32) },
    AN_OK
  );
  let descriptor = unsafe { ptr::read_unaligned(output.as_ptr().cast::<AnPluginV1>()) };
  assert_eq!(
    unsafe { descriptor.start.expect("start")(descriptor.plugin_context, &host) },
    AN_OK
  );
  assert_eq!(
    unsafe { descriptor.frame.expect("frame")(descriptor.plugin_context, 1, 2) },
    AN_STATUS_FAULT
  );
}
