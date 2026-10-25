//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_afadb0eed8d4Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::agent::AgentHousingPortal,
  *mut crate::native::component::gui::AtkValue
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_afadb0eed8d4 {
  type Function = Binding_afadb0eed8d4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bb510c4099c5Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::agent::AgentHousingPortal,
  *mut crate::native::component::gui::AtkValue
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bb510c4099c5 {
  type Function = Binding_bb510c4099c5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e4113b09c574Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::agent::AgentHousingPortal,
  *mut crate::native::client::game::network::HousingPortalPacket
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e4113b09c574 {
  type Function = Binding_e4113b09c574Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9aff05b65674Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentHousingPortal, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9aff05b65674 {
  type Function = Binding_9aff05b65674Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1130a52f3f75Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentHousingPortal) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1130a52f3f75 {
  type Function = Binding_1130a52f3f75Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d5599ca38cf0Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::agent::AgentHousingSignboard,
  *mut crate::native::client::game::network::HousingSignboardPacket
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d5599ca38cf0 {
  type Function = Binding_d5599ca38cf0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b2840b21c70fFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentHowTo, *mut core::ffi::c_void, u8, u8) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b2840b21c70f {
  type Function = Binding_b2840b21c70fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5618f9f3fad3Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentHowToNotice, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5618f9f3fad3 {
  type Function = Binding_5618f9f3fad3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f91c9d607d27Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInclusionShop, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f91c9d607d27 {
  type Function = Binding_f91c9d607d27Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cf1ecaa01c47Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInspect, u32, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cf1ecaa01c47 {
  type Function = Binding_cf1ecaa01c47Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2fdee5b38352Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInspect, u32, *mut u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2fdee5b38352 {
  type Function = Binding_2fdee5b38352Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_db94b2578245Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::agent::AgentInterface,
  u8
) -> *mut crate::native::client::ui::agent::AgentInterface;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_db94b2578245 {
  type Function = Binding_db94b2578245Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7a66f52f84fcFn = unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7a66f52f84fc {
  type Function = Binding_7a66f52f84fcFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_10d32a5e951aFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInterface) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_10d32a5e951a {
  type Function = Binding_10d32a5e951aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0c9a9c1605f0Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0c9a9c1605f0 {
  type Function = Binding_0c9a9c1605f0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4e19b6b517bdFn = unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4e19b6b517bd {
  type Function = Binding_4e19b6b517bdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f87a55631ddaFn = unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f87a55631dda {
  type Function = Binding_f87a55631ddaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4eb0e7719b6eFn = unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4eb0e7719b6e {
  type Function = Binding_4eb0e7719b6eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_78999910e2b9Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_78999910e2b9 {
  type Function = Binding_78999910e2b9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2eaaee723136Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2eaaee723136 {
  type Function = Binding_2eaaee723136Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7f5e845110e3Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7f5e845110e3 {
  type Function = Binding_7f5e845110e3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_47971156325dFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInterface, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_47971156325d {
  type Function = Binding_47971156325dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_374cf77926baFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInterface, u8, u16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_374cf77926ba {
  type Function = Binding_374cf77926baFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_483bc17aed59Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_483bc17aed59 {
  type Function = Binding_483bc17aed59Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6a39d826cfcfFn = unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6a39d826cfcf {
  type Function = Binding_6a39d826cfcfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_59213380c500Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInterface, i32, *mut i32, i64) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_59213380c500 {
  type Function = Binding_59213380c500Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8efd28160c46Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentInterface, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8efd28160c46 {
  type Function = Binding_8efd28160c46Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_00e0d44df752Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::agent::agent_inventory_context_members::InventoryContextEvent
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_00e0d44df752 {
  type Function = Binding_00e0d44df752Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e53be4d12beeFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentItemComp, u16, u32, u8, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e53be4d12bee {
  type Function = Binding_e53be4d12beeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fbd140dc9d35Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::agent::AgentItemDetail,
  *mut *mut crate::native::client::game::InventoryItem,
  *mut crate::native::client::game::InventoryType,
  *mut i16,
  u32,
  u32,
  *mut crate::native::client::game::InventoryItem
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fbd140dc9d35 {
  type Function = Binding_fbd140dc9d35Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f889181aca6aFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::agent::AgentItemInspection,
  i32,
  *mut crate::native::client::game::InventoryItem
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f889181aca6a {
  type Function = Binding_f889181aca6aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c47078dd2cefFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::agent::AgentLobby, u8, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c47078dd2cef {
  type Function = Binding_c47078dd2cefFn;
}
