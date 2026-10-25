//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4d21a187e10bFn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::PvPProfile) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4d21a187e10b {
  type Function = Binding_4d21a187e10bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_39ad1b6a3d2bFn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::RecipeNote, u8) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_39ad1b6a3d2b {
  type Function = Binding_39ad1b6a3d2bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_de02521b57e7Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::RecipeNote, *mut core::ffi::c_void) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_de02521b57e7 {
  type Function = Binding_de02521b57e7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_74e2f6860f0cFn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::RecipeNote) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_74e2f6860f0c {
  type Function = Binding_74e2f6860f0cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2e5a6bc09ef9Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::RecipeNote, u16) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2e5a6bc09ef9 {
  type Function = Binding_2e5a6bc09ef9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_179771cd4b12Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::ui::RelicNote,
  *mut crate::native::client::game::character::Character
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_179771cd4b12 {
  type Function = Binding_179771cd4b12Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7c65cdd06dc8Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::Telepo, *mut core::ffi::c_void, i16, u8, u8) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7c65cdd06dc8 {
  type Function = Binding_7c65cdd06dc8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8974fa76518bFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::telepo_members::SelectUseTicketInvoker, u32, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8974fa76518b {
  type Function = Binding_8974fa76518bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ee5019da10f2Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::Telepo, u32, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ee5019da10f2 {
  type Function = Binding_ee5019da10f2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_91e0e3161c4fFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::game::ui::Telepo
  )
    -> *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_teleportinfo;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_91e0e3161c4f {
  type Function = Binding_91e0e3161c4fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_924a135055d5Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::TerritoryInfo, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_924a135055d5 {
  type Function = Binding_924a135055d5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d50f41f610abFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::WarpInfo, i32, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d50f41f610ab {
  type Function = Binding_d50f41f610abFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2116f4ef9616Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::WeaponState) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2116f4ef9616 {
  type Function = Binding_2116f4ef9616Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_96b9c8f77d19Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::WeaponState) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_96b9c8f77d19 {
  type Function = Binding_96b9c8f77d19Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1721e207ab80Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::WeaponState, u8, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1721e207ab80 {
  type Function = Binding_1721e207ab80Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2e4e3b75859cFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::WeaponState, u8, u8, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2e4e3b75859c {
  type Function = Binding_2e4e3b75859cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1c05ea798a81Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::WeaponState, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1c05ea798a81 {
  type Function = Binding_1c05ea798a81Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2bebbc046a7bFn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::WeaponState) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2bebbc046a7b {
  type Function = Binding_2bebbc046a7bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1275691998b8Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::wks::WKSContentInventoryContainer) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1275691998b8 {
  type Function = Binding_1275691998b8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2e030fd637eaFn = unsafe extern "win64" fn(*mut crate::native::client::game::wks::WKSManager, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2e030fd637ea {
  type Function = Binding_2e030fd637eaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_30bdaa480aedFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::wks::WKSManager, u16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_30bdaa480aed {
  type Function = Binding_30bdaa480aedFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c7211ff9f159Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::wks::WKSMechaEventStageHandlerBase) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c7211ff9f159 {
  type Function = Binding_c7211ff9f159Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_349db367389aFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::wks::WKSMissionModule) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_349db367389a {
  type Function = Binding_349db367389aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_01a7b37197aaFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::wks::WKSMissionModule, u16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_01a7b37197aa {
  type Function = Binding_01a7b37197aaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_58aadf1e82b8Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::wks::WKSMissionModule) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_58aadf1e82b8 {
  type Function = Binding_58aadf1e82b8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0c097fcefc9aFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::wks::WKSModuleBase,
  u8
) -> *mut crate::native::client::game::wks::WKSModuleBase;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0c097fcefc9a {
  type Function = Binding_0c097fcefc9aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f17b351d7937Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::wks::WKSModuleBase, *mut u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f17b351d7937 {
  type Function = Binding_f17b351d7937Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c45a53a525e9Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::wks::WKSModuleBase, i32, i32, i32, i32, i32, i32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c45a53a525e9 {
  type Function = Binding_c45a53a525e9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b6f67612a08bFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::wks::WKSResearchModule, u8, u8) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b6f67612a08b {
  type Function = Binding_b6f67612a08bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_838636bd3948Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::wks::WKSResearchModule, u8, u8) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_838636bd3948 {
  type Function = Binding_838636bd3948Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0c89be907158Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::wks::WKSResearchModule, u8, u8) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0c89be907158 {
  type Function = Binding_0c89be907158Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_84dd4fcdbd8eFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::wks::WKSResearchModule, u8, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_84dd4fcdbd8e {
  type Function = Binding_84dd4fcdbd8eFn;
}
