//! Generic native endpoint transport declarations.
//!
//! This module is deliberately only the wire contract.  It contains no
//! resolver, pointer dereference, or game-specific declaration.

use core::ffi::c_void;

use crate::{AnHeader, AnStatus};

pub type AnNativeContext = u64;
pub type AnNativeAddress = u64;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub struct AnNativeBindingId {
  pub bytes: [u8; 16]
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub struct AnNativeHash {
  pub bytes: [u8; 32]
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AnNativeValueV1 {
  pub kind: u32,
  pub reserved: u32,
  pub bits: u64
}

pub const AN_NATIVE_KIND_VOID: u32 = 0;
pub const AN_NATIVE_KIND_U8: u32 = 1;
pub const AN_NATIVE_KIND_I8: u32 = 2;
pub const AN_NATIVE_KIND_U16: u32 = 3;
pub const AN_NATIVE_KIND_I16: u32 = 4;
pub const AN_NATIVE_KIND_U32: u32 = 5;
pub const AN_NATIVE_KIND_I32: u32 = 6;
pub const AN_NATIVE_KIND_U64: u32 = 7;
pub const AN_NATIVE_KIND_I64: u32 = 8;
pub const AN_NATIVE_KIND_F32: u32 = 9;
pub const AN_NATIVE_KIND_F64: u32 = 10;
pub const AN_NATIVE_KIND_ADDRESS: u32 = 11;
pub const AN_NATIVE_MAX_ARGUMENTS: u32 = 32;
pub const AN_NATIVE_MAX_COPY: u64 = 16 * 1024 * 1024;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnNativeBindingInfoV1 {
  pub header: AnHeader,
  pub binding: AnNativeBindingId,
  pub wire_contract: AnNativeHash,
  pub argument_count: u32,
  pub result_kind: u32,
  pub flags: u32,
  pub reason: u32,
  pub marshal_status: AnStatus,
  pub reserved: u32
}

pub type AnNativeOpenFn = unsafe extern "C" fn(
  session: *mut c_void,
  interface_token: u64,
  expected_schema: *const AnNativeHash,
  out_context: *mut AnNativeContext
) -> AnStatus;
pub type AnNativeCloseFn =
  unsafe extern "C" fn(session: *mut c_void, interface_token: u64, context: AnNativeContext) -> AnStatus;
pub type AnNativeDescribeFn = unsafe extern "C" fn(
  session: *mut c_void,
  interface_token: u64,
  context: AnNativeContext,
  binding: *const AnNativeBindingId,
  out_info: *mut AnNativeBindingInfoV1,
  capacity: u32
) -> AnStatus;
pub type AnNativeInvokeFn = unsafe extern "C" fn(
  session: *mut c_void,
  interface_token: u64,
  context: AnNativeContext,
  binding: *const AnNativeBindingId,
  expected_contract: *const AnNativeHash,
  receiver: AnNativeAddress,
  arguments: *const AnNativeValueV1,
  argument_count: u32,
  out_result: *mut AnNativeValueV1
) -> AnStatus;
pub type AnNativeCopyFromNativeFn = unsafe extern "C" fn(
  session: *mut c_void,
  interface_token: u64,
  context: AnNativeContext,
  address: AnNativeAddress,
  output: *mut c_void,
  length: u64,
  out_copied: *mut u64
) -> AnStatus;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnNativeApiV1 {
  pub header: AnHeader,
  pub binding_count: u32,
  pub flags: u32,
  pub reserved: u32,
  pub interface_token: u64,
  pub schema: AnNativeHash,
  pub build_digest: AnNativeHash,
  pub open: Option<AnNativeOpenFn>,
  pub close: Option<AnNativeCloseFn>,
  pub describe: Option<AnNativeDescribeFn>,
  pub invoke: Option<AnNativeInvokeFn>,
  pub copy_from_native: Option<AnNativeCopyFromNativeFn>
}

impl Default for AnNativeApiV1 {
  fn default() -> Self {
    Self {
      header: AnHeader::default(),
      binding_count: 0,
      flags: 0,
      reserved: 0,
      interface_token: 0,
      schema: AnNativeHash::default(),
      build_digest: AnNativeHash::default(),
      open: None,
      close: None,
      describe: None,
      invoke: None,
      copy_from_native: None
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use core::mem::{align_of, offset_of, size_of};

  #[test]
  fn native_wire_layout_is_natural_x64_c_layout() {
    assert_eq!(size_of::<AnNativeBindingId>(), 16);
    assert_eq!(size_of::<AnNativeHash>(), 32);
    assert_eq!(size_of::<AnNativeValueV1>(), 16);
    assert_eq!(align_of::<AnNativeValueV1>(), 8);
    assert_eq!(size_of::<AnNativeBindingInfoV1>(), 84);
    assert_eq!(offset_of!(AnNativeBindingInfoV1, binding), 12);
    assert_eq!(offset_of!(AnNativeBindingInfoV1, wire_contract), 28);
    assert_eq!(offset_of!(AnNativeBindingInfoV1, marshal_status), 76);
    assert_eq!(size_of::<AnNativeApiV1>(), 136);
    assert_eq!(offset_of!(AnNativeApiV1, interface_token), 24);
    assert_eq!(offset_of!(AnNativeApiV1, open), 96);
    assert_eq!(offset_of!(AnNativeApiV1, copy_from_native), 128);
    println!(
      "RUST_NATIVE_ABI_LAYOUT_BODY_DONE value={} descriptor={} table={} open={} copy={}",
      size_of::<AnNativeValueV1>(),
      size_of::<AnNativeBindingInfoV1>(),
      size_of::<AnNativeApiV1>(),
      offset_of!(AnNativeApiV1, open),
      offset_of!(AnNativeApiV1, copy_from_native)
    );
  }
}
