//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ea007788861aFn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::Journal, u16) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ea007788861a {
  type Function = Binding_ea007788861aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_41195842b489Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::ui::LimitBreakController,
  *mut crate::native::client::game::character::Character,
  u8
) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_41195842b489 {
  type Function = Binding_41195842b489Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_91f14694ae35Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::ui::Map,
  u32,
  u32,
  *mut crate::native::client::game::outdoor_territory_members::HousingMapMarkerInfo,
  u16,
  i32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_91f14694ae35 {
  type Function = Binding_91f14694ae35Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f26ca640b6cdFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::ui::MapMarkerData,
  u32,
  *mut crate::native::client::system::string::Utf8String,
  u32,
  f32,
  f32,
  f32,
  f32,
  u16,
  u32,
  u32,
  u32,
  u16,
  i8
) -> *mut crate::native::client::game::ui::MapMarkerData;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f26ca640b6cd {
  type Function = Binding_f26ca640b6cdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e48d9ef8dd3aFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::MarkingController, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e48d9ef8dd3a {
  type Function = Binding_e48d9ef8dd3aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4dd87ca594ddFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::MarkingController) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4dd87ca594dd {
  type Function = Binding_4dd87ca594ddFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_156f8d5c76b9Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::ui::MarkingController,
  u32,
  *mut crate::native::interop::framework::Vector3
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_156f8d5c76b9 {
  type Function = Binding_156f8d5c76b9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7198f767cea9Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::ui::MarkingController,
  *mut crate::native::client::game::ui::MarkerPresetPlacement
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7198f767cea9 {
  type Function = Binding_7198f767cea9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_978815b39bd7Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::MobHunt, u8) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_978815b39bd7 {
  type Function = Binding_978815b39bd7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_44bc6c034728Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::MobHunt, u8, u8) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_44bc6c034728 {
  type Function = Binding_44bc6c034728Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9df1a53bfea0Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::MobHunt, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9df1a53bfea0 {
  type Function = Binding_9df1a53bfea0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0120067e71a0Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::MobHunt, u8) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0120067e71a0 {
  type Function = Binding_0120067e71a0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ee47c492238fFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::ui::MobHunt,
  *mut crate::native::client::game::character::Character
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ee47c492238f {
  type Function = Binding_ee47c492238fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_72f10322c3dcFn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::MobHunt, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_72f10322c3dc {
  type Function = Binding_72f10322c3dcFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ed45cfc4d1d9Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::NpcTrade) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ed45cfc4d1d9 {
  type Function = Binding_ed45cfc4d1d9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_30646f68734eFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::ui::NpcTrade,
  u8
) -> *mut crate::native::client::game::ui::NpcTrade;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_30646f68734e {
  type Function = Binding_30646f68734eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1604959f28f7Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::PlayerState, u8) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1604959f28f7 {
  type Function = Binding_1604959f28f7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0bedf2c3072aFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::PlayerState, u8) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0bedf2c3072a {
  type Function = Binding_0bedf2c3072aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_aadb6e6730a9Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::PlayerState, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_aadb6e6730a9 {
  type Function = Binding_aadb6e6730a9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_96011246f80aFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::PlayerState, u32) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_96011246f80a {
  type Function = Binding_96011246f80aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1f9e4869f25eFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::PlayerState, i32, u8) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1f9e4869f25e {
  type Function = Binding_1f9e4869f25eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7253ab207580Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::PlayerState, i32) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7253ab207580 {
  type Function = Binding_7253ab207580Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2e6b3a000354Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::PlayerState) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2e6b3a000354 {
  type Function = Binding_2e6b3a000354Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ce7a02a852a4Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::PlayerState) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ce7a02a852a4 {
  type Function = Binding_ce7a02a852a4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_df5fb7be0440Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::PlayerState) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_df5fb7be0440 {
  type Function = Binding_df5fb7be0440Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0e57fbccbc2eFn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::PlayerState) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0e57fbccbc2e {
  type Function = Binding_0e57fbccbc2eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_940383b52855Fn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::PlayerState) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_940383b52855 {
  type Function = Binding_940383b52855Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e29f41818dbbFn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::PlayerState) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e29f41818dbb {
  type Function = Binding_e29f41818dbbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0918976cf71eFn = unsafe extern "win64" fn(*mut crate::native::client::game::ui::PlayerState) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0918976cf71e {
  type Function = Binding_0918976cf71eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e98aab9511c9Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::PlayerState, u32) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e98aab9511c9 {
  type Function = Binding_e98aab9511c9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b2bb1526db81Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::PlayerState, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b2bb1526db81 {
  type Function = Binding_b2bb1526db81Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_93914ec7eb60Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::ui::PlayerState, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_93914ec7eb60 {
  type Function = Binding_93914ec7eb60Fn;
}
