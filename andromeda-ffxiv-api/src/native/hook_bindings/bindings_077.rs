//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ffade75fcf19Fn =
  unsafe extern "win64" fn(
    *mut crate::native::component::gui::atk_tooltip_manager_members::AtkTooltipArgs
  ) -> *mut crate::native::component::gui::atk_tooltip_manager_members::AtkTooltipArgs;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ffade75fcf19 {
  type Function = Binding_ffade75fcf19Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_63a2aa4cd6d0Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkTooltipManager,
  *mut crate::native::component::gui::AtkResNode
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_63a2aa4cd6d0 {
  type Function = Binding_63a2aa4cd6d0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1c38c2dccca2Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkTooltipManager, u16, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1c38c2dccca2 {
  type Function = Binding_1c38c2dccca2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cde7a0e0b17cFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkTooltipManager, u16, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cde7a0e0b17c {
  type Function = Binding_cde7a0e0b17cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9bdf5bbc4e02Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUIColorHolder, u8, u32) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9bdf5bbc4e02 {
  type Function = Binding_9bdf5bbc4e02Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9bf3831e8fb3Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUIColorHolder, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9bf3831e8fb3 {
  type Function = Binding_9bf3831e8fb3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_426b20138afeFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUldManager,
  *mut u8,
  *mut crate::native::component::gui::AtkUldObjectInfo,
  *mut u8,
  *mut crate::native::component::gui::AtkTimelineManager
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_426b20138afe {
  type Function = Binding_426b20138afeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c9a6b2b9acadFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUldManager,
  u32
) -> *mut crate::native::component::gui::AtkComponentBase;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c9a6b2b9acad {
  type Function = Binding_c9a6b2b9acadFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_954406bbb808Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUldManager,
  u32
) -> *mut crate::native::component::gui::AtkResNode;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_954406bbb808 {
  type Function = Binding_954406bbb808Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_936b2d2e5eecFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUldManager,
  u32,
  u32,
  u32
) -> *mut crate::native::component::gui::AtkResNode;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_936b2d2e5eec {
  type Function = Binding_936b2d2e5eecFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_28dea83e8d21Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUldManager, u16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_28dea83e8d21 {
  type Function = Binding_28dea83e8d21Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_adbd5346e1b3Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUldManager) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_adbd5346e1b3 {
  type Function = Binding_adbd5346e1b3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d33d69820f16Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUldManager,
  u32,
  u32,
  u32
) -> *mut crate::native::component::gui::AtkResNode;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d33d69820f16 {
  type Function = Binding_d33d69820f16Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8bffa8e22d6dFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUldManager,
  *mut crate::native::component::gui::AtkResNode
) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8bffa8e22d6d {
  type Function = Binding_8bffa8e22d6dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4ff03bc65845Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUldManager) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4ff03bc65845 {
  type Function = Binding_4ff03bc65845Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f565bc5cada3Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkTextNode, *mut u8, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f565bc5cada3 {
  type Function = Binding_f565bc5cada3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_37bc2d1de4a5Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUldManager,
  u32
) -> *mut crate::native::component::gui::AtkResNode;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_37bc2d1de4a5 {
  type Function = Binding_37bc2d1de4a5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_52bd293637f1Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUldManager,
  *mut u8,
  u32,
  *mut u16,
  *mut crate::native::component::gui::AtkUldAsset,
  *mut crate::native::component::gui::AtkUldPartsList,
  u16,
  u16,
  *mut crate::native::component::gui::AtkResourceRendererManager,
  u8,
  u8
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_52bd293637f1 {
  type Function = Binding_52bd293637f1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_eae8a9f79416Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUldManager,
  *mut u8,
  u32,
  *mut crate::native::component::gui::AtkTimelineManager,
  *mut crate::native::component::gui::AtkResNode
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_eae8a9f79416 {
  type Function = Binding_eae8a9f79416Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_20a2e4cf0f52Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUldManager, *mut u8, *mut u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_20a2e4cf0f52 {
  type Function = Binding_20a2e4cf0f52Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ac4b4c3cd308Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUldManager) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ac4b4c3cd308 {
  type Function = Binding_ac4b4c3cd308Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7dc7c17a402dFn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUldManager) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7dc7c17a402d {
  type Function = Binding_7dc7c17a402dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_49e6cae5cd9bFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUldManager,
  *mut crate::native::client::system::memory::IMemorySpace,
  *mut crate::native::component::gui::AtkResNode,
  *mut *mut crate::native::component::gui::AtkUldPartsList,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_49e6cae5cd9b {
  type Function = Binding_49e6cae5cd9bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ba6d0c5b8994Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUldManager,
  *mut crate::native::client::system::memory::IMemorySpace,
  *mut u8,
  *mut u8,
  u16
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ba6d0c5b8994 {
  type Function = Binding_ba6d0c5b8994Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5a795c1b9610Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUldManager) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5a795c1b9610 {
  type Function = Binding_5a795c1b9610Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a7241d8fedceFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUnitBase, i16, i16) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a7241d8fedce {
  type Function = Binding_a7241d8fedceFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b28c33ed599bFn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUnitBase, i32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b28c33ed599b {
  type Function = Binding_b28c33ed599bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_59c5b4594529Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUnitBase, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_59c5b4594529 {
  type Function = Binding_59c5b4594529Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4570c70d9573Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUnitBase,
  *mut crate::native::component::gui::AtkResNode
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4570c70d9573 {
  type Function = Binding_4570c70d9573Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0ed9c5c971deFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUnitBase
) -> *mut crate::native::component::gui::AtkUnitBase;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0ed9c5c971de {
  type Function = Binding_0ed9c5c971deFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d6f61f875713Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUnitBase) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d6f61f875713 {
  type Function = Binding_d6f61f875713Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f29b3bfa3588Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUnitBase) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f29b3bfa3588 {
  type Function = Binding_f29b3bfa3588Fn;
}
