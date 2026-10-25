//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d9d868dc1291Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentXBMPetParty, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d9d868dc1291 {
  type Function = Binding_d9d868dc1291Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d106031fd8a7Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentXBMPetParty, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d106031fd8a7 {
  type Function = Binding_d106031fd8a7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5d9b71001704Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentXBMPetParty, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5d9b71001704 {
  type Function = Binding_5d9b71001704Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_44a870653d0fFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::CharaSelectCharacterEntry) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_44a870653d0f {
  type Function = Binding_44a870653d0fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_456a497b851dFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::CharaSelectCharacterEntry) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_456a497b851d {
  type Function = Binding_456a497b851dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4b2ab2d9b089Fn = unsafe extern "win64" fn() -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4b2ab2d9b089 {
  type Function = Binding_4b2ab2d9b089Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_558dfd4d240aFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::agent::hud_status_members::Status,
  i32,
  i32,
  i32,
  *mut crate::native::client::game::StatusManager,
  *mut crate::native::client::game::ui::PlayerState,
  u16,
  u16,
  u16,
  isize,
  i32
) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_558dfd4d240a {
  type Function = Binding_558dfd4d240aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_20a95b96744cFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::agent::HudStatus,
  *mut crate::native::component::gui::NumberArrayData,
  *mut crate::native::component::gui::StringArrayData
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_20a95b96744c {
  type Function = Binding_20a95b96744cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b8dc8b4036d7Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::agent::HudStatus,
  *mut crate::native::component::gui::NumberArrayData
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b8dc8b4036d7 {
  type Function = Binding_b8dc8b4036d7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d0eca833c106Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::agent::HudStatus,
  *mut crate::native::component::gui::NumberArrayData,
  *mut crate::native::client::game::character::BattleChara
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d0eca833c106 {
  type Function = Binding_d0eca833c106Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_098c7262686bFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::ui::agent::LobbyData,
    i32,
    i32,
    i32
  ) -> *mut crate::native::client::ui::agent::CharaSelectCharacterEntry;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_098c7262686b {
  type Function = Binding_098c7262686bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e717f84390a5Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::ui::agent::LobbyData,
    u8,
    u64
  ) -> *mut crate::native::client::ui::agent::CharaSelectCharacterEntry;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e717f84390a5 {
  type Function = Binding_e717f84390a5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d60310225dfeFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::ui::agent::RecipeSearchContext,
    u8
  ) -> *mut crate::native::client::ui::agent::RecipeSearchContext;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d60310225dfe {
  type Function = Binding_d60310225dfeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_07c96d8cd7a3Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::RecipeSearchContext) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_07c96d8cd7a3 {
  type Function = Binding_07c96d8cd7a3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1e835d7a78b6Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::RecipeSearchContext) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1e835d7a78b6 {
  type Function = Binding_1e835d7a78b6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e4b127940dc8Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::agent::TofuListData,
  i32,
  *mut crate::native::client::system::string::Utf8String
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e4b127940dc8 {
  type Function = Binding_e4b127940dc8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5d4f2c73583cFn = unsafe extern "win64" fn(*mut crate::native::client::ui::agent::TofuListData) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5d4f2c73583c {
  type Function = Binding_5d4f2c73583cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6df91f37f347Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::TofuListData, i32, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6df91f37f347 {
  type Function = Binding_6df91f37f347Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d894592da196Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::TofuListData, i32, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d894592da196 {
  type Function = Binding_d894592da196Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_734c03d8a107Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::Atk2DAreaMap) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_734c03d8a107 {
  type Function = Binding_734c03d8a107Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2375e776eb3aFn = unsafe extern "win64" fn(*mut crate::native::client::ui::Atk2DAreaMap) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2375e776eb3a {
  type Function = Binding_2375e776eb3aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b56a482e50b9Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::Atk2DAreaMap, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b56a482e50b9 {
  type Function = Binding_b56a482e50b9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c4d308fdf55dFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::ui::Atk2DAreaMap,
    u32
  ) -> *mut crate::native::client::ui::atk2d_area_map_members::AreaMapMarker;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c4d308fdf55d {
  type Function = Binding_c4d308fdf55dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0bc26d98bd4aFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::ui::Atk2DAreaMap,
    u32
  ) -> *mut crate::native::component::gui::MapMarkerNodeContainer;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0bc26d98bd4a {
  type Function = Binding_0bc26d98bd4aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5efaad918787Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::Atk2DAreaMap, f32, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5efaad918787 {
  type Function = Binding_5efaad918787Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7536cef6cc97Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::Atk2DAreaMap,
  *mut crate::native::component::gui::AtkComponentMap
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7536cef6cc97 {
  type Function = Binding_7536cef6cc97Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_717844c60cf3Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::Atk2DAreaMap, f32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_717844c60cf3 {
  type Function = Binding_717844c60cf3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fd8b8e760b2fFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::Atk2DAreaMap, f32, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fd8b8e760b2f {
  type Function = Binding_fd8b8e760b2fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2f9a64cb795cFn = unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoModule) -> u64;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2f9a64cb795c {
  type Function = Binding_2f9a64cb795cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5856d2ac940bFn = unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoModule) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5856d2ac940b {
  type Function = Binding_5856d2ac940bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b2e7d13fc609Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoModule, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b2e7d13fc609 {
  type Function = Binding_b2e7d13fc609Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_378bd817ad39Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoModule, u64) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_378bd817ad39 {
  type Function = Binding_378bd817ad39Fn;
}
