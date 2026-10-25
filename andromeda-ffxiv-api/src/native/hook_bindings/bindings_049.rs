//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_35f7f84f3b03Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::info::InfoProxyBlacklist,
  *mut crate::native::client::ui::info::info_proxy_blacklist_members::BlockResult,
  u64,
  u64
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_35f7f84f3b03 {
  type Function = Binding_35f7f84f3b03Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cd43093873cbFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyCommonList) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cd43093873cb {
  type Function = Binding_cd43093873cbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_111247739f1aFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyCommonList) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_111247739f1a {
  type Function = Binding_111247739f1aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_aa5afd7d837aFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyCommonList, u32) -> u64;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_aa5afd7d837a {
  type Function = Binding_aa5afd7d837aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_335901dd15baFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::ui::info::InfoProxyCommonList,
    u32
  ) -> *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterData;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_335901dd15ba {
  type Function = Binding_335901dd15baFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ae95fddf2c14Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::ui::info::InfoProxyCommonList,
    u64,
    u32,
    u8
  ) -> *mut crate::native::client::ui::info::info_proxy_common_list_members::CharacterData;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ae95fddf2c14 {
  type Function = Binding_ae95fddf2c14Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_103725979fd2Fn = unsafe extern "win64" fn(u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_103725979fd2 {
  type Function = Binding_103725979fd2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_54327f0c43e1Fn =
  unsafe extern "win64" fn(u32, i32) -> *mut crate::native::client::ui::info::CrossRealmMember;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_54327f0c43e1 {
  type Function = Binding_54327f0c43e1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_769bdea8fe47Fn = unsafe extern "win64" fn(i32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_769bdea8fe47 {
  type Function = Binding_769bdea8fe47Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d998f3c99179Fn =
  unsafe extern "win64" fn(u64) -> *mut crate::native::client::ui::info::CrossRealmMember;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d998f3c99179 {
  type Function = Binding_d998f3c99179Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_116e945e6c1dFn =
  unsafe extern "win64" fn(u32) -> *mut crate::native::client::ui::info::CrossRealmMember;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_116e945e6c1d {
  type Function = Binding_116e945e6c1dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_50f9c676df7aFn = unsafe extern "win64" fn() -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_50f9c676df7a {
  type Function = Binding_50f9c676df7aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9e1d008e788dFn = unsafe extern "win64" fn() -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9e1d008e788d {
  type Function = Binding_9e1d008e788dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_66dbdc9d889fFn = unsafe extern "win64" fn(u64) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_66dbdc9d889f {
  type Function = Binding_66dbdc9d889fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7978c74c5472Fn = unsafe extern "win64" fn() -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7978c74c5472 {
  type Function = Binding_7978c74c5472Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2c332682db06Fn = unsafe extern "win64" fn() -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2c332682db06 {
  type Function = Binding_2c332682db06Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1ab2dc6391f8Fn = unsafe extern "win64" fn() -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1ab2dc6391f8 {
  type Function = Binding_1ab2dc6391f8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e61db01e25aeFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyCrossRealm, *mut core::ffi::c_void) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e61db01e25ae {
  type Function = Binding_e61db01e25aeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7a2cddd6a3deFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::info::InfoProxyCrossWorldLinkshell,
  u32
) -> *mut crate::native::client::system::string::Utf8String;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7a2cddd6a3de {
  type Function = Binding_7a2cddd6a3deFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7c5ee3ce14c0Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyDetail) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7c5ee3ce14c0 {
  type Function = Binding_7c5ee3ce14c0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_393f9c539523Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyDetail, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_393f9c539523 {
  type Function = Binding_393f9c539523Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e6e84cee59bfFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::info::InfoProxyDetail,
  *mut crate::native::client::ui::info::info_proxy_detail_members::DetailUpdateData
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e6e84cee59bf {
  type Function = Binding_e6e84cee59bfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_99311c619e07Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyDetail, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_99311c619e07 {
  type Function = Binding_99311c619e07Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bea0d1331b2fFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyDetail, u64) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bea0d1331b2f {
  type Function = Binding_bea0d1331b2fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4e8d681ad991Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyFreeCompany, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4e8d681ad991 {
  type Function = Binding_4e8d681ad991Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a7ed272c2959Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyInterface, isize, u32) -> isize;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a7ed272c2959 {
  type Function = Binding_a7ed272c2959Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_584c8557de3aFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_584c8557de3a {
  type Function = Binding_584c8557de3aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_63466b1230baFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_63466b1230ba {
  type Function = Binding_63466b1230baFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b80433b32656Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyInterface) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b80433b32656 {
  type Function = Binding_b80433b32656Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b5942c56e51eFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::info::InfoProxyInterface,
  *mut crate::native::client::game::network::ZoneInitPacket
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b5942c56e51e {
  type Function = Binding_b5942c56e51eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b78ef8fffba5Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b78ef8fffba5 {
  type Function = Binding_b78ef8fffba5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e8699af14b2eFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::info::InfoProxyLetter, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e8699af14b2e {
  type Function = Binding_e8699af14b2eFn;
}
