use andromeda_abi::{
  AnHeader, AnMemoryRegionV1, AnMemoryV1, AnModuleV1, AnScanV1, AnStatus, AnStr, ABI_MAJOR, ABI_MINOR, AN_OK,
  AN_STATUS_BUFFER_TOO_SMALL, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT
};
use andromeda_common::services::{CommonServices, ScanError};
use std::{
  ffi::c_void,
  panic::{catch_unwind, AssertUnwindSafe},
  ptr, slice,
  sync::OnceLock
};

use super::loader::checked_session_id;

#[cfg(test)]
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_MEMORY_OPERATION: u64 = 16 * 1024 * 1024;
const MAX_PATTERN: u32 = 256;
const MAX_RESULTS: u32 = 8192;
const MAX_NAME: u64 = 64 * 1024;

static SERVICES: OnceLock<CommonServices> = OnceLock::new();

#[cfg(test)]
static TEST_READ_CALLS: AtomicU64 = AtomicU64::new(0);
#[cfg(test)]
static TEST_WRITE_CALLS: AtomicU64 = AtomicU64::new(0);
#[cfg(test)]
static TEST_MODULE_OPEN_CALLS: AtomicU64 = AtomicU64::new(0);
#[cfg(test)]
static TEST_MODULE_CLOSE_CALLS: AtomicU64 = AtomicU64::new(0);
#[cfg(test)]
static TEST_SCAN_CALLS: AtomicU64 = AtomicU64::new(0);

#[cfg(test)]
pub(super) fn reset_test_counters() {
  TEST_READ_CALLS.store(0, Ordering::Relaxed);
  TEST_WRITE_CALLS.store(0, Ordering::Relaxed);
  TEST_MODULE_OPEN_CALLS.store(0, Ordering::Relaxed);
  TEST_MODULE_CLOSE_CALLS.store(0, Ordering::Relaxed);
  TEST_SCAN_CALLS.store(0, Ordering::Relaxed);
}

#[cfg(test)]
pub(super) fn test_counters() -> (u64, u64, u64, u64, u64) {
  (
    TEST_READ_CALLS.load(Ordering::Relaxed),
    TEST_WRITE_CALLS.load(Ordering::Relaxed),
    TEST_MODULE_OPEN_CALLS.load(Ordering::Relaxed),
    TEST_MODULE_CLOSE_CALLS.load(Ordering::Relaxed),
    TEST_SCAN_CALLS.load(Ordering::Relaxed)
  )
}

pub(super) fn services() -> &'static CommonServices {
  SERVICES.get_or_init(CommonServices::new)
}

pub(crate) fn revoke_session(session_id: u64) {
  services().revoke_session(session_id);
}

pub(crate) fn close_session_admission(session_id: u64) -> Result<(), AnStatus> {
  services().close_session_admission(session_id)
}

pub(crate) fn session_quiescent(session_id: u64) -> bool {
  services().session_quiescent(session_id)
}

pub(crate) static MEMORY_TABLE: AnMemoryV1 = AnMemoryV1 {
  header: AnHeader {
    struct_size: std::mem::size_of::<AnMemoryV1>() as u32,
    major: ABI_MAJOR,
    minor: ABI_MINOR
  },
  query: Some(memory_query),
  read: Some(memory_read),
  write: Some(memory_write)
};

pub(crate) static SCAN_TABLE: AnScanV1 = AnScanV1 {
  header: AnHeader {
    struct_size: std::mem::size_of::<AnScanV1>() as u32,
    major: ABI_MAJOR,
    minor: ABI_MINOR
  },
  module_open: Some(module_open),
  module_close: Some(module_close),
  scan: Some(scan)
};

fn guarded(call: impl FnOnce() -> AnStatus) -> AnStatus {
  catch_unwind(AssertUnwindSafe(call)).unwrap_or(AN_STATUS_FAULT)
}

fn copy_name(value: AnStr) -> Result<String, AnStatus> {
  if value.len > MAX_NAME || value.len > usize::MAX as u64 || (value.len != 0 && value.ptr.is_null()) {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  if value.len == 0 {
    return Ok(String::new());
  }
  let bytes = unsafe { slice::from_raw_parts(value.ptr, value.len as usize) };
  String::from_utf8(bytes.to_vec()).map_err(|_| AN_STATUS_INVALID_ARGUMENT)
}

unsafe extern "C" fn memory_query(
  context: *mut c_void,
  address: u64,
  output: *mut AnMemoryRegionV1,
  capacity: u32
) -> AnStatus {
  guarded(|| unsafe { memory_query_inner(context, address, output, capacity) })
}

unsafe fn memory_query_inner(
  context: *mut c_void,
  address: u64,
  output: *mut AnMemoryRegionV1,
  capacity: u32
) -> AnStatus {
  let session_id = match checked_session_id(context) {
    Ok(id) => id,
    Err(status) => return status
  };
  let _admission = match services().admit_session(session_id) {
    Ok(admission) => admission,
    Err(status) => return status
  };
  if output.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  if capacity < std::mem::size_of::<AnMemoryRegionV1>() as u32 {
    return AN_STATUS_BUFFER_TOO_SMALL;
  }
  match services().query(address) {
    Ok(region) => {
      unsafe {
        ptr::write(output, region);
      }
      let _ = session_id;
      AN_OK
    }
    Err(status) => status
  }
}

unsafe extern "C" fn memory_read(
  context: *mut c_void,
  address: u64,
  buffer: *mut u8,
  len: u64,
  transferred: *mut u64
) -> AnStatus {
  guarded(|| unsafe { memory_read_inner(context, address, buffer, len, transferred) })
}

unsafe fn memory_read_inner(
  context: *mut c_void,
  address: u64,
  buffer: *mut u8,
  len: u64,
  transferred: *mut u64
) -> AnStatus {
  let session_id = match checked_session_id(context) {
    Ok(id) => id,
    Err(status) => return status
  };
  let _admission = match services().admit_session(session_id) {
    Ok(admission) => admission,
    Err(status) => return status
  };
  #[cfg(test)]
  TEST_READ_CALLS.fetch_add(1, Ordering::Relaxed);
  if transferred.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  unsafe {
    *transferred = 0;
  }
  if len > MAX_MEMORY_OPERATION || (len != 0 && buffer.is_null()) {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  let (status, count) = unsafe { services().read(address, buffer, len) };
  unsafe {
    *transferred = count;
  }
  let _ = session_id;
  status
}

unsafe extern "C" fn memory_write(
  context: *mut c_void,
  address: u64,
  buffer: *const u8,
  len: u64,
  transferred: *mut u64
) -> AnStatus {
  guarded(|| unsafe { memory_write_inner(context, address, buffer, len, transferred) })
}

unsafe fn memory_write_inner(
  context: *mut c_void,
  address: u64,
  buffer: *const u8,
  len: u64,
  transferred: *mut u64
) -> AnStatus {
  let session_id = match checked_session_id(context) {
    Ok(id) => id,
    Err(status) => return status
  };
  let _admission = match services().admit_session(session_id) {
    Ok(admission) => admission,
    Err(status) => return status
  };
  #[cfg(test)]
  TEST_WRITE_CALLS.fetch_add(1, Ordering::Relaxed);
  if transferred.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  unsafe {
    *transferred = 0;
  }
  if len > MAX_MEMORY_OPERATION || (len != 0 && buffer.is_null()) {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  let (status, count) = unsafe { services().write(address, buffer, len) };
  unsafe {
    *transferred = count;
  }
  let _ = session_id;
  status
}

unsafe extern "C" fn module_open(
  context: *mut c_void,
  name: AnStr,
  output: *mut AnModuleV1,
  capacity: u32
) -> AnStatus {
  guarded(|| unsafe { module_open_inner(context, name, output, capacity) })
}

unsafe fn module_open_inner(context: *mut c_void, name: AnStr, output: *mut AnModuleV1, capacity: u32) -> AnStatus {
  let session_id = match checked_session_id(context) {
    Ok(id) => id,
    Err(status) => return status
  };
  let _admission = match services().admit_session(session_id) {
    Ok(admission) => admission,
    Err(status) => return status
  };
  #[cfg(test)]
  TEST_MODULE_OPEN_CALLS.fetch_add(1, Ordering::Relaxed);
  if output.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  if capacity < std::mem::size_of::<AnModuleV1>() as u32 {
    return AN_STATUS_BUFFER_TOO_SMALL;
  }
  let name = match copy_name(name) {
    Ok(name) => name,
    Err(status) => return status
  };
  match services().open_module(session_id, &name) {
    Ok(module) => {
      unsafe {
        ptr::write(output, module);
      }
      AN_OK
    }
    Err(status) => status
  }
}

unsafe extern "C" fn module_close(context: *mut c_void, handle: u64, generation: u64) -> AnStatus {
  #[cfg(test)]
  TEST_MODULE_CLOSE_CALLS.fetch_add(1, Ordering::Relaxed);
  guarded(|| {
    let session_id = match checked_session_id(context) {
      Ok(id) => id,
      Err(status) => return status
    };
    services().close_module(session_id, handle, generation)
  })
}

unsafe extern "C" fn scan(
  context: *mut c_void,
  handle: u64,
  generation: u64,
  start_offset: u64,
  length: u64,
  pattern: *const u8,
  mask: *const u8,
  pattern_len: u32,
  expected_count: u32,
  results: *mut u64,
  capacity: u32,
  out_count: *mut u32
) -> AnStatus {
  guarded(|| unsafe {
    scan_inner(
      context,
      handle,
      generation,
      start_offset,
      length,
      pattern,
      mask,
      pattern_len,
      expected_count,
      results,
      capacity,
      out_count
    )
  })
}

unsafe fn scan_inner(
  context: *mut c_void,
  handle: u64,
  generation: u64,
  start_offset: u64,
  length: u64,
  pattern: *const u8,
  mask: *const u8,
  pattern_len: u32,
  expected_count: u32,
  results: *mut u64,
  capacity: u32,
  out_count: *mut u32
) -> AnStatus {
  let session_id = match checked_session_id(context) {
    Ok(id) => id,
    Err(status) => return status
  };
  let _admission = match services().admit_session(session_id) {
    Ok(admission) => admission,
    Err(status) => return status
  };
  #[cfg(test)]
  TEST_SCAN_CALLS.fetch_add(1, Ordering::Relaxed);
  if out_count.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  unsafe {
    *out_count = 0;
  }
  if !(1..=MAX_PATTERN).contains(&pattern_len) || !(1..=MAX_RESULTS).contains(&expected_count) || capacity > MAX_RESULTS
  {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  if pattern.is_null() || mask.is_null() || (capacity != 0 && results.is_null()) {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  let pattern = unsafe { slice::from_raw_parts(pattern, pattern_len as usize) };
  let mask = unsafe { slice::from_raw_parts(mask, pattern_len as usize) };
  let result = services().scan(
    session_id,
    handle,
    generation,
    start_offset,
    length,
    pattern,
    mask,
    expected_count
  );
  match result {
    Ok(matches) => {
      let count = matches.len() as u32;
      unsafe {
        *out_count = count;
      }
      if count > capacity {
        return AN_STATUS_BUFFER_TOO_SMALL;
      }
      if count != 0 {
        unsafe {
          ptr::copy_nonoverlapping(matches.as_ptr(), results, count as usize);
        }
      }
      AN_OK
    }
    Err(ScanError { status, count }) => {
      unsafe {
        *out_count = count.min(expected_count.saturating_add(1));
      }
      status
    }
  }
}
