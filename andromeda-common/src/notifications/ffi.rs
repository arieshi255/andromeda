use super::*;
use std::{
  collections::HashMap,
  mem::{align_of, size_of},
  panic::{AssertUnwindSafe, catch_unwind},
  ptr,
  sync::{Arc, Mutex, OnceLock}
};

static ROUTES: OnceLock<Mutex<HashMap<usize, Arc<NotificationService>>>> = OnceLock::new();

pub(super) fn bind(context: usize, service: Arc<NotificationService>) -> Result<(), AnStatus> {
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

pub(super) fn unbind(context: usize, service: Arc<NotificationService>) -> Result<(), AnStatus> {
  let mut routes = ROUTES
    .get_or_init(|| Mutex::new(HashMap::new()))
    .lock()
    .map_err(|_| AN_STATUS_FAULT)?;
  if routes.get(&context).is_some_and(|old| Arc::ptr_eq(old, &service)) {
    routes.remove(&context);
  }
  Ok(())
}

fn owner(context: *mut c_void) -> Result<Arc<NotificationService>, AnStatus> {
  ROUTES
    .get()
    .and_then(|routes| routes.lock().ok()?.get(&(context as usize)).cloned())
    .ok_or(AN_STATUS_REVOKED)
}

unsafe extern "C" fn pull(context: *mut c_void, out_record: *mut AnNotificationV1, out_capacity: u32) -> AnStatus {
  catch_unwind(AssertUnwindSafe(|| {
    if out_record.is_null() || (out_record as usize) % align_of::<AnNotificationV1>() != 0 {
      return AN_STATUS_INVALID_ARGUMENT;
    }
    if out_capacity < size_of::<AnNotificationV1>() as u32 {
      return AN_STATUS_BUFFER_TOO_SMALL;
    }
    unsafe {
      ptr::write(
        out_record,
        AnNotificationV1 {
          header: header::<AnNotificationV1>(),
          ..Default::default()
        }
      );
    }
    let service = match owner(context) {
      Ok(service) => service,
      Err(status) => return status
    };
    let mut record = AnNotificationV1::default();
    let status = service.pull(context, &mut record);
    unsafe { ptr::write(out_record, record) };
    status
  }))
  .unwrap_or(AN_STATUS_FAULT)
}

pub(super) static TABLE: AnNotificationsV1 = AnNotificationsV1 {
  header: AnHeader {
    struct_size: size_of::<AnNotificationsV1>() as u32,
    major: NOTIFICATIONS_ABI_MAJOR,
    minor: NOTIFICATIONS_ABI_MINOR
  },
  pull: Some(pull)
};
