use super::*;
use std::{
  collections::HashMap,
  mem::size_of,
  panic::{AssertUnwindSafe, catch_unwind},
  sync::OnceLock
};

static ROUTES: OnceLock<Mutex<HashMap<usize, Arc<Service>>>> = OnceLock::new();
pub(super) fn bind(context: usize, service: Arc<Service>) -> Result<(), AnStatus> {
  let mut routes = ROUTES
    .get_or_init(|| Mutex::new(HashMap::new()))
    .lock()
    .map_err(|_| AN_STATUS_FAULT)?;
  if let Some(old) = routes.get(&context) {
    if !Arc::ptr_eq(old, &service) {
      return Err(AN_STATUS_STALE);
    }
  }
  routes.insert(context, service);
  Ok(())
}
fn owner(context: *mut c_void) -> Result<Arc<Service>, AnStatus> {
  ROUTES
    .get()
    .and_then(|r| r.lock().ok()?.get(&(context as usize)).cloned())
    .ok_or(AN_STATUS_REVOKED)
}
unsafe fn output<T: Default>(pointer: *mut T, capacity: u32) -> Result<(), AnStatus> {
  if pointer.is_null() {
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
unsafe extern "C" fn snapshot(context: *mut c_void, out: *mut AnFfxivClientStateSnapshotV1, capacity: u32) -> AnStatus {
  guarded(|| {
    unsafe { output(out, capacity) }?;
    let owner = owner(context)?;
    owner.live(context)?;
    unsafe { out.write(owner.snapshot(owner.stream.snapshot())) };
    Ok(())
  })
}
unsafe extern "C" fn subscribe(
  context: *mut c_void,
  callback: Option<AnFfxivClientStateCallback>,
  userdata: *mut c_void,
  handle: *mut Handle,
  handle_capacity: u32,
  snapshot: *mut AnFfxivClientStateSnapshotV1,
  snapshot_capacity: u32
) -> AnStatus {
  guarded(|| {
    let handle_result = unsafe { output(handle, handle_capacity) };
    let snapshot_result = unsafe { output(snapshot, snapshot_capacity) };
    handle_result?;
    snapshot_result?;
    let callback = callback.ok_or(AN_STATUS_INVALID_ARGUMENT)?;
    let (result, initial) = owner(context)?.subscribe(context, callback, userdata as usize)?;
    unsafe {
      handle.write(result);
      snapshot.write(initial);
    }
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
pub(super) static TABLE: AnFfxivClientStateV1 = AnFfxivClientStateV1 {
  header: AnHeader {
    struct_size: size_of::<AnFfxivClientStateV1>() as u32,
    major: 1,
    minor: 0
  },
  snapshot: Some(snapshot),
  subscribe: Some(subscribe),
  unsubscribe: Some(unsubscribe),
  quiescence: Some(quiescence),
  release: Some(release)
};
