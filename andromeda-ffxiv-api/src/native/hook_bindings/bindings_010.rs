//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_406c41801e11Fn =
  unsafe extern "win64" fn() -> *mut crate::native::client::game::instance_content::OccultCrescentState;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_406c41801e11 {
  type Function = Binding_406c41801e11Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3742f58bb3d1Fn =
  unsafe extern "win64" fn(*mut crate::native::client::game::character::Character) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3742f58bb3d1 {
  type Function = Binding_3742f58bb3d1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8459a95d9e52Fn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryContainer) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8459a95d9e52 {
  type Function = Binding_8459a95d9e52Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8e2fe0f74ca5Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::InventoryContainer,
  u8
) -> *mut crate::native::client::game::InventoryContainer;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8e2fe0f74ca5 {
  type Function = Binding_8e2fe0f74ca5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_097db3520583Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::InventoryContainer,
  i32
) -> *mut crate::native::client::game::InventoryItem;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_097db3520583 {
  type Function = Binding_097db3520583Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_dcccc5a3cdcdFn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryContainer) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_dcccc5a3cdcd {
  type Function = Binding_dcccc5a3cdcdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1f0bcd196bfcFn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1f0bcd196bfc {
  type Function = Binding_1f0bcd196bfcFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cfd1b20d1dacFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::InventoryItem,
  *mut crate::native::client::game::InventoryItem
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cfd1b20d1dac {
  type Function = Binding_cfd1b20d1dacFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_327715ec5028Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::InventoryItem
) -> *mut crate::native::client::game::InventoryItem;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_327715ec5028 {
  type Function = Binding_327715ec5028Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_419c87541eb1Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::InventoryItem,
  u8
) -> *mut crate::native::client::game::InventoryItem;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_419c87541eb1 {
  type Function = Binding_419c87541eb1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_176d09132ea9Fn = unsafe extern "win64" fn(
  *mut crate::native::client::game::InventoryItem,
  *mut crate::native::client::game::InventoryItem
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_176d09132ea9 {
  type Function = Binding_176d09132ea9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a5d97fffbcb7Fn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a5d97fffbcb7 {
  type Function = Binding_a5d97fffbcb7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7b633b47eab0Fn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7b633b47eab0 {
  type Function = Binding_7b633b47eab0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cc66ab9759e7Fn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cc66ab9759e7 {
  type Function = Binding_cc66ab9759e7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_aba4361eb1cbFn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_aba4361eb1cb {
  type Function = Binding_aba4361eb1cbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_271a2aa34aa0Fn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem) -> u64;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_271a2aa34aa0 {
  type Function = Binding_271a2aa34aa0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5936e88690f0Fn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5936e88690f0 {
  type Function = Binding_5936e88690f0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f905a6869a5bFn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f905a6869a5b {
  type Function = Binding_f905a6869a5bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_077d0f31343dFn = unsafe extern "win64" fn(
  *mut crate::native::client::game::InventoryItem
) -> *mut crate::native::client::game::InventoryItem;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_077d0f31343d {
  type Function = Binding_077d0f31343dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4752385cecd7Fn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4752385cecd7 {
  type Function = Binding_4752385cecd7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7828c236f9b3Fn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7828c236f9b3 {
  type Function = Binding_7828c236f9b3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f7ce2924923cFn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem, u8) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f7ce2924923c {
  type Function = Binding_f7ce2924923cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f1b346c4bdccFn = unsafe extern "win64" fn(u32, *mut core::ffi::c_void) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f1b346c4bdcc {
  type Function = Binding_f1b346c4bdccFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b8e4222f1410Fn =
  unsafe extern "win64" fn(u32, *mut crate::native::client::game::InventoryItem, u8, u8, u8, u8) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b8e4222f1410 {
  type Function = Binding_b8e4222f1410Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d2f2a2827261Fn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d2f2a2827261 {
  type Function = Binding_d2f2a2827261Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0e7ca221f821Fn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0e7ca221f821 {
  type Function = Binding_0e7ca221f821Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_34749be768cbFn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_34749be768cb {
  type Function = Binding_34749be768cbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_04a65832ffe6Fn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem, i32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_04a65832ffe6 {
  type Function = Binding_04a65832ffe6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e00efb76583dFn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e00efb76583d {
  type Function = Binding_e00efb76583dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_71115de5e07bFn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_71115de5e07b {
  type Function = Binding_71115de5e07bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9957548a4edfFn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9957548a4edf {
  type Function = Binding_9957548a4edfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9d5e1ca717c9Fn = unsafe extern "win64" fn(*mut crate::native::client::game::InventoryItem, u16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9d5e1ca717c9 {
  type Function = Binding_9d5e1ca717c9Fn;
}
