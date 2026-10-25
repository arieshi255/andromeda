//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_807b6ce258b5Fn = unsafe extern "win64" fn(u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_807b6ce258b5 {
  type Function = Binding_807b6ce258b5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6ed15d501962Fn = unsafe extern "win64" fn(*mut crate::native::client::game::HousingManager) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6ed15d501962 {
  type Function = Binding_6ed15d501962Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_dd41dac88980Fn = unsafe extern "win64" fn(u16, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_dd41dac88980 {
  type Function = Binding_dd41dac88980Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_32eab424a136Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::HousingTemporaryObject, u8, u16, u8, u8, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_32eab424a136 {
  type Function = Binding_32eab424a136Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_de508c969b2eFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::HousingTerritory,
  u8
) -> *mut crate::native::client::game::HousingTerritory;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_de508c969b2e {
  type Function = Binding_de508c969b2eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5dbd412d55c0Fn = unsafe extern "win64" fn(*mut crate::native::client::game::HousingTerritory) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5dbd412d55c0 {
  type Function = Binding_5dbd412d55c0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_aa99030a6a49Fn = unsafe extern "win64" fn(*mut crate::native::client::game::HousingTerritory) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_aa99030a6a49 {
  type Function = Binding_aa99030a6a49Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bd7600155097Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::instance_content::ContentDirector, u32, u16, u16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bd7600155097 {
  type Function = Binding_bd7600155097Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8ea48129d412Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::instance_content::ContentDirector) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8ea48129d412 {
  type Function = Binding_8ea48129d412Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_122b3eabcdddFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::instance_content::ContentDirector) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_122b3eabcddd {
  type Function = Binding_122b3eabcdddFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1e5691c93e2fFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::instance_content::ContentDirector,
  u32
) -> *mut crate::native::client::system::string::Utf8String;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1e5691c93e2f {
  type Function = Binding_1e5691c93e2fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f3ea41f926f2Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::instance_content::ContentDirector) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f3ea41f926f2 {
  type Function = Binding_f3ea41f926f2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a2ef85fb9798Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::instance_content::ContentDirector,
  u32,
  u32
) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a2ef85fb9798 {
  type Function = Binding_a2ef85fb9798Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_15ebbca9bf56Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::instance_content::ContentDirector, u32, u16) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_15ebbca9bf56 {
  type Function = Binding_15ebbca9bf56Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a2bfbb712005Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::instance_content::ContentDirector,
  u32,
  u32,
  u32,
  u32,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a2bfbb712005 {
  type Function = Binding_a2bfbb712005Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4742bd4c39f6Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::instance_content::ContentDirector, u32, *mut u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4742bd4c39f6 {
  type Function = Binding_4742bd4c39f6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_90ae3081fa79Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::instance_content::DynamicEvent) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_90ae3081fa79 {
  type Function = Binding_90ae3081fa79Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_47ec08720c80Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::game::instance_content::DynamicEventContainer
  ) -> *mut crate::native::client::game::instance_content::DynamicEvent;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_47ec08720c80 {
  type Function = Binding_47ec08720c80Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2f64c106bb6bFn =
  unsafe extern "win64" fn() -> *mut crate::native::client::game::instance_content::DynamicEventContainer;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2f64c106bb6b {
  type Function = Binding_2f64c106bb6bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_10d3c299c625Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::instance_content::InstanceContentCrucibleOfTheUnbroken,
  u32,
  i32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_10d3c299c625 {
  type Function = Binding_10d3c299c625Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c60490b8a060Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::instance_content::InstanceContentDeepDungeon, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c60490b8a060 {
  type Function = Binding_c60490b8a060Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e949d46248fcFn =
  unsafe extern "win64" fn(*mut crate::native::client::game::instance_content::InstanceContentDeepDungeon, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e949d46248fc {
  type Function = Binding_e949d46248fcFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_03ad6ba89b79Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::instance_content::InstanceContentDirector,
  u32,
  *mut u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_03ad6ba89b79 {
  type Function = Binding_03ad6ba89b79Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4db2a0b369c0Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::instance_content::InstanceContentDirector,
  u32,
  u32,
  u32,
  u32,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4db2a0b369c0 {
  type Function = Binding_4db2a0b369c0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_51ce90207f4cFn =
  unsafe extern "win64" fn() -> *mut crate::native::client::game::instance_content::PublicContentBozja;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_51ce90207f4c {
  type Function = Binding_51ce90207f4cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_eab8bfcce2b9Fn =
  unsafe extern "win64" fn() -> *mut crate::native::client::game::instance_content::BozjaState;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_eab8bfcce2b9 {
  type Function = Binding_eab8bfcce2b9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_453a5540d964Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::instance_content::PublicContentBozja, u32, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_453a5540d964 {
  type Function = Binding_453a5540d964Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8693458e6ef3Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::instance_content::PublicContentDirector,
  u32,
  *mut u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8693458e6ef3 {
  type Function = Binding_8693458e6ef3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_418578f4e239Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::instance_content::PublicContentDirector,
  u32,
  u32,
  u32,
  u32,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_418578f4e239 {
  type Function = Binding_418578f4e239Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f662583ee74aFn = unsafe extern "win64" fn(u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f662583ee74a {
  type Function = Binding_f662583ee74aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b790fa57c48fFn =
  unsafe extern "win64" fn() -> *mut crate::native::client::game::instance_content::PublicContentOccultCrescent;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b790fa57c48f {
  type Function = Binding_b790fa57c48fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_030003182b0aFn =
  unsafe extern "win64" fn() -> *mut crate::native::client::game::instance_content::OccultCrescentMKDData;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_030003182b0a {
  type Function = Binding_030003182b0aFn;
}
