//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ccb17e8940b3Fn = unsafe extern "win64" fn(u32, *mut u8) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ccb17e8940b3 {
  type Function = Binding_ccb17e8940b3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4ae29cab24d3Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::AddonAetherCurrent, i32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4ae29cab24d3 {
  type Function = Binding_4ae29cab24d3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_103e013f5d39Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::AddonArmouryBoard, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_103e013f5d39 {
  type Function = Binding_103e013f5d39Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ee17f7a53bf5Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::AddonArmouryBoard, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ee17f7a53bf5 {
  type Function = Binding_ee17f7a53bf5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_045d86718353Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::AddonBuddy, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_045d86718353 {
  type Function = Binding_045d86718353Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_27a65d92fc2fFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::AddonCharaSelectWorldServer,
  i32,
  *mut *mut crate::native::component::gui::AtkResNode,
  *mut crate::native::component::gui::AtkComponentListItemRenderer
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_27a65d92fc2f {
  type Function = Binding_27a65d92fc2fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_71eab134ae8eFn = unsafe extern "win64" fn(*mut crate::native::client::ui::AddonCharacter, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_71eab134ae8e {
  type Function = Binding_71eab134ae8eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d5ea7429a468Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::AddonCharacterClass, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d5ea7429a468 {
  type Function = Binding_d5ea7429a468Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5cc0a7f40e9eFn = unsafe extern "win64" fn(*mut crate::native::client::ui::AddonChatLog, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5cc0a7f40e9e {
  type Function = Binding_5cc0a7f40e9eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5996c0ac53d1Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::AddonChatLog) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5996c0ac53d1 {
  type Function = Binding_5996c0ac53d1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3c6362ce13deFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::AddonContextMenu, i32, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3c6362ce13de {
  type Function = Binding_3c6362ce13deFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9b8607513759Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::AddonFateProgress,
  i32,
  *mut crate::native::component::gui::AtkEvent
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9b8607513759 {
  type Function = Binding_9b8607513759Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_dd9b86187006Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::AddonFlyText,
  u32,
  u32,
  *mut crate::native::component::gui::NumberArrayData,
  u32,
  u32,
  *mut crate::native::component::gui::StringArrayData,
  u32,
  u32,
  i32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_dd9b86187006 {
  type Function = Binding_dd9b86187006Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5aa7b5b52cbbFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::AddonGSInfoEditDeck, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5aa7b5b52cbb {
  type Function = Binding_5aa7b5b52cbbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_31fb2dc7f2d8Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::AddonGathering) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_31fb2dc7f2d8 {
  type Function = Binding_31fb2dc7f2d8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_403c16ecaa4eFn = unsafe extern "win64" fn(*mut crate::native::client::ui::AddonInventory, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_403c16ecaa4e {
  type Function = Binding_403c16ecaa4eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2756382f86e7Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::AddonInventoryBuddy, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2756382f86e7 {
  type Function = Binding_2756382f86e7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3928afb50581Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::AddonInventoryEvent, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3928afb50581 {
  type Function = Binding_3928afb50581Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d04c6494f087Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::AddonInventoryExpansion, i32, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d04c6494f087 {
  type Function = Binding_d04c6494f087Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8fca7fd5c752Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::AddonInventoryLarge, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8fca7fd5c752 {
  type Function = Binding_8fca7fd5c752Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f1322b44f47bFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::AddonInventoryRetainer, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f1322b44f47b {
  type Function = Binding_f1322b44f47bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a02d72818c47Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::AddonInventoryRetainerLarge, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a02d72818c47 {
  type Function = Binding_a02d72818c47Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2a29225ca4bdFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::AddonItemDetail,
  *mut crate::native::component::gui::NumberArrayData,
  *mut crate::native::component::gui::StringArrayData
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2a29225ca4bd {
  type Function = Binding_2a29225ca4bdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6795650fe548Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::AddonItemDetail,
  *mut crate::native::component::gui::NumberArrayData,
  *mut crate::native::component::gui::StringArrayData
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6795650fe548 {
  type Function = Binding_6795650fe548Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_82c912d8c33eFn = unsafe extern "win64" fn(*mut crate::native::client::ui::AddonItemSearch, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_82c912d8c33e {
  type Function = Binding_82c912d8c33eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c1f0b0d57041Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::AddonListIcon, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c1f0b0d57041 {
  type Function = Binding_c1f0b0d57041Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_405543740324Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::AddonMainCross) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_405543740324 {
  type Function = Binding_405543740324Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_beef7949bfcdFn = unsafe extern "win64" fn(
  *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_addonmaincross_commanddata,
  *mut crate::native::client::ui::addon_main_cross_members::CommandData,
  *mut crate::native::client::ui::addon_main_cross_members::CommandData
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_beef7949bfcd {
  type Function = Binding_beef7949bfcdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f6648b2b6d65Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::AddonMainCross, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f6648b2b6d65 {
  type Function = Binding_f6648b2b6d65Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_db87edd0f583Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::AddonMinionMountBase) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_db87edd0f583 {
  type Function = Binding_db87edd0f583Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_425fe1307265Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::addon_name_plate_members::BakePlateRenderer,
  *mut crate::native::client::ui::addon_name_plate_members::NamePlateObject
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_425fe1307265 {
  type Function = Binding_425fe1307265Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8d01675612f7Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::addon_name_plate_members::BakePlateRenderer,
  *mut crate::native::component::gui::AtkTextNode
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8d01675612f7 {
  type Function = Binding_8d01675612f7Fn;
}
