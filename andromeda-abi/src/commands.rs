//! Generic, game-neutral synchronous command dispatch.
//!
//! The token namespace is intentionally small and canonical.  An adapter may
//! parse a game-specific command line before calling the Rust dispatch path;
//! this ABI carries only the normalized token and its borrowed arguments.
use crate::{AnHeader, AnStatus, lifecycle::AnSubscriptionStateV1};
use core::ffi::c_void;

pub const COMMANDS_NAMESPACE: &str = "game.commands";
pub const COMMANDS_ABI_MAJOR: u32 = 1;
pub const COMMANDS_ABI_MINOR: u32 = 0;
pub const COMMANDS_TAG: u64 = 0x414e_434f_4d_4d_4431;
pub const COMMANDS_MAX_TOKEN_LEN: usize = 64;
pub const COMMANDS_RESERVED_TOKEN: &str = "andromeda";

/// A command registration handle.  Its size and field order are part of the
/// v1 ABI and deliberately match the other session-owned callback services.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AnCommandSubscription {
  pub interface_tag: u64,
  pub owner_generation: u64,
  pub session_generation: u64,
  pub slot: u32,
  pub generation: u32
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnCommandInvocationV1 {
  pub header: AnHeader,
  pub reserved: u32,
  pub token: crate::AnStr,
  pub arguments: crate::AnStr
}

pub type AnCommandCallback = unsafe extern "C" fn(*mut c_void, *const AnCommandInvocationV1) -> AnStatus;
pub type AnCommandRegisterFn = unsafe extern "C" fn(
  *mut c_void,
  crate::AnStr,
  Option<AnCommandCallback>,
  *mut c_void,
  *mut AnCommandSubscription,
  u32
) -> AnStatus;
pub type AnCommandCleanupFn =
  unsafe extern "C" fn(*mut c_void, AnCommandSubscription, *mut AnSubscriptionStateV1, u32) -> AnStatus;
pub type AnCommandReleaseFn = unsafe extern "C" fn(*mut c_void, AnCommandSubscription) -> AnStatus;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnCommandsV1 {
  pub header: AnHeader,
  pub register_command: Option<AnCommandRegisterFn>,
  pub unregister: Option<AnCommandCleanupFn>,
  pub quiescence: Option<AnCommandCleanupFn>,
  pub release: Option<AnCommandReleaseFn>
}

#[cfg(test)]
mod tests {
  use super::*;
  use core::mem::{align_of, offset_of, size_of};

  #[test]
  fn windows_x64_commands_layout() {
    assert_eq!(
      (size_of::<AnCommandSubscription>(), align_of::<AnCommandSubscription>()),
      (32, 8)
    );
    assert_eq!(size_of::<AnCommandInvocationV1>(), 48);
    assert_eq!(size_of::<AnCommandsV1>(), 48);
    assert_eq!(offset_of!(AnCommandInvocationV1, token), 16);
    assert_eq!(offset_of!(AnCommandInvocationV1, arguments), 32);
    assert_eq!(offset_of!(AnCommandsV1, release), 40);
    println!("COMMANDS_ABI_BODY_DONE handle=32 invocation=48 table=48");
  }
}
