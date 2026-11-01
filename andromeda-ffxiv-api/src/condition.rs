//! Copied FFXIV condition observations delivered on the host render owner.
//!
//! This is a public wire contract only. It does not expose a native receiver,
//! perform a synchronous hook callback, or assert that the render owner is the
//! Dalamud/framework thread.
use andromeda_abi::{AnHeader, AnStatus, lifecycle::AnSubscriptionStateV1};
use core::ffi::c_void;

pub const CONDITION_ABI_MAJOR: u32 = 1;
pub const CONDITION_ABI_MINOR: u32 = 0;
pub const CONDITION_NAMESPACE: &str = "ffxiv.condition";
pub const CONDITION_TAG: u64 = 0x4646_5849_5643_4E31;
pub const CONDITION_FLAG_COUNT: usize = 112;

pub const KIND_RESYNC: u32 = 0;
pub const KIND_CHANGED: u32 = 1;

pub const SNAPSHOT_PRODUCER_READY: u32 = 1;
pub const SNAPSHOT_STATE_KNOWN: u32 = 2;

pub const EVENT_PRODUCER_READY: u32 = 1;
pub const EVENT_STATE_KNOWN: u32 = 2;
pub const EVENT_RESYNC_REPLACEMENT: u32 = 4;

pub const RESYNC_REASON_NONE: u32 = 0;
pub const RESYNC_REASON_OVERRUN: u32 = 1;
pub const RESYNC_REASON_MISSING_SAMPLE: u32 = 2;
pub const RESYNC_REASON_CONTINUITY: u32 = 3;
pub const RESYNC_REASON_RETIREMENT: u32 = 4;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivConditionSubscription {
  pub interface_tag: u64,
  pub owner_generation: u64,
  pub session_generation: u64,
  pub slot: u32,
  pub generation: u32
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AnFfxivConditionSnapshotV1 {
  pub header: AnHeader,
  pub flags: u32,
  pub reserved: u32,
  pub owner_generation: u64,
  pub sequence: u64,
  pub continuity_epoch: u64,
  pub retention_overwrites: u64,
  pub condition_flags: [u8; CONDITION_FLAG_COUNT]
}

impl Default for AnFfxivConditionSnapshotV1 {
  fn default() -> Self {
    Self {
      header: AnHeader::default(),
      flags: 0,
      reserved: 0,
      owner_generation: 0,
      sequence: 0,
      continuity_epoch: 0,
      retention_overwrites: 0,
      condition_flags: [0; CONDITION_FLAG_COUNT]
    }
  }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AnFfxivConditionEventV1 {
  pub header: AnHeader,
  pub kind: u32,
  pub owner_generation: u64,
  pub sequence: u64,
  pub continuity_epoch: u64,
  pub lost_count: u64,
  pub lost_total: u64,
  pub flags: u32,
  pub reason: u32,
  pub changed_index: u32,
  pub changed_value: u8,
  pub reserved: [u8; 3],
  pub condition_flags: [u8; CONDITION_FLAG_COUNT]
}

impl Default for AnFfxivConditionEventV1 {
  fn default() -> Self {
    Self {
      header: AnHeader::default(),
      kind: 0,
      owner_generation: 0,
      sequence: 0,
      continuity_epoch: 0,
      lost_count: 0,
      lost_total: 0,
      flags: 0,
      reason: 0,
      changed_index: 0,
      changed_value: 0,
      reserved: [0; 3],
      condition_flags: [0; CONDITION_FLAG_COUNT]
    }
  }
}

pub type AnFfxivConditionCallback = unsafe extern "C" fn(*mut c_void, *const AnFfxivConditionEventV1) -> AnStatus;
pub type AnFfxivConditionSnapshotFn =
  unsafe extern "C" fn(*mut c_void, *mut AnFfxivConditionSnapshotV1, u32) -> AnStatus;
pub type AnFfxivConditionSubscribeFn = unsafe extern "C" fn(
  *mut c_void,
  Option<AnFfxivConditionCallback>,
  *mut c_void,
  *mut AnFfxivConditionSubscription,
  u32,
  *mut AnFfxivConditionSnapshotV1,
  u32
) -> AnStatus;
pub type AnFfxivConditionCleanupFn =
  unsafe extern "C" fn(*mut c_void, AnFfxivConditionSubscription, *mut AnSubscriptionStateV1, u32) -> AnStatus;
pub type AnFfxivConditionReleaseFn = unsafe extern "C" fn(*mut c_void, AnFfxivConditionSubscription) -> AnStatus;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivConditionV1 {
  pub header: AnHeader,
  pub snapshot: Option<AnFfxivConditionSnapshotFn>,
  pub subscribe: Option<AnFfxivConditionSubscribeFn>,
  pub unsubscribe: Option<AnFfxivConditionCleanupFn>,
  pub quiescence: Option<AnFfxivConditionCleanupFn>,
  pub release: Option<AnFfxivConditionReleaseFn>
}

#[cfg(test)]
mod tests {
  use super::*;
  use core::mem::{align_of, offset_of, size_of};

  #[test]
  fn windows_x64_condition_layout() {
    assert_eq!(CONDITION_NAMESPACE, "ffxiv.condition");
    assert_eq!(CONDITION_FLAG_COUNT, 112);
    assert_eq!(size_of::<AnFfxivConditionSubscription>(), 32);
    assert_eq!(align_of::<AnFfxivConditionSubscription>(), 8);
    assert_eq!(size_of::<AnFfxivConditionSnapshotV1>(), 168);
    assert_eq!(align_of::<AnFfxivConditionSnapshotV1>(), 8);
    assert_eq!(offset_of!(AnFfxivConditionSnapshotV1, owner_generation), 24);
    assert_eq!(offset_of!(AnFfxivConditionSnapshotV1, condition_flags), 56);
    assert_eq!(size_of::<AnFfxivConditionEventV1>(), 184);
    assert_eq!(align_of::<AnFfxivConditionEventV1>(), 8);
    assert_eq!(offset_of!(AnFfxivConditionEventV1, sequence), 24);
    assert_eq!(offset_of!(AnFfxivConditionEventV1, reason), 60);
    assert_eq!(offset_of!(AnFfxivConditionEventV1, condition_flags), 72);
    assert_eq!(size_of::<AnFfxivConditionV1>(), 56);
    assert_eq!(align_of::<AnFfxivConditionV1>(), 8);
    assert_eq!(offset_of!(AnFfxivConditionV1, snapshot), 16);
    assert_eq!(offset_of!(AnFfxivConditionV1, release), 48);
    println!("FFXIV_CONDITION_ABI_BODY_DONE handle=32 snapshot=168 event=184 table=56 flags=112");
  }

  #[test]
  fn defaults_are_zero_and_callbacks_nullable() {
    assert_eq!(CONDITION_ABI_MAJOR, 1);
    assert_eq!(CONDITION_ABI_MINOR, 0);
    assert_eq!(CONDITION_TAG, 0x4646_5849_5643_4E31);
    assert_eq!(AnFfxivConditionSnapshotV1::default().condition_flags, [0; 112]);
    assert_eq!(AnFfxivConditionEventV1::default().condition_flags, [0; 112]);
    let table = AnFfxivConditionV1::default();
    assert!(table.snapshot.is_none());
    assert!(table.subscribe.is_none());
    assert!(table.unsubscribe.is_none());
    assert!(table.quiescence.is_none());
    assert!(table.release.is_none());
  }
}
