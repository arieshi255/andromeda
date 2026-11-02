use super::*;
use andromeda_abi::AnStr;
use std::{
  collections::HashMap,
  mem::{align_of, size_of},
  ops::Range,
  panic::{AssertUnwindSafe, catch_unwind},
  ptr,
  sync::{Arc, Mutex, OnceLock}
};

static ROUTES: OnceLock<Mutex<HashMap<usize, Arc<PluginMessagesService>>>> = OnceLock::new();

pub(super) fn bind(context: usize, service: Arc<PluginMessagesService>) -> Result<(), AnStatus> {
  let mut routes = ROUTES
    .get_or_init(|| Mutex::new(HashMap::new()))
    .lock()
    .map_err(|_| AN_STATUS_FAULT)?;
  if routes.get(&context).is_some_and(|old| !Arc::ptr_eq(old, &service)) {
    return Err(AN_STATUS_STALE);
  }
  routes.insert(context, service);
  Ok(())
}

pub(super) fn try_unbind(context: usize, service: Arc<PluginMessagesService>) -> Result<(), AnStatus> {
  let mut routes = ROUTES
    .get_or_init(|| Mutex::new(HashMap::new()))
    .try_lock()
    .map_err(|error| match error {
      std::sync::TryLockError::Poisoned(_) => AN_STATUS_FAULT,
      std::sync::TryLockError::WouldBlock => AN_STATUS_NOT_READY
    })?;
  if routes.get(&context).is_some_and(|old| Arc::ptr_eq(old, &service)) {
    routes.remove(&context);
  }
  Ok(())
}

fn owner(context: *mut c_void) -> Result<Arc<PluginMessagesService>, AnStatus> {
  ROUTES
    .get()
    .ok_or(AN_STATUS_REVOKED)?
    .try_lock()
    .map_err(|error| match error {
      std::sync::TryLockError::Poisoned(_) => AN_STATUS_FAULT,
      std::sync::TryLockError::WouldBlock => AN_STATUS_NOT_READY
    })?
    .get(&(context as usize))
    .cloned()
    .ok_or(AN_STATUS_REVOKED)
}

#[cfg(test)]
pub(super) fn with_routes_lock_for_test<R>(operation: impl FnOnce() -> R) -> R {
  let _routes = ROUTES.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap();
  operation()
}

fn checked_range(address: usize, length: usize) -> Option<Range<usize>> {
  if length > isize::MAX as usize {
    return None;
  }
  Some(address..address.checked_add(length)?)
}
fn overlaps(left: &Range<usize>, right: &Range<usize>) -> bool {
  left.start < right.end && right.start < left.end
}

fn span_range(value: AnStr) -> Result<Range<usize>, AnStatus> {
  let length = usize::try_from(value.len).map_err(|_| AN_STATUS_INVALID_ARGUMENT)?;
  if length != 0 && value.ptr.is_null() {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  let range = checked_range(value.ptr as usize, length).ok_or(AN_STATUS_INVALID_ARGUMENT)?;
  Ok(range)
}

unsafe extern "C" fn send(context: *mut c_void, avatar: AnStr, message: AnStr) -> AnStatus {
  catch_unwind(AssertUnwindSafe(|| {
    let avatar_range = match span_range(avatar) {
      Ok(value) => value,
      Err(status) => return status
    };
    let message_range = match span_range(message) {
      Ok(value) => value,
      Err(status) => return status
    };
    if overlaps(&avatar_range, &message_range) {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let service = match owner(context) {
      Ok(service) => service,
      Err(status) => return status
    };
    let lease = match service.admit_lease(context) {
      Ok(lease) => lease,
      Err(status) => return status
    };
    let avatar_pointer = if avatar.len == 0 {
      std::ptr::NonNull::<u8>::dangling().as_ptr()
    } else {
      avatar.ptr
    };
    let message_pointer = if message.len == 0 {
      std::ptr::NonNull::<u8>::dangling().as_ptr()
    } else {
      message.ptr
    };
    let avatar_bytes = unsafe { std::slice::from_raw_parts(avatar_pointer, avatar.len as usize) };
    let message_bytes = unsafe { std::slice::from_raw_parts(message_pointer, message.len as usize) };
    service.send_with_lease(&lease, avatar_bytes, message_bytes)
  }))
  .unwrap_or(AN_STATUS_FAULT)
}

unsafe extern "C" fn pull(
  context: *mut c_void,
  out_record: *mut AnPluginMessageV1,
  out_capacity: u32,
  buffer: *mut u8,
  buffer_capacity: u32
) -> AnStatus {
  catch_unwind(AssertUnwindSafe(|| {
    if out_record.is_null() || (out_record as usize) % align_of::<AnPluginMessageV1>() != 0 {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    if out_capacity < size_of::<AnPluginMessageV1>() as u32 {
      return AN_STATUS_BUFFER_TOO_SMALL;
    }
    let output = match checked_range(out_record as usize, out_capacity as usize) {
      Some(range) => range,
      None => return AN_STATUS_INVALID_ARGUMENT
    };
    if buffer_capacity != 0 && buffer.is_null() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    if buffer_capacity as usize > PLUGIN_MESSAGES_MAX_PAYLOAD_BYTES {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let buffer_range = if buffer_capacity == 0 {
      None
    } else {
      let range = match checked_range(buffer as usize, buffer_capacity as usize) {
        Some(range) => range,
        None => return AN_STATUS_INVALID_ARGUMENT
      };
      if overlaps(&output, &range) {
        return AN_STATUS_INVALID_ARGUMENT;
      }
      Some(range)
    };
    let service = match owner(context) {
      Ok(service) => service,
      Err(status) => return status
    };
    let lease = match service.admit_lease(context) {
      Ok(lease) => lease,
      Err(status) => return status
    };
    // The C caller's buffer may be uninitialized storage. Give the Rust broker
    // an initialized bounded scratch buffer, then perform raw writes to the
    // caller only after a successful pull, while the lease is still held.
    let mut scratch = [0u8; PLUGIN_MESSAGES_MAX_PAYLOAD_BYTES];
    let scratch_capacity = buffer_capacity as usize;
    let mut record = AnPluginMessageV1::default();
    let status = if buffer_range.is_some() {
      service.pull_with_lease(&lease, &mut record, &mut scratch[..scratch_capacity])
    } else {
      service.pull_with_lease(&lease, &mut record, &mut [])
    };
    if status == AN_OK && record.buffer_len != 0 {
      // `buffer_range` guarantees the caller supplied a non-null writable
      // range large enough for this copy. Do not construct a Rust slice over
      // its possibly-uninitialized bytes.
      unsafe {
        ptr::copy_nonoverlapping(scratch.as_ptr(), buffer, record.buffer_len as usize);
      }
    }
    if matches!(status, AN_OK | AN_STATUS_BUFFER_TOO_SMALL) {
      unsafe {
        ptr::write(out_record, record);
      }
    }
    status
  }))
  .unwrap_or(AN_STATUS_FAULT)
}

pub(super) static TABLE: AnPluginMessagesV1 = AnPluginMessagesV1 {
  header: AnHeader {
    struct_size: size_of::<AnPluginMessagesV1>() as u32,
    major: PLUGIN_MESSAGES_ABI_MAJOR,
    minor: PLUGIN_MESSAGES_ABI_MINOR
  },
  send: Some(send),
  pull: Some(pull)
};
