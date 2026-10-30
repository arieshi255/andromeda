//! Optional selected-engine, synchronous, filtered native object lifecycle.
use crate::{AnHeader, AnStatus, lifecycle::AnSubscriptionStateV1};
use core::ffi::c_void;

pub const OBJECT_LIFECYCLE_NAMESPACE: &str = "game.object_lifecycle";
pub const OBJECT_LIFECYCLE_TAG: u64 = 0x414e_4f42_4a4c_4331;
pub const PRE: u32 = 1;
pub const POST: u32 = 2;
pub const RECEIVER_PRE: u32 = 1;
pub const RECEIVER_POST: u32 = 2;
/// Operation ends native lifetime; POST registration/delivery is unsupported.
pub const PRE_ONLY: u32 = 4;
pub const RECEIVER_VALID: u32 = 1;
pub const ORIGINAL_RETURNED: u32 = 2;
pub const FILTER_ALL: u32 = 0;
pub const FILTER_ID: u32 = 1;
pub const FILTER_NAME: u32 = 2;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnObjectLifecycleSubscription {
  pub interface_tag: u64,
  pub owner_generation: u64,
  pub session_generation: u64,
  pub slot: u32,
  pub generation: u32
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnObjectLifecycleOperationV1 {
  pub header: AnHeader,
  pub capabilities: u32,
  pub operation: u64,
  pub payload_size: u32,
  pub reserved: u32
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AnObjectLifecycleFilterV1 {
  pub header: AnHeader,
  pub kind: u32,
  pub object_id: u64,
  pub name: *const u8,
  pub name_len: u32,
  pub reserved: u32
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AnObjectLifecycleEventV1 {
  pub header: AnHeader,
  pub phase: u32,
  pub operation: u64,
  pub invocation: u64,
  pub receiver: *mut c_void,
  pub object_id: u64,
  pub name: *const u8,
  pub name_len: u32,
  pub payload_size: u32,
  pub payload: *const c_void,
  pub flags: u32,
  pub reserved: u32
}
pub type AnObjectLifecycleCallback = unsafe extern "C" fn(*mut c_void, *const AnObjectLifecycleEventV1) -> AnStatus;
pub type AnObjectLifecycleDescribeFn =
  unsafe extern "C" fn(*mut c_void, u64, *mut AnObjectLifecycleOperationV1, u32) -> AnStatus;
pub type AnObjectLifecycleSubscribeFn = unsafe extern "C" fn(
  *mut c_void,
  u64,
  u32,
  *const AnObjectLifecycleFilterV1,
  Option<AnObjectLifecycleCallback>,
  *mut c_void,
  *mut AnObjectLifecycleSubscription,
  u32
) -> AnStatus;
pub type AnObjectLifecycleCleanupFn =
  unsafe extern "C" fn(*mut c_void, AnObjectLifecycleSubscription, *mut AnSubscriptionStateV1, u32) -> AnStatus;
pub type AnObjectLifecycleReleaseFn = unsafe extern "C" fn(*mut c_void, AnObjectLifecycleSubscription) -> AnStatus;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnObjectLifecycleV1 {
  pub header: AnHeader,
  pub describe: Option<AnObjectLifecycleDescribeFn>,
  pub subscribe: Option<AnObjectLifecycleSubscribeFn>,
  pub unsubscribe: Option<AnObjectLifecycleCleanupFn>,
  pub quiescence: Option<AnObjectLifecycleCleanupFn>,
  pub release: Option<AnObjectLifecycleReleaseFn>
}
#[cfg(test)]
mod tests {
  use super::*;
  use core::mem::{align_of, offset_of, size_of};
  #[test]
  fn windows_x64_object_lifecycle_layout() {
    assert_eq!(size_of::<AnObjectLifecycleSubscription>(), 32);
    assert_eq!(size_of::<AnObjectLifecycleOperationV1>(), 32);
    assert_eq!(size_of::<AnObjectLifecycleFilterV1>(), 40);
    assert_eq!(
      (
        size_of::<AnObjectLifecycleEventV1>(),
        align_of::<AnObjectLifecycleEventV1>()
      ),
      (80, 8)
    );
    assert_eq!(size_of::<AnObjectLifecycleV1>(), 56);
    assert_eq!(offset_of!(AnObjectLifecycleEventV1, receiver), 32);
    assert_eq!(offset_of!(AnObjectLifecycleEventV1, payload), 64);
    assert_eq!(offset_of!(AnObjectLifecycleV1, release), 48);
    println!("OBJECT_LIFECYCLE_ABI_BODY_DONE handle=32 operation=32 filter=40 event=80 table=56");
  }
}
