use core::ffi::c_void;

use crate::{AnHeader, AnStatus};

pub const LIFECYCLE_ABI_MAJOR: u32 = 1;
pub const LIFECYCLE_ABI_MINOR: u32 = 0;

pub const AN_LIFECYCLE_HOST_INIT_COMPLETE: u64 = 1;
pub const AN_LIFECYCLE_RENDER_AVAILABLE: u64 = 2;

pub const AN_SUBSCRIPTION_CLOSED: u32 = 1;
pub const AN_SUBSCRIPTION_QUIESCENT: u32 = 2;

pub type AnLifecycleCallbackFn =
  unsafe extern "C" fn(userdata: *mut c_void, state: *const AnLifecycleStateV1) -> AnStatus;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnSubscription {
  pub session_generation: u64,
  pub slot: u32,
  pub generation: u32
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnLifecycleStateV1 {
  pub header: AnHeader,
  pub reserved: u32,
  pub runtime_generation: u64,
  pub session_generation: u64,
  pub sequence: u64,
  pub readiness_bits: u64,
  pub capability_revision: u64
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnSubscriptionStateV1 {
  pub header: AnHeader,
  pub flags: u32
}

pub type AnLifecycleSnapshotFn =
  unsafe extern "C" fn(session: *mut c_void, out_state: *mut AnLifecycleStateV1, capacity: u32) -> AnStatus;
pub type AnLifecycleSubscribeFn = unsafe extern "C" fn(
  session: *mut c_void,
  callback: Option<AnLifecycleCallbackFn>,
  userdata: *mut c_void,
  out_subscription: *mut AnSubscription,
  capacity: u32
) -> AnStatus;
pub type AnLifecycleUnsubscribeFn = unsafe extern "C" fn(
  session: *mut c_void,
  subscription: AnSubscription,
  out_state: *mut AnSubscriptionStateV1,
  capacity: u32
) -> AnStatus;
pub type AnLifecycleQuiescenceFn = unsafe extern "C" fn(
  session: *mut c_void,
  subscription: AnSubscription,
  out_state: *mut AnSubscriptionStateV1,
  capacity: u32
) -> AnStatus;
pub type AnLifecycleReleaseFn = unsafe extern "C" fn(session: *mut c_void, subscription: AnSubscription) -> AnStatus;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnLifecycleV1 {
  pub header: AnHeader,
  pub snapshot: Option<AnLifecycleSnapshotFn>,
  pub subscribe: Option<AnLifecycleSubscribeFn>,
  pub unsubscribe: Option<AnLifecycleUnsubscribeFn>,
  pub quiescence: Option<AnLifecycleQuiescenceFn>,
  pub release: Option<AnLifecycleReleaseFn>
}

#[cfg(test)]
mod tests {
  use super::*;
  use core::mem::{align_of, offset_of, size_of};

  #[test]
  fn lifecycle_layout_is_windows_x64_c_layout() {
    assert_eq!(size_of::<AnSubscription>(), 16);
    assert_eq!(align_of::<AnSubscription>(), 8);
    assert_eq!(offset_of!(AnSubscription, session_generation), 0);
    assert_eq!(offset_of!(AnSubscription, slot), 8);
    assert_eq!(offset_of!(AnSubscription, generation), 12);

    assert_eq!(size_of::<AnLifecycleStateV1>(), 56);
    assert_eq!(align_of::<AnLifecycleStateV1>(), 8);
    assert_eq!(offset_of!(AnLifecycleStateV1, header), 0);
    assert_eq!(offset_of!(AnLifecycleStateV1, reserved), 12);
    assert_eq!(offset_of!(AnLifecycleStateV1, runtime_generation), 16);
    assert_eq!(offset_of!(AnLifecycleStateV1, session_generation), 24);
    assert_eq!(offset_of!(AnLifecycleStateV1, sequence), 32);
    assert_eq!(offset_of!(AnLifecycleStateV1, readiness_bits), 40);
    assert_eq!(offset_of!(AnLifecycleStateV1, capability_revision), 48);

    assert_eq!(size_of::<AnSubscriptionStateV1>(), 16);
    assert_eq!(align_of::<AnSubscriptionStateV1>(), 4);
    assert_eq!(offset_of!(AnSubscriptionStateV1, header), 0);
    assert_eq!(offset_of!(AnSubscriptionStateV1, flags), 12);

    assert_eq!(size_of::<AnLifecycleV1>(), 56);
    assert_eq!(align_of::<AnLifecycleV1>(), 8);
    assert_eq!(offset_of!(AnLifecycleV1, header), 0);
    assert_eq!(offset_of!(AnLifecycleV1, snapshot), 16);
    assert_eq!(offset_of!(AnLifecycleV1, subscribe), 24);
    assert_eq!(offset_of!(AnLifecycleV1, unsubscribe), 32);
    assert_eq!(offset_of!(AnLifecycleV1, quiescence), 40);
    assert_eq!(offset_of!(AnLifecycleV1, release), 48);
  }

  #[test]
  fn lifecycle_defaults_are_zero_and_callbacks_nullable() {
    assert_eq!(LIFECYCLE_ABI_MAJOR, 1);
    assert_eq!(LIFECYCLE_ABI_MINOR, 0);
    assert_eq!(AN_LIFECYCLE_HOST_INIT_COMPLETE, 1);
    assert_eq!(AN_LIFECYCLE_RENDER_AVAILABLE, 2);
    assert_eq!(AN_SUBSCRIPTION_CLOSED, 1);
    assert_eq!(AN_SUBSCRIPTION_QUIESCENT, 2);
    let subscription = AnSubscription::default();
    assert_eq!(subscription.session_generation, 0);
    assert_eq!(subscription.slot, 0);
    assert_eq!(subscription.generation, 0);
    let state = AnLifecycleStateV1::default();
    assert_eq!(state.header.struct_size, 0);
    assert_eq!(state.header.major, 0);
    assert_eq!(state.header.minor, 0);
    assert_eq!(state.reserved, 0);
    assert_eq!(state.runtime_generation, 0);
    assert_eq!(state.session_generation, 0);
    assert_eq!(state.sequence, 0);
    assert_eq!(state.readiness_bits, 0);
    assert_eq!(state.capability_revision, 0);
    assert!(AnLifecycleV1::default().snapshot.is_none());
    assert!(AnLifecycleV1::default().subscribe.is_none());
    assert!(AnLifecycleV1::default().unsubscribe.is_none());
    assert!(AnLifecycleV1::default().quiescence.is_none());
    assert!(AnLifecycleV1::default().release.is_none());
  }
}
