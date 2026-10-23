use std::ffi::c_char;

#[repr(C)]
pub struct FfxivApi {
  pub get_player_name: extern "C" fn(handle: u64) -> *const c_char,
  pub get_zone_id: extern "C" fn() -> u32
}

#[repr(C)]
pub struct FfxivApi3_30 {
  pub get_player_hp: extern "C" fn(id: u32) -> i32 // fields match 3.30 layout
}

#[repr(C)]
pub struct FfxivApi7_31 {
  pub get_player_hp: extern "C" fn(id: u32) -> i64,
  pub get_player_mana: extern "C" fn(id: u32) -> i32 // fields match 7.31 layout
}
