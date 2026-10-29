//! Copied FFXIV observations delivered on the host's render owner, never native hooks.
use andromeda_abi::{AnHeader, AnStatus, lifecycle::AnSubscriptionStateV1};
use core::ffi::c_void;

pub const CLIENT_STATE_ABI_MAJOR: u32 = 1;
pub const CLIENT_STATE_ABI_MINOR: u32 = 0;
pub const CLIENT_STATE_NAMESPACE: &str = "ffxiv.client_state";
pub const CLIENT_STATE_TAG: u64 = 0x4646_5849_5643_5331;
pub const UNKNOWN: u32 = 0;
pub const LOGGED_OUT: u32 = 1;
pub const LOGGED_IN: u32 = 2;
pub const RESYNC: u32 = 0;
pub const LOGIN: u32 = 1;
pub const LOGOUT: u32 = 2;
pub const SNAPSHOT_PRODUCER_READY: u32 = 1;
pub const SNAPSHOT_STATE_KNOWN: u32 = 2;
pub const TYPE_CODE_VALID: u32 = 1;
pub const RESYNC_REQUIRED: u32 = 2;
pub const STATE_KNOWN: u32 = 4;
pub const PRODUCER_READY: u32 = 8;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivClientStateSubscription {
  pub interface_tag: u64,
  pub owner_generation: u64,
  pub session_generation: u64,
  pub slot: u32,
  pub generation: u32
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivClientStateSnapshotV1 {
  pub header: AnHeader,
  pub flags: u32,
  pub owner_generation: u64,
  pub sequence: u64,
  pub retention_overwrites: u64,
  pub state: u32,
  pub reserved: u32
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivClientStateEventV1 {
  pub header: AnHeader,
  pub kind: u32,
  pub owner_generation: u64,
  pub sequence: u64,
  pub lost_count: u64,
  pub lost_total: u64,
  pub state: u32,
  pub flags: u32,
  pub logout_type: i32,
  pub logout_code: i32
}
pub type AnFfxivClientStateCallback = unsafe extern "C" fn(*mut c_void, *const AnFfxivClientStateEventV1) -> AnStatus;
pub type AnFfxivClientStateSnapshotFn =
  unsafe extern "C" fn(*mut c_void, *mut AnFfxivClientStateSnapshotV1, u32) -> AnStatus;
pub type AnFfxivClientStateSubscribeFn = unsafe extern "C" fn(
  *mut c_void,
  Option<AnFfxivClientStateCallback>,
  *mut c_void,
  *mut AnFfxivClientStateSubscription,
  u32,
  *mut AnFfxivClientStateSnapshotV1,
  u32
) -> AnStatus;
pub type AnFfxivClientStateCleanupFn =
  unsafe extern "C" fn(*mut c_void, AnFfxivClientStateSubscription, *mut AnSubscriptionStateV1, u32) -> AnStatus;
pub type AnFfxivClientStateReleaseFn = unsafe extern "C" fn(*mut c_void, AnFfxivClientStateSubscription) -> AnStatus;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivClientStateV1 {
  pub header: AnHeader,
  pub snapshot: Option<AnFfxivClientStateSnapshotFn>,
  pub subscribe: Option<AnFfxivClientStateSubscribeFn>,
  pub unsubscribe: Option<AnFfxivClientStateCleanupFn>,
  pub quiescence: Option<AnFfxivClientStateCleanupFn>,
  pub release: Option<AnFfxivClientStateReleaseFn>
}

#[cfg(test)]
mod tests {
  use super::*;
  use core::mem::{align_of, offset_of, size_of};
  #[test]
  fn windows_x64_client_state_layout() {
    assert_eq!(
      (
        size_of::<AnFfxivClientStateSubscription>(),
        align_of::<AnFfxivClientStateSubscription>()
      ),
      (32, 8)
    );
    assert_eq!(
      (
        size_of::<AnFfxivClientStateSnapshotV1>(),
        align_of::<AnFfxivClientStateSnapshotV1>()
      ),
      (48, 8)
    );
    assert_eq!(
      (
        size_of::<AnFfxivClientStateEventV1>(),
        align_of::<AnFfxivClientStateEventV1>()
      ),
      (64, 8)
    );
    assert_eq!(
      (size_of::<AnFfxivClientStateV1>(), align_of::<AnFfxivClientStateV1>()),
      (56, 8)
    );
    assert_eq!(offset_of!(AnFfxivClientStateEventV1, sequence), 24);
    assert_eq!(offset_of!(AnFfxivClientStateEventV1, lost_total), 40);
    assert_eq!(offset_of!(AnFfxivClientStateEventV1, logout_type), 56);
    assert_eq!(offset_of!(AnFfxivClientStateV1, snapshot), 16);
    assert_eq!(offset_of!(AnFfxivClientStateV1, release), 48);
    println!("FFXIV_CLIENT_STATE_ABI_BODY_DONE handle=32 snapshot=48 event=64 table=56");
  }
}
