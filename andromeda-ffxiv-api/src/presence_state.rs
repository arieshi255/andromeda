//! Copied, bounded FFXIV presence observations.
//!
//! The adapter owns sampling and continuity.  Consumers receive values in a
//! caller-owned structure; no native address or presentation policy crosses
//! this boundary.
use andromeda_abi::{AnHeader, AnStatus, lifecycle::AnSubscriptionStateV1};
use core::ffi::c_void;

pub const PRESENCE_STATE_ABI_MAJOR: u32 = 1;
pub const PRESENCE_STATE_ABI_MINOR: u32 = 4;
pub const PRESENCE_STATE_NAMESPACE: &str = "ffxiv.presence_state";
pub const PRESENCE_STATE_TAG: u64 = 0x4646_5850_5354_5331;

pub const FLAG_PRODUCER_READY: u64 = 1 << 0;
pub const FLAG_STATE_KNOWN: u64 = 1 << 1;
pub const FLAG_CHARACTER_CONTINUITY: u64 = 1 << 2;
/// The copied observation is a qualifying logged-in local-character absence.
/// This is never a publishable character state; consumers must retain only an
/// already-authorized activity when they explicitly support this marker.
pub const FLAG_LOCAL_CHARACTER_ABSENT: u64 = 1 << 3;

pub const OBSERVATION_KIND_UNKNOWN: u8 = 0;
pub const OBSERVATION_KIND_READY: u8 = 1;
pub const OBSERVATION_KIND_LOCAL_CHARACTER_ABSENT: u8 = 2;
/// Verified lobby-offline/logout, distinguished from missing or failed reads.
pub const OBSERVATION_KIND_LOGGED_OUT: u8 = 3;

pub const OBSERVATION_PROVENANCE_NONE: u8 = 0;
pub const OBSERVATION_PROVENANCE_NATIVE_READY: u8 = 1;
pub const OBSERVATION_PROVENANCE_LOGGED_IN_LOCAL_CHARACTER_MISSING: u8 = 2;
pub const OBSERVATION_PROVENANCE_LOBBY_LOGGED_OUT: u8 = 3;

pub const KNOWN_CHARACTER_NAME: u64 = 1 << 0;
pub const KNOWN_FREE_COMPANY_TAG: u64 = 1 << 1;
pub const KNOWN_CURRENT_WORLD: u64 = 1 << 2;
pub const KNOWN_HOME_WORLD: u64 = 1 << 3;
pub const KNOWN_JOB: u64 = 1 << 4;
pub const KNOWN_LEVEL: u64 = 1 << 5;
pub const KNOWN_ONLINE: u64 = 1 << 6;
pub const KNOWN_CONDITIONS: u64 = 1 << 7;
pub const KNOWN_TERRITORY: u64 = 1 << 8;
pub const KNOWN_LOADING: u64 = 1 << 9;
pub const KNOWN_PARTY_COUNT: u64 = 1 << 10;
pub const KNOWN_CONTENT_ID: u64 = 1 << 11;
pub const KNOWN_HOUSING_WARD: u64 = 1 << 12;
pub const KNOWN_PUBLIC_INSTANCE: u64 = 1 << 13;
pub const KNOWN_ONLINE_STATUS_ID: u64 = 1 << 14;
/// v1.4: only canonical condition ordinal 34 is known.
pub const KNOWN_DUTY_CONDITION: u64 = 1 << 15;
/// v1.4: only canonical condition ordinals 35, 58 and 78 are known.
pub const KNOWN_CUTSCENE_CONDITIONS: u64 = 1 << 16;
/// The canonical indices are semantic identities, independent of native layout.
pub const DUTY_CONDITION_INDEX: usize = 34;
pub const CUTSCENE_CONDITION_INDICES: [usize; 3] = [35, 58, 78];

// Legacy names remain source aliases only. This unpublished service does not
// promise v1.0 consumer compatibility; the v1.4 body remains 336 bytes.
pub const KNOWN_FREE_COMPANY_NAME: u64 = KNOWN_FREE_COMPANY_TAG;

pub const ONLINE_UNKNOWN: u8 = 0;
pub const ONLINE_OFFLINE: u8 = 1;
pub const ONLINE_ONLINE: u8 = 2;

/// Raw `GameMain::TerritoryLoadState` values.  The native source documents
/// these as loading, loaded, and unloading/shutting down; they are not a
/// boolean readiness flag.  Zero remains the unknown/unobserved value.
pub const LOADING_UNKNOWN: u8 = 0;
pub const LOADING_LOADING: u8 = 1;
pub const LOADING_LOADED: u8 = 2;
pub const LOADING_UNLOADING: u8 = 3;

/// Fixed-width values.  Arrays are UTF-8 bytes copied from the game and are
/// NUL padded, never pointers.  Zero values are meaningful only when the
/// corresponding `known` bit is set.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AnFfxivPresenceStateV1 {
  pub header: AnHeader,
  /// Added in the existing AnHeader alignment padding; no payload size change.
  pub online_status_id: u8,
  /// Explicit discriminator for ready versus the non-publishable absence
  /// envelope. Older minor-version consumers reject the whole interface.
  pub observation_kind: u8,
  /// Producer provenance for the discriminator. This is not a native pointer
  /// or a personal-data field.
  pub observation_provenance: u8,
  pub _reserved: u8,
  pub flags: u64,
  pub owner_generation: u64,
  pub sample_sequence: u64,
  pub continuity_epoch: u64,
  pub sample_age_millis: u64,
  pub known: u64,
  pub content_id: u64,
  pub character_name: [u8; 64],
  pub free_company_tag: [u8; 64],
  pub current_world_id: u16,
  pub home_world_id: u16,
  pub job_id: u8,
  pub level: u8,
  pub online_state: u8,
  /// Raw `GameMain::TerritoryLoadState`: 1 loading, 2 loaded, 3 unloading.
  pub loading_state: u8,
  pub territory_id: u32,
  pub map_id: u32,
  pub party_count: u8,
  pub party_known: u8,
  pub housing_ward: u16,
  pub public_instance_id: u32,
  /// KNOWN_CONDITIONS covers the entire array; the v1.4 subset bits cover only
  /// their documented indices. Unmarked zero bytes are not known false.
  pub condition_flags: [u8; 112]
}

impl Default for AnFfxivPresenceStateV1 {
  fn default() -> Self {
    Self {
      header: AnHeader::default(),
      online_status_id: 0,
      observation_kind: OBSERVATION_KIND_UNKNOWN,
      observation_provenance: OBSERVATION_PROVENANCE_NONE,
      _reserved: 0,
      flags: 0,
      owner_generation: 0,
      sample_sequence: 0,
      continuity_epoch: 0,
      sample_age_millis: 0,
      known: 0,
      content_id: 0,
      character_name: [0; 64],
      free_company_tag: [0; 64],
      current_world_id: 0,
      home_world_id: 0,
      job_id: 0,
      level: 0,
      online_state: ONLINE_UNKNOWN,
      loading_state: LOADING_UNKNOWN,
      territory_id: 0,
      map_id: 0,
      party_count: 0,
      party_known: 0,
      housing_ward: 0,
      public_instance_id: 0,
      condition_flags: [0; 112]
    }
  }
}

pub type AnFfxivPresenceStateSnapshotFn =
  unsafe extern "C" fn(*mut c_void, *mut AnFfxivPresenceStateV1, u32) -> AnStatus;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AnFfxivPresenceStateV1Table {
  pub header: AnHeader,
  pub snapshot: Option<AnFfxivPresenceStateSnapshotFn>
}

// Kept as a named alias for C consumers that prefer the interface name.
pub type AnFfxivPresenceState = AnFfxivPresenceStateV1Table;

#[allow(dead_code)]
type _PresenceCleanupWitness = AnSubscriptionStateV1;

#[cfg(test)]
mod tests {
  use super::*;
  use core::mem::{align_of, offset_of, size_of};

  #[test]
  fn windows_x64_presence_state_layout() {
    assert_eq!(size_of::<AnFfxivPresenceStateV1>(), 336);
    assert_eq!(align_of::<AnFfxivPresenceStateV1>(), 8);
    assert_eq!(offset_of!(AnFfxivPresenceStateV1, online_status_id), 12);
    assert_eq!(offset_of!(AnFfxivPresenceStateV1, observation_kind), 13);
    assert_eq!(offset_of!(AnFfxivPresenceStateV1, observation_provenance), 14);
    assert_eq!(offset_of!(AnFfxivPresenceStateV1, sample_sequence), 32);
    assert_eq!(offset_of!(AnFfxivPresenceStateV1, character_name), 72);
    assert_eq!(offset_of!(AnFfxivPresenceStateV1, condition_flags), 224);
    assert_eq!(size_of::<AnFfxivPresenceStateV1Table>(), 24);
    assert_eq!(offset_of!(AnFfxivPresenceStateV1Table, snapshot), 16);
    println!("FFXIV_PRESENCE_STATE_ABI_BODY_DONE snapshot=336 table=24");
  }

  #[test]
  fn unknown_values_are_not_zero_claims() {
    let state = AnFfxivPresenceStateV1::default();
    assert_eq!(state.known, 0);
    assert_eq!(state.content_id, 0);
    assert_eq!(state.online_state, ONLINE_UNKNOWN);
  }
}
