use super::*;
use std::{
  collections::HashMap,
  mem::{align_of, size_of},
  panic::{AssertUnwindSafe, catch_unwind},
  sync::{Mutex, OnceLock}
};
static ROUTES: OnceLock<Mutex<HashMap<usize, Arc<ObjectLifecycleService>>>> = OnceLock::new();
pub(super) fn bind(context: usize, service: Arc<ObjectLifecycleService>) -> Result<(), AnStatus> {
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
fn owner(context: *mut c_void) -> Result<Arc<ObjectLifecycleService>, AnStatus> {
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
unsafe fn filter(input: *const AnObjectLifecycleFilterV1) -> Result<Filter, AnStatus> {
  if input.is_null() || input as usize % align_of::<AnObjectLifecycleFilterV1>() != 0 {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  let f = unsafe { &*input };
  if f.header.struct_size != 40 || f.header.major != 1 || f.header.minor != 0 || f.reserved != 0 {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  match f.kind {
    FILTER_ALL if f.object_id == 0 && f.name.is_null() && f.name_len == 0 => Ok(Filter::All),
    FILTER_ID if f.name.is_null() && f.name_len == 0 => Ok(Filter::Id(f.object_id)),
    FILTER_NAME if f.object_id == 0 && !f.name.is_null() && f.name_len > 0 && f.name_len as usize <= MAX_NAME => Ok(
      Filter::Name(unsafe { std::slice::from_raw_parts(f.name, f.name_len as usize) }.to_vec())
    ),
    _ => Err(AN_STATUS_INVALID_ARGUMENT)
  }
}
fn guarded(f: impl FnOnce() -> Result<(), AnStatus>) -> AnStatus {
  catch_unwind(AssertUnwindSafe(f))
    .unwrap_or(Err(AN_STATUS_FAULT))
    .map_or_else(|s| s, |_| AN_OK)
}
unsafe extern "C" fn describe(c: *mut c_void, op: u64, out: *mut AnObjectLifecycleOperationV1, n: u32) -> AnStatus {
  guarded(|| {
    unsafe { output(out, n) }?;
    unsafe { out.write(owner(c)?.describe(c, op)?) };
    Ok(())
  })
}
unsafe extern "C" fn subscribe(
  c: *mut c_void,
  op: u64,
  phase: u32,
  f: *const AnObjectLifecycleFilterV1,
  callback: Option<AnObjectLifecycleCallback>,
  user: *mut c_void,
  out: *mut Handle,
  n: u32
) -> AnStatus {
  guarded(|| {
    unsafe { output(out, n) }?;
    let owner = owner(c)?;
    owner.registry.validate(c)?;
    let filter = unsafe { filter(f) }?;
    let handle = owner.subscribe(
      c,
      op,
      phase,
      filter,
      callback.ok_or(AN_STATUS_INVALID_ARGUMENT)?,
      user as usize
    )?;
    unsafe { out.write(handle) };
    Ok(())
  })
}
unsafe fn cleanup(c: *mut c_void, h: Handle, out: *mut AnSubscriptionStateV1, n: u32, cancel: bool) -> AnStatus {
  guarded(|| {
    unsafe { output(out, n) }?;
    unsafe { out.write(owner(c)?.cleanup(c, h, cancel, false)?) };
    Ok(())
  })
}
unsafe extern "C" fn unsubscribe(c: *mut c_void, h: Handle, out: *mut AnSubscriptionStateV1, n: u32) -> AnStatus {
  unsafe { cleanup(c, h, out, n, true) }
}
unsafe extern "C" fn quiescence(c: *mut c_void, h: Handle, out: *mut AnSubscriptionStateV1, n: u32) -> AnStatus {
  unsafe { cleanup(c, h, out, n, false) }
}
unsafe extern "C" fn release(c: *mut c_void, h: Handle) -> AnStatus {
  guarded(|| owner(c)?.cleanup(c, h, false, true).map(|_| ()))
}
pub(super) static TABLE: AnObjectLifecycleV1 = AnObjectLifecycleV1 {
  header: AnHeader {
    struct_size: 56,
    major: 1,
    minor: 0
  },
  describe: Some(describe),
  subscribe: Some(subscribe),
  unsubscribe: Some(unsubscribe),
  quiescence: Some(quiescence),
  release: Some(release)
};
