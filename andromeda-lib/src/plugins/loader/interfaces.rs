use std::{
  ffi::c_void,
  panic::{catch_unwind, AssertUnwindSafe},
  ptr
};

use andromeda_abi::{AnStatus, AnStr, AN_OK, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_REVOKED};

use super::{model::*, session::*};

pub(super) fn copy_host_string(value: AnStr) -> Result<String, AnStatus> {
  if value.ptr.is_null() {
    return if value.len == 0 {
      Ok(String::new())
    } else {
      Err(AN_STATUS_INVALID_ARGUMENT)
    };
  }
  if value.len > MAX_HOST_STRING || value.len > usize::MAX as u64 {
    return Err(AN_STATUS_INVALID_ARGUMENT);
  }
  let bytes = unsafe { std::slice::from_raw_parts(value.ptr, value.len as usize) };
  String::from_utf8(bytes.to_vec()).map_err(|_| AN_STATUS_INVALID_ARGUMENT)
}

pub(super) unsafe extern "C" fn host_log(context: *mut c_void, level: u32, message: AnStr) -> AnStatus {
  catch_unwind(AssertUnwindSafe(|| unsafe { host_log_impl(context, level, message) })).unwrap_or(AN_STATUS_FAULT)
}

pub(super) unsafe fn host_log_impl(context: *mut c_void, level: u32, message: AnStr) -> AnStatus {
  let Some(session) = lookup_session(context) else {
    return AN_STATUS_REVOKED;
  };
  if session.is_revoked() {
    return AN_STATUS_REVOKED;
  }
  // Stop may log synchronously after work admission closes. Other threads
  // must retain admission through the final read of plugin-owned bytes.
  let _admitted = if stop_callback_authorized(session.id) {
    None
  } else {
    match crate::plugins::common_api::services().admit_session(session.id) {
      Ok(guard) => Some(guard),
      Err(status) => return status
    }
  };
  let Ok(message) = copy_host_string(message) else {
    return AN_STATUS_INVALID_ARGUMENT;
  };
  match level {
    0 => log::error!("[plugin:{}] {}", session.id, message),
    1 => log::warn!("[plugin:{}] {}", session.id, message),
    _ => log::info!("[plugin:{}] {}", session.id, message)
  }
  AN_OK
}

pub(super) unsafe extern "C" fn host_query(
  context: *mut c_void,
  name: AnStr,
  requested_major: u32,
  min_minor: u32,
  min_size: u32,
  output: *mut *const c_void
) -> AnStatus {
  catch_unwind(AssertUnwindSafe(|| unsafe {
    host_query_impl(context, name, requested_major, min_minor, min_size, output)
  }))
  .unwrap_or(AN_STATUS_FAULT)
}

pub(super) unsafe fn host_query_impl(
  context: *mut c_void,
  name: AnStr,
  requested_major: u32,
  min_minor: u32,
  min_size: u32,
  output: *mut *const c_void
) -> AnStatus {
  if output.is_null() {
    return AN_STATUS_INVALID_ARGUMENT;
  }
  let Some(session) = lookup_session(context) else {
    return AN_STATUS_REVOKED;
  };
  if session.is_revoked() {
    return AN_STATUS_REVOKED;
  }
  if !callback_authorized(session.id) {
    return AN_STATUS_REVOKED;
  }
  let _admitted = if stop_callback_authorized(session.id) {
    None
  } else {
    match crate::plugins::common_api::services().admit_session(session.id) {
      Ok(guard) => Some(guard),
      Err(status) => return status
    }
  };
  unsafe { *output = ptr::null() };
  let Ok(name) = copy_host_string(name) else {
    return AN_STATUS_INVALID_ARGUMENT;
  };
  if name == "common.lifecycle" {
    session.mark_lifecycle_interest();
  }
  match crate::adapters::query_interface(context, &name, requested_major, min_minor, min_size) {
    Ok(table) => {
      unsafe { *output = table };
      AN_OK
    }
    Err(status) => status
  }
}
