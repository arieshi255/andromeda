use super::*;
use std::{
  collections::HashMap,
  mem::{align_of, size_of},
  panic::{AssertUnwindSafe, catch_unwind},
  sync::{Mutex, OnceLock}
};

static ROUTES: OnceLock<Mutex<HashMap<usize, Arc<InterceptionService>>>> = OnceLock::new();
pub(super) fn bind(context: usize, service: Arc<InterceptionService>) -> Result<(), AnStatus> {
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
fn owner(context: *mut c_void) -> Result<Arc<InterceptionService>, AnStatus> {
  ROUTES
    .get()
    .and_then(|r| r.lock().ok()?.get(&(context as usize)).cloned())
    .ok_or(AN_STATUS_REVOKED)
}
unsafe fn output<T: Default>(out: *mut T, capacity: u32) -> Result<(), AnStatus> {
  if out.is_null() || out as usize % align_of::<T>() != 0 {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  if capacity < size_of::<T>() as u32 {
    return Err(AN_STATUS_BUFFER_TOO_SMALL);
  }
  unsafe { out.write(T::default()) };
  Ok(())
}
fn guarded(operation: impl FnOnce() -> Result<(), AnStatus>) -> AnStatus {
  catch_unwind(AssertUnwindSafe(operation))
    .unwrap_or(Err(AN_STATUS_FAULT))
    .map_or_else(|s| s, |_| AN_OK)
}
unsafe extern "C" fn describe(
  context: *mut c_void,
  operation: u64,
  out: *mut AnInterceptionOperationV1,
  capacity: u32
) -> AnStatus {
  guarded(|| {
    unsafe { output(out, capacity) }?;
    let result = owner(context)?.describe(context, operation)?;
    unsafe { out.write(result) };
    Ok(())
  })
}
unsafe extern "C" fn subscribe(
  context: *mut c_void,
  operation: u64,
  phase: u32,
  callback: Option<AnInterceptionCallback>,
  user: *mut c_void,
  out: *mut Handle,
  capacity: u32
) -> AnStatus {
  guarded(|| {
    unsafe { output(out, capacity) }?;
    let result = owner(context)?.subscribe(
      context,
      operation,
      phase,
      callback.ok_or(AN_STATUS_INVALID_ARGUMENT)?,
      user as usize
    )?;
    unsafe { out.write(result) };
    Ok(())
  })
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
pub(super) static TABLE: AnInterceptionV1 = AnInterceptionV1 {
  header: AnHeader {
    struct_size: size_of::<AnInterceptionV1>() as u32,
    major: 1,
    minor: 0
  },
  describe: Some(describe),
  subscribe: Some(subscribe),
  unsubscribe: Some(unsubscribe),
  quiescence: Some(quiescence),
  release: Some(release)
};
