use super::*;
use std::{
  collections::HashMap,
  mem::{align_of, size_of},
  panic::{AssertUnwindSafe, catch_unwind},
  sync::OnceLock
};

static ROUTES: OnceLock<Mutex<HashMap<usize, Arc<FrameworkService>>>> = OnceLock::new();
pub(super) fn bind(context: usize, service: Arc<FrameworkService>) -> Result<(), AnStatus> {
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
fn owner(context: *mut c_void) -> Result<Arc<FrameworkService>, AnStatus> {
  ROUTES
    .get()
    .and_then(|r| r.lock().ok()?.get(&(context as usize)).cloned())
    .ok_or(AN_STATUS_REVOKED)
}
unsafe fn output<T: Default>(pointer: *mut T, capacity: u32) -> Result<(), AnStatus> {
  if pointer.is_null() || (pointer as usize) % align_of::<T>() != 0 {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  if capacity < size_of::<T>() as u32 {
    return Err(AN_STATUS_BUFFER_TOO_SMALL);
  }
  unsafe { pointer.write(T::default()) };
  Ok(())
}
fn guarded(operation: impl FnOnce() -> Result<(), AnStatus>) -> AnStatus {
  catch_unwind(AssertUnwindSafe(operation))
    .unwrap_or(Err(AN_STATUS_FAULT))
    .map_or_else(|s| s, |_| AN_OK)
}
unsafe fn register(
  context: *mut c_void,
  callback: Option<AnFrameworkCallback>,
  user: *mut c_void,
  handle: *mut Handle,
  capacity: u32,
  once: bool
) -> AnStatus {
  guarded(|| {
    unsafe { output(handle, capacity) }?;
    let result = owner(context)?.subscribe(
      context,
      callback.ok_or(AN_STATUS_INVALID_ARGUMENT)?,
      user as usize,
      once
    )?;
    unsafe { handle.write(result) };
    Ok(())
  })
}
unsafe extern "C" fn subscribe(
  context: *mut c_void,
  callback: Option<AnFrameworkCallback>,
  user: *mut c_void,
  handle: *mut Handle,
  capacity: u32
) -> AnStatus {
  unsafe { register(context, callback, user, handle, capacity, false) }
}
unsafe extern "C" fn schedule(
  context: *mut c_void,
  callback: Option<AnFrameworkCallback>,
  user: *mut c_void,
  handle: *mut Handle,
  capacity: u32
) -> AnStatus {
  unsafe { register(context, callback, user, handle, capacity, true) }
}
unsafe fn cleanup(
  context: *mut c_void,
  handle: Handle,
  out: *mut AnSubscriptionStateV1,
  capacity: u32,
  cancel: bool
) -> AnStatus {
  guarded(|| {
    unsafe { output(out, capacity) }?;
    let result = owner(context)?.cleanup(context, handle, cancel, false)?;
    unsafe { out.write(result) };
    Ok(())
  })
}
unsafe extern "C" fn unsubscribe(
  context: *mut c_void,
  handle: Handle,
  out: *mut AnSubscriptionStateV1,
  capacity: u32
) -> AnStatus {
  unsafe { cleanup(context, handle, out, capacity, true) }
}
unsafe extern "C" fn quiescence(
  context: *mut c_void,
  handle: Handle,
  out: *mut AnSubscriptionStateV1,
  capacity: u32
) -> AnStatus {
  unsafe { cleanup(context, handle, out, capacity, false) }
}
unsafe extern "C" fn release(context: *mut c_void, handle: Handle) -> AnStatus {
  guarded(|| owner(context)?.cleanup(context, handle, false, true).map(|_| ()))
}
unsafe extern "C" fn is_thread(context: *mut c_void, out: *mut u32, capacity: u32) -> AnStatus {
  guarded(|| {
    unsafe { output(out, capacity) }?;
    let result = owner(context)?.is_framework_thread(context)?;
    unsafe { out.write(u32::from(result)) };
    Ok(())
  })
}
pub(super) static TABLE: AnFrameworkV1 = AnFrameworkV1 {
  header: AnHeader {
    struct_size: size_of::<AnFrameworkV1>() as u32,
    major: 1,
    minor: 0
  },
  subscribe_update: Some(subscribe),
  run_on_next_tick: Some(schedule),
  unsubscribe: Some(unsubscribe),
  quiescence: Some(quiescence),
  release: Some(release),
  is_framework_thread: Some(is_thread)
};
