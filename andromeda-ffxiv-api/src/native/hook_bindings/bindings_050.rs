//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b0fedd95d5dfFn = unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyLetter) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b0fedd95d5df {
  type Function = Binding_b0fedd95d5dfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_67c0b52865caFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyLetter, u32, i32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_67c0b52865ca {
  type Function = Binding_67c0b52865caFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_adf7c8570981Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::ui::info::InfoProxyLinkshell,
    u32
  ) -> *mut crate::native::client::ui::info::info_proxy_linkshell_members::Entry;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_adf7c8570981 {
  type Function = Binding_adf7c8570981Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5e409dca667dFn = unsafe extern "win64" fn() -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5e409dca667d {
  type Function = Binding_5e409dca667dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d2d46973bc60Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyNoviceNetwork) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d2d46973bc60 {
  type Function = Binding_d2d46973bc60Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d6671dcd9442Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyPageInterface, isize) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d6671dcd9442 {
  type Function = Binding_d6671dcd9442Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a764c50e08d9Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyPartyInvite, u64, u16) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a764c50e08d9 {
  type Function = Binding_a764c50e08d9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ce7aebed5f0fFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyPartyInvite, u64) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ce7aebed5f0f {
  type Function = Binding_ce7aebed5f0fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ba6abaadfd3dFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyPartyInvite, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ba6abaadfd3d {
  type Function = Binding_ba6abaadfd3dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_aed937337e36Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyPartyMember, i32, i32, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_aed937337e36 {
  type Function = Binding_aed937337e36Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c38016b435bbFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyPartyMember) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c38016b435bb {
  type Function = Binding_c38016b435bbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_67c2402a1fddFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyPartyMember) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_67c2402a1fdd {
  type Function = Binding_67c2402a1fddFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_59c4383461d8Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::ListPanel,
  *mut crate::native::client::ui::list_panel_members::ListPanelEntry
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_59c4383461d8 {
  type Function = Binding_59c4383461d8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b43a57266097Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::ListPanel,
  *mut crate::native::component::gui::AtkResNode,
  u16,
  u32,
  u16
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b43a57266097 {
  type Function = Binding_b43a57266097Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8fb575eeb073Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::ListPanel) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8fb575eeb073 {
  type Function = Binding_8fb575eeb073Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_30716933a754Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::ListPanel) -> *mut crate::native::client::ui::ListPanel;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_30716933a754 {
  type Function = Binding_30716933a754Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7a44a9f751feFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::ListPanel, u8) -> *mut crate::native::client::ui::ListPanel;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7a44a9f751fe {
  type Function = Binding_7a44a9f751feFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3aa68c0f92ccFn = unsafe extern "win64" fn(*mut crate::native::client::ui::ListPanel) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3aa68c0f92cc {
  type Function = Binding_3aa68c0f92ccFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d3bfe61a77deFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::LogViewer,
  *mut crate::native::component::gui::LinkData
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d3bfe61a77de {
  type Function = Binding_d3bfe61a77deFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ac9cbdb3deb8Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::AchievementListModule, u16) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ac9cbdb3deb8 {
  type Function = Binding_ac9cbdb3deb8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1db63c4b7d31Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::AchievementListModule, u16) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1db63c4b7d31 {
  type Function = Binding_1db63c4b7d31Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_00c6dd596dd4Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::AchievementListModule) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_00c6dd596dd4 {
  type Function = Binding_00c6dd596dd4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5bff1ffb94e9Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::AchievementListModule, u16) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5bff1ffb94e9 {
  type Function = Binding_5bff1ffb94e9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c24f07cb1e83Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::AchievementListModule) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c24f07cb1e83 {
  type Function = Binding_c24f07cb1e83Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a8c399e76535Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::AcquaintanceModule, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a8c399e76535 {
  type Function = Binding_a8c399e76535Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e340f4e8e237Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::ui::misc::AcquaintanceModule,
    i32
  ) -> *mut crate::native::client::ui::misc::acquaintance_module_members::Acquaintance;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e340f4e8e237 {
  type Function = Binding_e340f4e8e237Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_71c8959d89eaFn = unsafe extern "win64" fn(*mut crate::native::client::ui::misc::AddonConfig) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_71c8959d89ea {
  type Function = Binding_71c8959d89eaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7dbb39db3e7dFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::AddonConfig, u32, u8, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7dbb39db3e7d {
  type Function = Binding_7dbb39db3e7dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_95de1a8a6e06Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::misc::AddonConfig,
  *mut crate::native::client::system::string::Utf8String
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_95de1a8a6e06 {
  type Function = Binding_95de1a8a6e06Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_298ff2a1f792Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::misc::AddonConfig,
  *mut crate::native::client::system::string::Utf8String
) -> *mut crate::native::client::ui::misc::AddonConfigDataSet;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_298ff2a1f792 {
  type Function = Binding_298ff2a1f792Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_418496653888Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::misc::AddonConfig,
  *mut crate::native::client::system::string::Utf8String
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_418496653888 {
  type Function = Binding_418496653888Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e2ce65b7163aFn = unsafe extern "win64" fn(*mut crate::native::client::ui::misc::AddonConfig) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e2ce65b7163a {
  type Function = Binding_e2ce65b7163aFn;
}
