//! Optional game-neutral synchronous interception; operation schemas are adapter-owned.
use crate::{AnHeader, AnStatus, lifecycle::AnSubscriptionStateV1};
use core::ffi::c_void;

pub const INTERCEPTION_NAMESPACE: &str = "game.interception";
pub const INTERCEPTION_TAG: u64 = 0x414e_494e_5443_5031;
pub const PRE: u32 = 1;
pub const POST: u32 = 2;
pub const MUTATE_PRE: u32 = 1;
pub const MUTATE_POST: u32 = 2;
pub const CAN_SUPPRESS: u32 = 4;
pub const SUPPRESSED: u32 = 1;
pub const ORIGINAL_CALLED: u32 = 2;
pub const PAYLOAD_MUTABLE: u32 = 4;
pub const CONTINUE: u32 = 0;
pub const SUPPRESS: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnInterceptionSubscription {
  pub interface_tag: u64,
  pub owner_generation: u64,
  pub session_generation: u64,
  pub slot: u32,
  pub generation: u32
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnInterceptionOperationV1 {
  pub header: AnHeader,
  pub capabilities: u32,
  pub operation: u64,
  pub payload_size: u32,
  pub reserved: u32
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AnInterceptionEventV1 {
  pub header: AnHeader,
  pub phase: u32,
  pub operation: u64,
  pub invocation: u64,
  pub payload: *mut c_void,
  pub payload_size: u32,
  pub flags: u32
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnInterceptionDecisionV1 {
  pub header: AnHeader,
  pub action: u32,
  pub reserved: u64
}
pub type AnInterceptionCallback =
  unsafe extern "C" fn(*mut c_void, *const AnInterceptionEventV1, *mut AnInterceptionDecisionV1) -> AnStatus;
pub type AnInterceptionDescribeFn =
  unsafe extern "C" fn(*mut c_void, u64, *mut AnInterceptionOperationV1, u32) -> AnStatus;
pub type AnInterceptionSubscribeFn = unsafe extern "C" fn(
  *mut c_void,
  u64,
  u32,
  Option<AnInterceptionCallback>,
  *mut c_void,
  *mut AnInterceptionSubscription,
  u32
) -> AnStatus;
pub type AnInterceptionCleanupFn =
  unsafe extern "C" fn(*mut c_void, AnInterceptionSubscription, *mut AnSubscriptionStateV1, u32) -> AnStatus;
pub type AnInterceptionReleaseFn = unsafe extern "C" fn(*mut c_void, AnInterceptionSubscription) -> AnStatus;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnInterceptionV1 {
  pub header: AnHeader,
  pub describe: Option<AnInterceptionDescribeFn>,
  pub subscribe: Option<AnInterceptionSubscribeFn>,
  pub unsubscribe: Option<AnInterceptionCleanupFn>,
  pub quiescence: Option<AnInterceptionCleanupFn>,
  pub release: Option<AnInterceptionReleaseFn>
}
#[cfg(test)]
mod tests {
  use super::*;
  use core::mem::{align_of, offset_of, size_of};
  #[test]
  fn windows_x64_interception_layout() {
    assert_eq!(
      (
        size_of::<AnInterceptionSubscription>(),
        align_of::<AnInterceptionSubscription>()
      ),
      (32, 8)
    );
    assert_eq!(size_of::<AnInterceptionOperationV1>(), 32);
    assert_eq!(
      (size_of::<AnInterceptionEventV1>(), align_of::<AnInterceptionEventV1>()),
      (48, 8)
    );
    assert_eq!(size_of::<AnInterceptionDecisionV1>(), 24);
    assert_eq!(size_of::<AnInterceptionV1>(), 56);
    assert_eq!(offset_of!(AnInterceptionEventV1, payload), 32);
    assert_eq!(offset_of!(AnInterceptionDecisionV1, action), 12);
    assert_eq!(offset_of!(AnInterceptionV1, release), 48);
    println!("INTERCEPTION_ABI_BODY_DONE handle=32 operation=32 event=48 decision=24 table=56");
  }
}
