//! Optional selected-game update-loop callbacks, independent of any game API.
use crate::{AnHeader, AnStatus, lifecycle::AnSubscriptionStateV1};
use core::ffi::c_void;

pub const FRAMEWORK_NAMESPACE: &str = "game.framework";
pub const FRAMEWORK_TAG: u64 = 0x414e_4652_414d_4531;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFrameworkSubscription {
  pub interface_tag: u64,
  pub owner_generation: u64,
  pub session_generation: u64,
  pub slot: u32,
  pub generation: u32
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFrameworkTickV1 {
  pub header: AnHeader,
  pub reserved: u32,
  pub tick: u64,
  pub delta_ns: u64,
  pub elapsed_ns: u64
}

pub type AnFrameworkCallback = unsafe extern "C" fn(*mut c_void, *const AnFrameworkTickV1) -> AnStatus;
pub type AnFrameworkSubscribeFn = unsafe extern "C" fn(
  *mut c_void,
  Option<AnFrameworkCallback>,
  *mut c_void,
  *mut AnFrameworkSubscription,
  u32
) -> AnStatus;
pub type AnFrameworkCleanupFn =
  unsafe extern "C" fn(*mut c_void, AnFrameworkSubscription, *mut AnSubscriptionStateV1, u32) -> AnStatus;
pub type AnFrameworkReleaseFn = unsafe extern "C" fn(*mut c_void, AnFrameworkSubscription) -> AnStatus;
pub type AnFrameworkThreadFn = unsafe extern "C" fn(*mut c_void, *mut u32, u32) -> AnStatus;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFrameworkV1 {
  pub header: AnHeader,
  pub subscribe_update: Option<AnFrameworkSubscribeFn>,
  pub run_on_next_tick: Option<AnFrameworkSubscribeFn>,
  pub unsubscribe: Option<AnFrameworkCleanupFn>,
  pub quiescence: Option<AnFrameworkCleanupFn>,
  pub release: Option<AnFrameworkReleaseFn>,
  pub is_framework_thread: Option<AnFrameworkThreadFn>
}

#[cfg(test)]
mod tests {
  use super::*;
  use core::mem::{align_of, offset_of, size_of};
  #[test]
  fn windows_x64_framework_layout() {
    assert_eq!(
      (
        size_of::<AnFrameworkSubscription>(),
        align_of::<AnFrameworkSubscription>()
      ),
      (32, 8)
    );
    assert_eq!(
      (size_of::<AnFrameworkTickV1>(), align_of::<AnFrameworkTickV1>()),
      (40, 8)
    );
    assert_eq!((size_of::<AnFrameworkV1>(), align_of::<AnFrameworkV1>()), (64, 8));
    assert_eq!(offset_of!(AnFrameworkTickV1, tick), 16);
    assert_eq!(offset_of!(AnFrameworkTickV1, elapsed_ns), 32);
    assert_eq!(offset_of!(AnFrameworkV1, subscribe_update), 16);
    assert_eq!(offset_of!(AnFrameworkV1, is_framework_thread), 56);
    println!("FRAMEWORK_ABI_BODY_DONE handle=32 tick=40 table=64");
  }
}
