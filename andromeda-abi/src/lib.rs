//! Canonical, dependency-free declarations for the Andromeda native plugin ABI.
//!
//! These types are the Rust mirror of `include/andromeda.h`. They describe the
//! stable boundary only; they do not implement loading, UI, game adapters, or
//! any memory-safety sandbox. Rust wrappers may be layered on these declarations
//! without changing the ABI.
//!
//! The canonical C ABI header (`andromeda-abi/include/andromeda.h`) is the source-level
//! contract for non-Rust consumers. `docs/plugin-developer.md`
//! explains deployment and lifecycle policy; this crate only describes the
//! versioned tables, callback signatures, borrowed spans, and status values
//! exchanged across the DLL boundary.
//!
//! Every table begins with [`AnHeader`]. Consumers negotiate a major version,
//! accept only a supported minor version, and read only the complete prefix
//! covered by `struct_size`. [`AnStatus`] is the native result channel:
//! `AN_OK` is success, while a negative value is an explicit capability,
//! lifecycle, validation, or fault result. No Rust ownership is transferred by
//! a raw pointer or callback field unless a table's contract says so.
//! Plugin lifecycle callbacks are serialized, but the host may deliver them on
//! different render callback threads over the plugin lifetime. The ABI does
//! not silently assert `Send` for plugin state. Plugin-owned state and callback
//! userdata must support exclusive serialized handoffs on different OS
//! threads, with any required synchronization and happens-before ordering;
//! affine resources must not be used or destroyed incompatibly. Invalid use
//! may be undefined behavior, which the host does not detect or repair, and
//! existing unsafe legacy binaries are not made safe by this contract.
//!
//! [`commands`] is an optional, generic `game.commands` service. It carries a
//! normalized token plus borrowed argument bytes and dispatches synchronously
//! on the native caller's thread. It is deliberately not a game-specific chat
//! or UI ABI. Callback owners must keep static callback state or raw userdata
//! alive through unregister, nonblocking quiescence, and release.

use core::ffi::c_void;
use core::mem::{offset_of, size_of};
use core::ptr;

pub mod chat;
pub mod commands;
pub mod framework;
pub mod interception;
pub mod lifecycle;
pub mod native;
pub mod notifications;
pub mod object_lifecycle;
pub mod plugin_messages;
pub mod ui_actions;

pub const ABI_MAJOR: u32 = 1;
pub const ABI_MINOR: u32 = 0;

pub const AN_OK: AnStatus = 0;
pub const AN_STATUS_INVALID_ARGUMENT: AnStatus = -1;
pub const AN_STATUS_UNSUPPORTED: AnStatus = -2;
pub const AN_STATUS_VERSION: AnStatus = -3;
pub const AN_STATUS_BUFFER_TOO_SMALL: AnStatus = -4;
pub const AN_STATUS_STALE: AnStatus = -5;
pub const AN_STATUS_REVOKED: AnStatus = -6;
pub const AN_STATUS_NOT_READY: AnStatus = -7;
pub const AN_STATUS_NOT_FOUND: AnStatus = -8;
pub const AN_STATUS_AMBIGUOUS: AnStatus = -9;
pub const AN_STATUS_PARTIAL: AnStatus = -10;
pub const AN_STATUS_FAULT: AnStatus = -11;

pub const COMMON_RUNTIME: &[u8] = b"common.runtime";
pub const COMMON_MEMORY: &[u8] = b"common.memory";
pub const COMMON_SCAN: &[u8] = b"common.scan";
pub const UI_IMMEDIATE: &[u8] = b"ui.immediate";

/// Signed status returned by every ABI operation.
///
/// `AN_OK` is success. Negative constants describe a rejected operation; in
/// particular, `AN_STATUS_FAULT` means callback/native fault handling rather
/// than successful command consumption. Callers must propagate or explicitly
/// handle these values instead of treating every nonzero result as a boolean.
pub type AnStatus = i32;

/// Version and readable-prefix size at the front of every ABI table.
///
/// The C ABI is stable by prefix: a newer producer may append fields, while a
/// consumer must read only fields covered by `struct_size` and its requested
/// major/minor contract.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnHeader {
  pub struct_size: u32,
  pub major: u32,
  pub minor: u32
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
/// A borrowed byte span crossing the ABI boundary.
///
/// The producer owns the bytes and controls their lifetime. Consumers must
/// validate the pointer/length pair and copy data they need after the callback
/// or call returns; this type never transfers allocation ownership.
pub struct AnStr {
  pub ptr: *const u8,
  pub len: u64
}

impl Default for AnStr {
  fn default() -> Self {
    Self {
      ptr: ptr::null(),
      len: 0
    }
  }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnInterfaceTable {
  pub header: AnHeader
}

pub type AnLogFn = unsafe extern "C" fn(session_context: *mut c_void, level: u32, message: AnStr) -> AnStatus;
pub type AnQueryInterfaceFn = unsafe extern "C" fn(
  session_context: *mut c_void,
  name: AnStr,
  requested_major: u32,
  min_minor: u32,
  min_size: u32,
  out_table: *mut *const c_void
) -> AnStatus;

pub type AnUiCloseFn = unsafe extern "C" fn(frame_token: u64, scope_token: u64, user: *mut c_void) -> AnStatus;
pub type AnUiPanelExFn = unsafe extern "C" fn(
  frame_token: u64,
  scope_token: u64,
  id: u64,
  title: AnStr,
  options: u32,
  is_open: *mut u8,
  body: Option<AnUiScopeFn>,
  user: *mut c_void,
  on_close: Option<AnUiCloseFn>,
  close_user: *mut c_void
) -> AnStatus;
pub const AN_UI_WINDOW_NO_CLOSE_BUTTON: u32 = 1;
pub const AN_UI_WINDOW_NO_TITLE_BAR: u32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnHostV1 {
  pub header: AnHeader,
  pub session_context: *mut c_void,
  pub log: Option<AnLogFn>,
  pub query_interface: Option<AnQueryInterfaceFn>
}

impl Default for AnHostV1 {
  fn default() -> Self {
    Self {
      header: AnHeader::default(),
      session_context: ptr::null_mut(),
      log: None,
      query_interface: None
    }
  }
}

pub type AnPluginStartFn = unsafe extern "C" fn(plugin_context: *mut c_void, host: *const AnHostV1) -> AnStatus;
pub type AnPluginFrameFn =
  unsafe extern "C" fn(plugin_context: *mut c_void, frame_token: u64, scope_token: u64) -> AnStatus;
pub type AnPluginStopFn = unsafe extern "C" fn(plugin_context: *mut c_void, reason: u32) -> AnStatus;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnPluginV1 {
  pub header: AnHeader,
  pub plugin_context: *mut c_void,
  pub start: Option<AnPluginStartFn>,
  pub frame: Option<AnPluginFrameFn>,
  pub stop: Option<AnPluginStopFn>
}

impl Default for AnPluginV1 {
  fn default() -> Self {
    Self {
      header: AnHeader::default(),
      plugin_context: ptr::null_mut(),
      start: None,
      frame: None,
      stop: None
    }
  }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnRuntimeV1 {
  pub header: AnHeader,
  pub session_id: u64,
  pub architecture: u32,
  pub reserved: u32,
  pub game_fingerprint: AnStr,
  pub human_version: AnStr
}

impl Default for AnRuntimeV1 {
  fn default() -> Self {
    Self {
      header: AnHeader::default(),
      session_id: 0,
      architecture: 0,
      reserved: 0,
      game_fingerprint: AnStr::default(),
      human_version: AnStr::default()
    }
  }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnMemoryRegionV1 {
  pub header: AnHeader,
  pub base: u64,
  pub size: u64,
  pub protection: u32,
  pub state: u32,
  pub kind: u32,
  pub reserved: u32
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnModuleV1 {
  pub header: AnHeader,
  pub handle: u64,
  pub generation: u64,
  pub base: u64,
  pub size: u64,
  pub timestamp: u32,
  pub machine: u32,
  pub sha256: [u8; 32]
}

pub type AnMemoryQueryFn = unsafe extern "C" fn(
  session_context: *mut c_void,
  address: u64,
  out_region: *mut AnMemoryRegionV1,
  out_capacity: u32
) -> AnStatus;
pub type AnMemoryReadFn = unsafe extern "C" fn(
  session_context: *mut c_void,
  address: u64,
  buffer: *mut u8,
  len: u64,
  out_transferred: *mut u64
) -> AnStatus;
pub type AnMemoryWriteFn = unsafe extern "C" fn(
  session_context: *mut c_void,
  address: u64,
  buffer: *const u8,
  len: u64,
  out_transferred: *mut u64
) -> AnStatus;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnMemoryV1 {
  pub header: AnHeader,
  pub query: Option<AnMemoryQueryFn>,
  pub read: Option<AnMemoryReadFn>,
  pub write: Option<AnMemoryWriteFn>
}

impl Default for AnMemoryV1 {
  fn default() -> Self {
    Self {
      header: AnHeader::default(),
      query: None,
      read: None,
      write: None
    }
  }
}

pub type AnModuleOpenFn = unsafe extern "C" fn(
  session_context: *mut c_void,
  name: AnStr,
  out_module: *mut AnModuleV1,
  out_capacity: u32
) -> AnStatus;
pub type AnModuleCloseFn = unsafe extern "C" fn(session_context: *mut c_void, handle: u64, generation: u64) -> AnStatus;
pub type AnScanFn = unsafe extern "C" fn(
  session_context: *mut c_void,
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
) -> AnStatus;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnScanV1 {
  pub header: AnHeader,
  pub module_open: Option<AnModuleOpenFn>,
  pub module_close: Option<AnModuleCloseFn>,
  pub scan: Option<AnScanFn>
}

impl Default for AnScanV1 {
  fn default() -> Self {
    Self {
      header: AnHeader::default(),
      module_open: None,
      module_close: None,
      scan: None
    }
  }
}

pub type AnUiScopeFn = unsafe extern "C" fn(frame_token: u64, scope_token: u64, user: *mut c_void) -> AnStatus;
pub type AnUiPanelFn = unsafe extern "C" fn(
  frame_token: u64,
  scope_token: u64,
  id: u64,
  title: AnStr,
  body: Option<AnUiScopeFn>,
  user: *mut c_void
) -> AnStatus;
pub type AnUiLabelFn = unsafe extern "C" fn(frame_token: u64, scope_token: u64, text: AnStr) -> AnStatus;
pub type AnUiButtonFn =
  unsafe extern "C" fn(frame_token: u64, scope_token: u64, id: u64, text: AnStr, clicked: *mut u8) -> AnStatus;
pub type AnUiCheckboxFn =
  unsafe extern "C" fn(frame_token: u64, scope_token: u64, id: u64, text: AnStr, value: *mut u8) -> AnStatus;
pub type AnUiSliderF32Fn = unsafe extern "C" fn(
  frame_token: u64,
  scope_token: u64,
  id: u64,
  text: AnStr,
  value: *mut f32,
  min: f32,
  max: f32
) -> AnStatus;
/// Edits caller-owned UTF-8 bytes. `len` is the current/in-out byte length;
/// `capacity` bounds both the input read and any output write. `changed` is
/// set to one only when the host committed a changed, complete UTF-8 value.
pub type AnUiInputTextFn = unsafe extern "C" fn(
  frame_token: u64,
  scope_token: u64,
  id: u64,
  label: AnStr,
  bytes: *mut u8,
  len: *mut u32,
  capacity: u32,
  changed: *mut u8
) -> AnStatus;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnUiV1 {
  pub header: AnHeader,
  pub panel: Option<AnUiPanelFn>,
  pub label: Option<AnUiLabelFn>,
  pub button: Option<AnUiButtonFn>,
  pub checkbox: Option<AnUiCheckboxFn>,
  pub slider_f32: Option<AnUiSliderF32Fn>,
  pub panel_ex: Option<AnUiPanelExFn>,
  pub input_text: Option<AnUiInputTextFn>
}

impl Default for AnUiV1 {
  fn default() -> Self {
    Self {
      header: AnHeader::default(),
      panel: None,
      label: None,
      button: None,
      checkbox: None,
      slider_f32: None,
      panel_ex: None,
      input_text: None
    }
  }
}

/// Returns whether a complete field is present in a versioned prefix.
pub const fn field_present(struct_size: u32, offset: usize, field_size: usize) -> bool {
  if offset > u32::MAX as usize || field_size > u32::MAX as usize {
    return false;
  }
  let offset = offset as u32;
  let field_size = field_size as u32;
  offset <= struct_size && field_size <= struct_size - offset
}

/// Reads only `struct_size`, then validates the complete header before reading
/// its major/minor fields. `available` is the readable byte capacity supplied by
/// the caller, not a promise made by the pointer itself.
///
/// # Safety
///
/// `header` must be null or point to at least `available` readable bytes when
/// `available` is non-zero. This helper uses an unaligned read for the first
/// field, so the pointer need not be naturally aligned.
pub unsafe fn header_prefix_size(header: *const AnHeader, available: u32) -> Option<u32> {
  if header.is_null() || available < size_of::<u32>() as u32 {
    return None;
  }
  let declared_size = unsafe { ptr::read_unaligned(header.cast::<u32>()) };
  if declared_size < size_of::<AnHeader>() as u32 || declared_size > available {
    return None;
  }
  Some(declared_size)
}

/// Validates a header without dereferencing fields until its complete prefix is
/// known to fit inside `available`. All header fields are read unaligned, so the
/// pointer need not be naturally aligned.
///
/// # Safety
///
/// `header` must point to readable bytes through the declared header prefix, and
/// `available` must describe that readable capacity.
pub unsafe fn header_matches(header: *const AnHeader, available: u32, expected_major: u32, minimum_minor: u32) -> bool {
  let Some(declared_size) = (unsafe { header_prefix_size(header, available) }) else {
    return false;
  };
  if !field_present(declared_size, 0, size_of::<AnHeader>()) {
    return false;
  }
  let major = unsafe { ptr::read_unaligned(header.cast::<u8>().add(offset_of!(AnHeader, major)).cast::<u32>()) };
  let minor = unsafe { ptr::read_unaligned(header.cast::<u8>().add(offset_of!(AnHeader, minor)).cast::<u32>()) };
  major == expected_major && minor >= minimum_minor
}

pub const fn complete_prefix(capacity: u32, field_ends: &[usize]) -> u32 {
  let mut result = 0;
  let mut index = 0;
  while index < field_ends.len() {
    let end = field_ends[index];
    if end > u32::MAX as usize {
      break;
    }
    let end = end as u32;
    if end <= capacity {
      result = end;
    } else {
      break;
    }
    index += 1;
  }
  result
}

pub const AN_PLUGIN_V1_FIELD_ENDS: &[usize] = &[
  size_of::<AnHeader>(),
  offset_of!(AnPluginV1, plugin_context) + size_of::<*mut c_void>(),
  offset_of!(AnPluginV1, start) + size_of::<Option<AnPluginStartFn>>(),
  offset_of!(AnPluginV1, frame) + size_of::<Option<AnPluginFrameFn>>(),
  size_of::<AnPluginV1>()
];

#[cfg(test)]
mod tests {
  use super::*;
  use core::mem::align_of;
  use core::sync::atomic::{AtomicU32, Ordering};

  static CALLBACKS: AtomicU32 = AtomicU32::new(0);

  unsafe extern "C" fn start(_context: *mut c_void, _host: *const AnHostV1) -> AnStatus {
    CALLBACKS.fetch_add(1, Ordering::Relaxed);
    AN_OK
  }

  unsafe extern "C" fn frame(_context: *mut c_void, _frame: u64, _scope: u64) -> AnStatus {
    CALLBACKS.fetch_add(1, Ordering::Relaxed);
    AN_OK
  }

  unsafe extern "C" fn stop(_context: *mut c_void, _reason: u32) -> AnStatus {
    CALLBACKS.fetch_add(1, Ordering::Relaxed);
    AN_OK
  }

  #[test]
  fn layout_is_natural_x64_c_layout() {
    println!(
      "RUST_ABI_LAYOUT_BODY_DONE os={} arch={} AnUiV1.size={} input_text.offset={}",
      std::env::consts::OS,
      std::env::consts::ARCH,
      size_of::<AnUiV1>(),
      offset_of!(AnUiV1, input_text)
    );
    assert_eq!(size_of::<AnHeader>(), 12);
    assert_eq!(align_of::<AnHeader>(), 4);
    assert_eq!(size_of::<AnStr>(), 16);
    assert_eq!(size_of::<AnHostV1>(), 40);
    assert_eq!(offset_of!(AnHostV1, session_context), 16);
    assert_eq!(size_of::<AnPluginV1>(), 48);
    assert_eq!(offset_of!(AnPluginV1, plugin_context), 16);
    assert_eq!(size_of::<AnRuntimeV1>(), 64);
    assert_eq!(size_of::<AnUiV1>(), 72);
    assert_eq!(offset_of!(AnUiV1, input_text), 64);
    assert_eq!(size_of::<AnMemoryRegionV1>(), 48);
    assert_eq!(offset_of!(AnMemoryRegionV1, base), 16);
    assert_eq!(size_of::<AnModuleV1>(), 88);
    assert_eq!(offset_of!(AnModuleV1, sha256), 56);
    assert_eq!(size_of::<AnMemoryV1>(), 40);
    assert_eq!(offset_of!(AnMemoryV1, query), 16);
    assert_eq!(size_of::<AnScanV1>(), 40);
    assert_eq!(offset_of!(AnScanV1, scan), 32);
  }

  #[test]
  fn prefixes_require_complete_fields_and_capacity() {
    assert!(field_present(12, 0, 12));
    assert!(!field_present(11, 0, 12));
    assert_eq!(complete_prefix(12, &[12, 24, 40]), 12);
    assert_eq!(complete_prefix(39, &[12, 24, 32, 40]), 32);
    assert_eq!(complete_prefix(48, &AN_PLUGIN_V1_FIELD_ENDS), 48);
    assert!(field_present(
      56,
      offset_of!(AnUiV1, slider_f32),
      size_of::<Option<AnUiSliderF32Fn>>()
    ));
    assert!(!field_present(
      56,
      offset_of!(AnUiV1, panel_ex),
      size_of::<Option<AnUiPanelExFn>>()
    ));
    assert!(field_present(
      size_of::<AnUiV1>() as u32,
      offset_of!(AnUiV1, input_text),
      size_of::<Option<AnUiInputTextFn>>()
    ));
  }

  #[test]
  fn header_validation_checks_prefix_major_and_minor() {
    let header = AnHeader {
      struct_size: size_of::<AnHeader>() as u32,
      major: ABI_MAJOR,
      minor: ABI_MINOR
    };
    assert_eq!(unsafe { header_prefix_size(&header, 12) }, Some(12));
    assert!(unsafe { header_matches(&header, 12, ABI_MAJOR, ABI_MINOR) });
    assert!(!unsafe { header_matches(&header, 12, ABI_MAJOR + 1, 0) });
    assert!(!unsafe { header_matches(&header, 12, ABI_MAJOR, ABI_MINOR + 1) });
    assert_eq!(unsafe { header_prefix_size(&header, 11) }, None);
    let mut unaligned = [0u8; 13];
    unsafe {
      ptr::write_unaligned(unaligned.as_mut_ptr().add(1).cast::<AnHeader>(), header);
      assert!(header_matches(
        unaligned.as_ptr().add(1).cast(),
        12,
        ABI_MAJOR,
        ABI_MINOR
      ));
    }
  }

  #[test]
  fn negotiated_callbacks_have_positive_outcomes() {
    CALLBACKS.store(0, Ordering::Relaxed);
    let plugin = AnPluginV1 {
      header: AnHeader {
        struct_size: size_of::<AnPluginV1>() as u32,
        major: ABI_MAJOR,
        minor: ABI_MINOR
      },
      plugin_context: ptr::null_mut(),
      start: Some(start),
      frame: Some(frame),
      stop: Some(stop)
    };
    let host = AnHostV1 {
      header: AnHeader {
        struct_size: size_of::<AnHostV1>() as u32,
        major: ABI_MAJOR,
        minor: ABI_MINOR
      },
      ..AnHostV1::default()
    };
    assert!(unsafe { header_matches(&plugin.header, size_of::<AnPluginV1>() as u32, ABI_MAJOR, 0) });
    assert_eq!(
      unsafe { plugin.start.expect("start")(plugin.plugin_context, &host) },
      AN_OK
    );
    assert_eq!(
      unsafe { plugin.frame.expect("frame")(plugin.plugin_context, 7, 9) },
      AN_OK
    );
    assert_eq!(unsafe { plugin.stop.expect("stop")(plugin.plugin_context, 0) }, AN_OK);
    assert_eq!(CALLBACKS.load(Ordering::Relaxed), 3);
  }
}
