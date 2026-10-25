//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e03dd97d543dFn = unsafe extern "win64" fn(*mut crate::native::client::game::GameMain) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e03dd97d543d {
  type Function = Binding_e03dd97d543dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7cecc6520a1fFn = unsafe extern "win64" fn() -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7cecc6520a1f {
  type Function = Binding_7cecc6520a1fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_85e22d844c51Fn = unsafe extern "win64" fn() -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_85e22d844c51 {
  type Function = Binding_85e22d844c51Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8fac6c78e6cbFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::gauge::JobGauge,
  u8
) -> *mut crate::native::client::game::gauge::JobGauge;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8fac6c78e6cb {
  type Function = Binding_8fac6c78e6cbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c18cdf8196c5Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::GcArmyManager,
  u32
) -> *mut crate::native::client::game::GcArmyMember;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c18cdf8196c5 {
  type Function = Binding_c18cdf8196c5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b6b9a62f5f95Fn = unsafe extern "win64" fn(*mut crate::native::client::game::GcArmyManager) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b6b9a62f5f95 {
  type Function = Binding_b6b9a62f5f95Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_330faadbd84eFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::group::group_manager_members::Group,
  i32,
  i32
) -> *mut crate::native::client::game::group::PartyMember;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_330faadbd84e {
  type Function = Binding_330faadbd84eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e82dbf6fc9b6Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::group::group_manager_members::Group,
  i32
) -> *mut crate::native::client::game::group::PartyMember;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e82dbf6fc9b6 {
  type Function = Binding_e82dbf6fc9b6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_50dc4cd91ebbFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::group::group_manager_members::Group,
  u64
) -> *mut crate::native::client::game::group::PartyMember;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_50dc4cd91ebb {
  type Function = Binding_50dc4cd91ebbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7fc66f407d96Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::group::group_manager_members::Group,
  u32
) -> *mut crate::native::client::game::group::PartyMember;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7fc66f407d96 {
  type Function = Binding_7fc66f407d96Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d5360875ab5cFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::group::group_manager_members::Group,
  i32
) -> *mut crate::native::client::game::group::PartyMember;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d5360875ab5c {
  type Function = Binding_d5360875ab5cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2ada00a4444cFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::group::group_manager_members::Group, *mut u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2ada00a4444c {
  type Function = Binding_2ada00a4444cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_80a1a85d3f15Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::group::group_manager_members::Group, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_80a1a85d3f15 {
  type Function = Binding_80a1a85d3f15Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_66e5883a48adFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::group::group_manager_members::Group, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_66e5883a48ad {
  type Function = Binding_66e5883a48adFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_34c092366b4dFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::group::group_manager_members::Group, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_34c092366b4d {
  type Function = Binding_34c092366b4dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_971f8c4e9214Fn = unsafe extern "win64" fn(u8, i16) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_971f8c4e9214 {
  type Function = Binding_971f8c4e9214Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4cf1fdff9f36Fn = unsafe extern "win64" fn(u8, u8, i16, *mut u32, *mut u32) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4cf1fdff9f36 {
  type Function = Binding_4cf1fdff9f36Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b73464920ddcFn = unsafe extern "win64" fn(*mut crate::native::client::game::HousingManager) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b73464920ddc {
  type Function = Binding_b73464920ddcFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4386ab767798Fn = unsafe extern "win64" fn(*mut crate::native::client::game::HousingManager) -> i8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4386ab767798 {
  type Function = Binding_4386ab767798Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c638d0408332Fn = unsafe extern "win64" fn(*mut crate::native::client::game::HousingManager) -> i16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c638d0408332 {
  type Function = Binding_c638d0408332Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_779eaa2985daFn = unsafe extern "win64" fn(*mut crate::native::client::game::HousingManager) -> i8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_779eaa2985da {
  type Function = Binding_779eaa2985daFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d003eba9d1c9Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::HousingManager
)
  -> *mut crate::native::client::game::HousingFurnitureManager;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d003eba9d1c9 {
  type Function = Binding_d003eba9d1c9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b3e56254b648Fn = unsafe extern "win64" fn(*mut crate::native::client::game::HousingManager) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b3e56254b648 {
  type Function = Binding_b3e56254b648Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_15b1cebd3f31Fn = unsafe extern "win64" fn() -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_15b1cebd3f31 {
  type Function = Binding_15b1cebd3f31Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a9c3567c014aFn = unsafe extern "win64" fn(u8, i16) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a9c3567c014a {
  type Function = Binding_a9c3567c014aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cf24715106c2Fn = unsafe extern "win64" fn(u8, u8) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cf24715106c2 {
  type Function = Binding_cf24715106c2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2c54687781fdFn = unsafe extern "win64" fn(u8, u8, i16) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2c54687781fd {
  type Function = Binding_2c54687781fdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_35bd93e2d0d3Fn = unsafe extern "win64" fn(*mut crate::native::client::game::HousingManager) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_35bd93e2d0d3 {
  type Function = Binding_35bd93e2d0d3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b97cfac2dfeaFn = unsafe extern "win64" fn(*mut crate::native::client::game::HousingManager) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b97cfac2dfea {
  type Function = Binding_b97cfac2dfeaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7aa0d7d4cb04Fn = unsafe extern "win64" fn(*mut crate::native::client::game::HousingManager) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7aa0d7d4cb04 {
  type Function = Binding_7aa0d7d4cb04Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1de08e0c3ae8Fn = unsafe extern "win64" fn(*mut crate::native::client::game::HousingManager) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1de08e0c3ae8 {
  type Function = Binding_1de08e0c3ae8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f357687e46a8Fn = unsafe extern "win64" fn(u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f357687e46a8 {
  type Function = Binding_f357687e46a8Fn;
}
