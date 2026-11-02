use super::*;
use std::{
  collections::HashMap,
  mem::{align_of, size_of},
  ops::Range,
  panic::{AssertUnwindSafe, catch_unwind},
  ptr,
  sync::{Arc, Mutex, OnceLock}
};

static ROUTES: OnceLock<Mutex<HashMap<usize, Arc<EnrichedChatService>>>> = OnceLock::new();

pub(super) fn bind(context: usize, service: Arc<EnrichedChatService>) -> Result<(), AnStatus> {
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

pub(super) fn unbind(context: usize, service: Arc<EnrichedChatService>) -> Result<(), AnStatus> {
  let mut routes = ROUTES
    .get_or_init(|| Mutex::new(HashMap::new()))
    .lock()
    .map_err(|_| AN_STATUS_FAULT)?;
  if routes.get(&context).is_some_and(|old| Arc::ptr_eq(old, &service)) {
    routes.remove(&context);
  }
  Ok(())
}

fn owner(context: *mut c_void) -> Result<Arc<EnrichedChatService>, AnStatus> {
  ROUTES
    .get()
    .and_then(|routes| routes.lock().ok()?.get(&(context as usize)).cloned())
    .ok_or(AN_STATUS_REVOKED)
}

fn checked_range(address: usize, length: usize) -> Option<Range<usize>> {
  if length > isize::MAX as usize {
    return None;
  }
  let end = address.checked_add(length)?;
  Some(address..end)
}

fn overlaps(left: &Range<usize>, right: &Range<usize>) -> bool {
  left.start < right.end && right.start < left.end
}

unsafe extern "C" fn pull(
  context: *mut c_void,
  out_event: *mut AnEnrichedChatEventV1,
  out_capacity: u32,
  buffer: *mut u8,
  buffer_capacity: u32
) -> AnStatus {
  catch_unwind(AssertUnwindSafe(|| {
    if out_event.is_null() || (out_event as usize) % align_of::<AnEnrichedChatEventV1>() != 0 {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    if out_capacity < size_of::<AnEnrichedChatEventV1>() as u32 {
      return AN_STATUS_BUFFER_TOO_SMALL;
    }
    let output_range = match checked_range(out_event as usize, out_capacity as usize) {
      Some(range) => range,
      None => return AN_STATUS_INVALID_ARGUMENT
    };
    if buffer_capacity != 0 && buffer.is_null() {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    let buffer_range = if buffer_capacity == 0 {
      None
    } else {
      let range = match checked_range(buffer as usize, buffer_capacity as usize) {
        Some(range) => range,
        None => return AN_STATUS_INVALID_ARGUMENT
      };
      if overlaps(&output_range, &range) {
        return AN_STATUS_INVALID_ARGUMENT;
      }
      Some(range)
    };
    let service = match owner(context) {
      Ok(service) => service,
      Err(status) => return status
    };
    let mut event = AnEnrichedChatEventV1::default();
    let status = if buffer_range.is_some() {
      // As with the v1 table, arbitrary pointer liveness is the C caller's
      // obligation; arithmetic, null, alignment and overlap are checked here.
      let buffer = unsafe { std::slice::from_raw_parts_mut(buffer, buffer_capacity as usize) };
      service.pull(context, &mut event, buffer)
    } else {
      service.pull(context, &mut event, &mut [])
    };
    unsafe {
      ptr::write(out_event, event);
    }
    status
  }))
  .unwrap_or(AN_STATUS_FAULT)
}

pub(super) static TABLE: AnEnrichedChatV1 = AnEnrichedChatV1 {
  header: AnHeader {
    struct_size: size_of::<AnEnrichedChatV1>() as u32,
    major: ENRICHED_CHAT_ABI_MAJOR,
    minor: ENRICHED_CHAT_ABI_MINOR
  },
  pull: Some(pull)
};
