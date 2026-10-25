//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6802dc9be2cfFn = unsafe extern "win64" fn(*mut crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface, u8) -> *mut crate::native::client::game::charamake_avatar_save_data_container_members::SavedAppearanceSlot;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6802dc9be2cf {
  type Function = Binding_6802dc9be2cfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c6d95713957eFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface
) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c6d95713957e {
  type Function = Binding_c6d95713957eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_110507f5707dFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface,
  u8
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_110507f5707d {
  type Function = Binding_110507f5707dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_588fcee05e9eFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface
) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_588fcee05e9e {
  type Function = Binding_588fcee05e9eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_145e4612c0b1Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::Conditions, u32, i32, i32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_145e4612c0b1 {
  type Function = Binding_145e4612c0b1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3da7c0e142f6Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ContentInventoryManager, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3da7c0e142f6 {
  type Function = Binding_3da7c0e142f6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ca31cba9bf14Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::game::ContentInventoryProvider,
    u8
  ) -> *mut crate::native::client::game::ContentInventoryProvider;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ca31cba9bf14 {
  type Function = Binding_ca31cba9bf14Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e27c0362153cFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ContentInventoryProvider, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e27c0362153c {
  type Function = Binding_e27c0362153cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_261a94d3fb35Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ContentInventoryProvider, u16) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_261a94d3fb35 {
  type Function = Binding_261a94d3fb35Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9ef9cbaf62c3Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ContentInventoryProvider) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9ef9cbaf62c3 {
  type Function = Binding_9ef9cbaf62c3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6aef7c36afddFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ContentInventoryProvider) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6aef7c36afdd {
  type Function = Binding_6aef7c36afddFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ccd912cde0d0Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::control::ActionTimelineSequencer, u32) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ccd912cde0d0 {
  type Function = Binding_ccd912cde0d0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_aa7e6390098fFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::control::ActionTimelineSequencer, u32) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_aa7e6390098f {
  type Function = Binding_aa7e6390098fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5d547ed8f76bFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::control::ActionTimelineSequencer,
  u16,
  *mut core::ffi::c_void
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5d547ed8f76b {
  type Function = Binding_5d547ed8f76bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_710a002737b7Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::control::ActionTimelineSequencer, u32, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_710a002737b7 {
  type Function = Binding_710a002737b7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e864c6ade8d1Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::control::ActionTimelineSequencer, u32, u16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e864c6ade8d1 {
  type Function = Binding_e864c6ade8d1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e3f072e39df9Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::control::CameraManager
) -> *mut crate::native::client::game::Camera;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e3f072e39df9 {
  type Function = Binding_e3f072e39df9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cf74d9b555fcFn = unsafe extern "win64" fn(*mut crate::native::client::game::control::Control) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cf74d9b555fc {
  type Function = Binding_cf74d9b555fcFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_14c22c60e2f1Fn = unsafe extern "win64" fn(*mut crate::native::client::game::control::Control) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_14c22c60e2f1 {
  type Function = Binding_14c22c60e2f1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_dc87ad0ef70bFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::control::EmoteController) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_dc87ad0ef70b {
  type Function = Binding_dc87ad0ef70bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_92bd4cb5ba07Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::control::EmoteController) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_92bd4cb5ba07 {
  type Function = Binding_92bd4cb5ba07Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_74d2d23c0de9Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::control::EmoteController) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_74d2d23c0de9 {
  type Function = Binding_74d2d23c0de9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_94c2a7848d1fFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::control::EmoteController,
  u32,
  *mut crate::native::client::game::control::emote_controller_members::PlayEmoteOption
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_94c2a7848d1f {
  type Function = Binding_94c2a7848d1fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_222e05b36e67Fn = unsafe extern "win64" fn(
  u32,
  *mut crate::native::client::game::control::emote_controller_members::EmoteDetails
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_222e05b36e67 {
  type Function = Binding_222e05b36e67Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_288666412fdaFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::control::EmoteManager, u16) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_288666412fda {
  type Function = Binding_288666412fdaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5a73e28f4a90Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::control::EmoteManager,
  u16,
  *mut crate::native::client::game::control::emote_controller_members::PlayEmoteOption
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5a73e28f4a90 {
  type Function = Binding_5a73e28f4a90Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_415cae627feaFn = unsafe extern "win64" fn() -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_415cae627fea {
  type Function = Binding_415cae627feaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e803678ac1a5Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::control::move_control::MoveController) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e803678ac1a5 {
  type Function = Binding_e803678ac1a5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bae027c35d34Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::control::move_control::MoveController) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bae027c35d34 {
  type Function = Binding_bae027c35d34Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_690420417676Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::control::SpectatorSystem, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_690420417676 {
  type Function = Binding_690420417676Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1025229f0d80Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::control::SpectatorSystem, u32, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1025229f0d80 {
  type Function = Binding_1025229f0d80Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_acae3b655e04Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::control::TargetSystem
) -> *mut crate::native::client::game::object::GameObject;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_acae3b655e04 {
  type Function = Binding_acae3b655e04Fn;
}
