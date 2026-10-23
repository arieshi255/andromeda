//! Canonical wire declarations for the game-specific player interface.
//!
//! This crate owns the declarations while `andromeda-abi` remains generic. The
//! layouts and callback signatures are intentionally unchanged from the former
//! location so native plugin wire compatibility is preserved.

pub use andromeda_abi::{ABI_MINOR, AnHeader, AnStatus};
use core::ffi::c_void;

pub const GAME_FFXIV_PLAYER: &[u8] = b"game.ffxiv.player";
pub const GAME_FFXIV_PLAYER_MAJOR: u32 = 1;
pub const FFXIV_PLAYER_MAJOR: u32 = GAME_FFXIV_PLAYER_MAJOR;
pub const FFXIV_PLAYER_FLAG_BEST_EFFORT: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AnFfxivPlayerSnapshotV1 {
  pub header: AnHeader,
  pub sampled_at_ns: u64,
  pub sequence: u64,
  pub module_generation: u64,
  pub entity_id: u32,
  pub health: u32,
  pub max_health: u32,
  pub mana: u32,
  pub max_mana: u32,
  pub current_world: u16,
  pub home_world: u16,
  pub class_job: u8,
  pub level: u8,
  pub reserved: [u8; 2],
  pub flags: u32,
  pub name_len: u32,
  pub name_utf8: [u8; 64]
}

impl Default for AnFfxivPlayerSnapshotV1 {
  fn default() -> Self {
    Self {
      header: AnHeader::default(),
      sampled_at_ns: 0,
      sequence: 0,
      module_generation: 0,
      entity_id: 0,
      health: 0,
      max_health: 0,
      mana: 0,
      max_mana: 0,
      current_world: 0,
      home_world: 0,
      class_job: 0,
      level: 0,
      reserved: [0; 2],
      flags: 0,
      name_len: 0,
      name_utf8: [0; 64]
    }
  }
}

pub type AnFfxivPlayerSnapshotFn = unsafe extern "C" fn(
  session_context: *mut c_void,
  output: *mut AnFfxivPlayerSnapshotV1,
  out_capacity: u32
) -> AnStatus;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnFfxivPlayerV1 {
  pub header: AnHeader,
  pub snapshot: Option<AnFfxivPlayerSnapshotFn>
}

impl Default for AnFfxivPlayerV1 {
  fn default() -> Self {
    Self {
      header: AnHeader::default(),
      snapshot: None
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use core::mem::{offset_of, size_of};

  #[test]
  fn historical_layouts_and_namespace_are_preserved() {
    assert_eq!(GAME_FFXIV_PLAYER, b"game.ffxiv.player");
    assert_eq!(FFXIV_PLAYER_MAJOR, 1);
    assert_eq!(size_of::<AnFfxivPlayerSnapshotV1>(), 144);
    assert_eq!(offset_of!(AnFfxivPlayerSnapshotV1, sampled_at_ns), 16);
    assert_eq!(offset_of!(AnFfxivPlayerSnapshotV1, sequence), 24);
    assert_eq!(offset_of!(AnFfxivPlayerSnapshotV1, module_generation), 32);
    assert_eq!(offset_of!(AnFfxivPlayerSnapshotV1, entity_id), 40);
    assert_eq!(offset_of!(AnFfxivPlayerSnapshotV1, current_world), 60);
    assert_eq!(offset_of!(AnFfxivPlayerSnapshotV1, reserved), 66);
    assert_eq!(offset_of!(AnFfxivPlayerSnapshotV1, flags), 68);
    assert_eq!(offset_of!(AnFfxivPlayerSnapshotV1, name_len), 72);
    assert_eq!(offset_of!(AnFfxivPlayerSnapshotV1, name_utf8), 76);
    assert_eq!(size_of::<AnFfxivPlayerV1>(), 24);
    assert_eq!(offset_of!(AnFfxivPlayerV1, snapshot), 16);
  }
}
