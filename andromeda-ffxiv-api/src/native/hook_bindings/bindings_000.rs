//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d008b05ce903Fn =
  unsafe extern "win64" fn(
    *mut crate::native::application::network::lobby_client::LobbyRequestCallback,
    u8
  ) -> *mut crate::native::application::network::lobby_client::LobbyRequestCallback;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d008b05ce903 {
  type Function = Binding_d008b05ce903Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a03f77a815e1Fn = unsafe extern "win64" fn(
  *mut crate::native::application::network::lobby_client::LobbyRequestCallback,
  *mut crate::native::application::network::lobby_client::LobbyStatusCode
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a03f77a815e1 {
  type Function = Binding_a03f77a815e1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_aaf5ef350894Fn = unsafe extern "win64" fn(
  *mut crate::native::application::network::LogoutCallbackInterface,
  *mut crate::native::application::network::logout_callback_interface_members::LogoutParams
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_aaf5ef350894 {
  type Function = Binding_aaf5ef350894Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e518dca0fd1cFn =
  unsafe extern "win64" fn(*mut crate::native::application::network::ZoneClient, isize, u32, u32, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e518dca0fd1c {
  type Function = Binding_e518dca0fd1cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1db594fa2b27Fn =
  unsafe extern "win64" fn(*mut crate::native::application::network::ZoneLoginCallbackInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1db594fa2b27 {
  type Function = Binding_1db594fa2b27Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a63edad40360Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ActionManager, i32, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a63edad40360 {
  type Function = Binding_a63edad40360Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_188bb0d4265dFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::ActionManager,
  *mut crate::native::interop::framework::Vector3,
  u64
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_188bb0d4265d {
  type Function = Binding_188bb0d4265dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f8d74cc5fc2fFn =
  unsafe extern "win64" fn(u32, *mut crate::native::client::game::object::GameObject) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f8d74cc5fc2f {
  type Function = Binding_f8d74cc5fc2fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_35af922e132cFn = unsafe extern "win64" fn(
  u32,
  *mut crate::native::client::game::object::GameObject,
  *mut crate::native::client::game::object::GameObject
) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_35af922e132c {
  type Function = Binding_35af922e132cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c47af653cbeaFn = unsafe extern "win64" fn(u32) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c47af653cbea {
  type Function = Binding_c47af653cbeaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e42761e8d18eFn = unsafe extern "win64" fn(*mut crate::native::client::game::ActionManager, i32) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e42761e8d18e {
  type Function = Binding_e42761e8d18eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_21fb2f3969fdFn = unsafe extern "win64" fn(*mut crate::native::client::game::ActionManager, u32) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_21fb2f3969fd {
  type Function = Binding_21fb2f3969fdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a60f1f51f7e2Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ActionManager, u32) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a60f1f51f7e2 {
  type Function = Binding_a60f1f51f7e2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6f18dc62b62aFn = unsafe extern "win64" fn(u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6f18dc62b62a {
  type Function = Binding_6f18dc62b62aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_18a1aebae562Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::ActionManager,
  *mut crate::native::interop::framework::Vector3
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_18a1aebae562 {
  type Function = Binding_18a1aebae562Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_878755d64d41Fn = unsafe extern "win64" fn(u32, u32) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_878755d64d41 {
  type Function = Binding_878755d64d41Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7102db5aa317Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ActionManager, i32, u32) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7102db5aa317 {
  type Function = Binding_7102db5aa317Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_21be38c63a60Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::ActionManager,
  i32
) -> *mut crate::native::client::game::RecastDetail;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_21be38c63a60 {
  type Function = Binding_21be38c63a60Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_096e20ee48b8Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ActionManager, i32) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_096e20ee48b8 {
  type Function = Binding_096e20ee48b8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f9ab032d701cFn = unsafe extern "win64" fn(*mut crate::native::client::game::ActionManager) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f9ab032d701c {
  type Function = Binding_f9ab032d701cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_886fbbd07561Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ActionManager, *mut u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_886fbbd07561 {
  type Function = Binding_886fbbd07561Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_224cc8cd94b4Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ActionManager, i32, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_224cc8cd94b4 {
  type Function = Binding_224cc8cd94b4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0a5666853147Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ActionManager) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0a5666853147 {
  type Function = Binding_0a5666853147Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d10e471dee15Fn = unsafe extern "win64" fn(*mut crate::native::client::game::BGMSystem, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d10e471dee15 {
  type Function = Binding_d10e471dee15Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0c0ebad8b7c6Fn = unsafe extern "win64" fn(u16, u32, u8, u8, u32, u32, u32, u8, u8, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0c0ebad8b7c6 {
  type Function = Binding_0c0ebad8b7c6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2535b25e6fe5Fn = unsafe extern "win64" fn(
  u32,
  *mut crate::native::client::game::character::BattleChara,
  i32,
  i32,
  i32,
  i32,
  f32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2535b25e6fe5 {
  type Function = Binding_2535b25e6fe5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7d0afdafd9a5Fn =
  unsafe extern "win64" fn(u32, *mut crate::native::client::game::character::BattleChara, i32, i32, i32, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7d0afdafd9a5 {
  type Function = Binding_7d0afdafd9a5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b4db93c8d1eaFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::BattleChara,
  *mut crate::native::client::game::character::BattleChara,
  i32,
  u8,
  u32,
  i32,
  i32,
  i32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b4db93c8d1ea {
  type Function = Binding_b4db93c8d1eaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b037f005f6c6Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::character::BattleChara,
  *mut crate::native::client::game::character::BattleChara,
  i32,
  u8,
  u8,
  u32,
  i32,
  i32,
  i32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b037f005f6c6 {
  type Function = Binding_b037f005f6c6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b80c83774417Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::Camera
) -> *mut crate::native::client::game::object::GameObject;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b80c83774417 {
  type Function = Binding_b80c83774417Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1a85528cb43fFn = unsafe extern "win64" fn(*mut crate::native::client::game::Camera) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1a85528cb43f {
  type Function = Binding_1a85528cb43fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_689d12130919Fn = unsafe extern "win64" fn(*mut crate::native::client::game::Camera) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_689d12130919 {
  type Function = Binding_689d12130919Fn;
}
