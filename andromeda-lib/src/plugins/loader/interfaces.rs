use std::{
  ffi::c_void,
  panic::{AssertUnwindSafe, catch_unwind},
  ptr
};

use andromeda_abi::{
  AN_OK, AN_STATUS_FAULT, AN_STATUS_INVALID_ARGUMENT, AN_STATUS_NOT_FOUND, AN_STATUS_REVOKED, AN_STATUS_VERSION,
  AnFfxivPlayerV1, AnHeader, AnMemoryV1, AnScanV1, AnStatus, AnStr, AnUiV1
};

use crate::ui::plugin_api::TABLE;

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

pub(super) fn compatible_table(header: &AnHeader, requested_major: u32, min_minor: u32, min_size: u32) -> bool {
  header.major == requested_major && header.minor >= min_minor && header.struct_size >= min_size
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
  unsafe { *output = ptr::null() };
  let Some(session) = lookup_session(context) else {
    return AN_STATUS_REVOKED;
  };
  if session.is_revoked() {
    return AN_STATUS_REVOKED;
  }
  let Ok(name) = copy_host_string(name) else {
    return AN_STATUS_INVALID_ARGUMENT;
  };
  if name == "common.runtime" {
    let runtime = unsafe { &*session.runtime() };
    if !compatible_table(&runtime.header, requested_major, min_minor, min_size) {
      return AN_STATUS_VERSION;
    }
    unsafe { *output = session.runtime().cast() };
    return AN_OK;
  }
  if name == "ui.immediate" {
    if !compatible_table(&TABLE.header, requested_major, min_minor, min_size) {
      return AN_STATUS_VERSION;
    }
    unsafe { *output = &TABLE as *const AnUiV1 as *const c_void };
    return AN_OK;
  }
  if name == "common.memory" {
    if !compatible_table(
      &crate::plugins::common_api::MEMORY_TABLE.header,
      requested_major,
      min_minor,
      min_size
    ) {
      return AN_STATUS_VERSION;
    }
    unsafe { *output = (&crate::plugins::common_api::MEMORY_TABLE as *const AnMemoryV1).cast() };
    return AN_OK;
  }
  if name == "common.scan" {
    if !compatible_table(
      &crate::plugins::common_api::SCAN_TABLE.header,
      requested_major,
      min_minor,
      min_size
    ) {
      return AN_STATUS_VERSION;
    }
    unsafe { *output = (&crate::plugins::common_api::SCAN_TABLE as *const AnScanV1).cast() };
    return AN_OK;
  }
  if name == "game.ffxiv.player" {
    let Some(table) = crate::plugins::game_api::table() else {
      return AN_STATUS_NOT_FOUND;
    };
    if !compatible_table(&table.header, requested_major, min_minor, min_size) {
      return AN_STATUS_VERSION;
    }
    unsafe { *output = (table as *const AnFfxivPlayerV1).cast() };
    return AN_OK;
  }
  AN_STATUS_NOT_FOUND
}
