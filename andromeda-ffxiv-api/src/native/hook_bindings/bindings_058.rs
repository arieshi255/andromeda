//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_148a41839985Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::ui::rapture_atk_module_members::ItemCache,
    u8
  ) -> *mut crate::native::client::ui::rapture_atk_module_members::ItemCache;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_148a41839985 {
  type Function = Binding_148a41839985Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5431f7b5c471Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::rapture_atk_module_members::ItemCache,
  *mut crate::native::client::game::InventoryItem
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5431f7b5c471 {
  type Function = Binding_5431f7b5c471Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b49e47b46599Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::rapture_atk_module_members::ItemCache,
  u32,
  *mut core::ffi::c_void,
  u32,
  *mut core::ffi::c_void
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b49e47b46599 {
  type Function = Binding_b49e47b46599Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_426b8f3bdbb9Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::RaptureAtkUnitManager,
  u32
) -> *mut crate::native::component::gui::AtkUnitBase;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_426b8f3bdbb9 {
  type Function = Binding_426b8f3bdbb9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_702cd41e83aaFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::shell::RaptureShellModule) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_702cd41e83aa {
  type Function = Binding_702cd41e83aaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bdda169ff19eFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::shell::RaptureShellModule,
  i32,
  u32,
  *mut crate::native::client::system::string::Utf8String,
  u8
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bdda169ff19e {
  type Function = Binding_bdda169ff19eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_66ea42f1e389Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::shell::RaptureShellModule,
  *mut crate::native::client::ui::misc::rapture_macro_module_members::Macro
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_66ea42f1e389 {
  type Function = Binding_66ea42f1e389Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_96d408f2cd9cFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::shell::RaptureShellModule) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_96d408f2cd9c {
  type Function = Binding_96d408f2cd9cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_810de1c75001Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::shell::RaptureShellModule,
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String,
  u16,
  u64,
  u64,
  u16,
  u8
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_810de1c75001 {
  type Function = Binding_810de1c75001Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d8cce7b14435Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::shell::RaptureShellModule,
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String,
  u16,
  u64,
  u64,
  u16
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d8cce7b14435 {
  type Function = Binding_d8cce7b14435Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cfd3990a85feFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::shell::RaptureShellModule,
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String,
  u16,
  u64,
  u64,
  u16,
  u8
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cfd3990a85fe {
  type Function = Binding_cfd3990a85feFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3f160c508d2fFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::shell::RaptureShellModule,
  *mut crate::native::client::ui::misc::rapture_macro_module_members::Macro,
  *mut core::ffi::c_void
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3f160c508d2f {
  type Function = Binding_3f160c508d2fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7b173f432135Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::TabController
) -> *mut crate::native::component::gui::AtkComponentButton;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7b173f432135 {
  type Function = Binding_7b173f432135Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4d25a9316458Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::TabController
) -> *mut crate::native::component::gui::AtkComponentButton;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4d25a9316458 {
  type Function = Binding_4d25a9316458Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_afc6ec12b189Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::TabController) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_afc6ec12b189 {
  type Function = Binding_afc6ec12b189Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_357f702019a2Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::TabController,
  Option<unsafe extern "win64" fn(i32, *mut crate::native::component::gui::AtkUnitBase) -> ()>,
  *mut crate::native::component::gui::AtkUnitBase
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_357f702019a2 {
  type Function = Binding_357f702019a2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d57a274bf7baFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::TabController,
  *mut crate::native::component::gui::AtkUnitBase
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d57a274bf7ba {
  type Function = Binding_d57a274bf7baFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7c7e6d5805f3Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::TabController, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7c7e6d5805f3 {
  type Function = Binding_7c7e6d5805f3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fbe5f9d266b8Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::TabController, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fbe5f9d266b8 {
  type Function = Binding_fbe5f9d266b8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c3bccc407f94Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::TabController, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c3bccc407f94 {
  type Function = Binding_c3bccc407f94Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_995e60a729ffFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::TabController,
  *mut crate::native::client::ui::tab_controller_members::NodeInfoContainer
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_995e60a729ff {
  type Function = Binding_995e60a729ffFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c3d74895ed04Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::TabController) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c3d74895ed04 {
  type Function = Binding_c3d74895ed04Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_26066375e383Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::UIClipboard) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_26066375e383 {
  type Function = Binding_26066375e383Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1f3a3aface02Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::UIClipboard, isize, isize) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1f3a3aface02 {
  type Function = Binding_1f3a3aface02Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f78e30ea9743Fn = unsafe extern "win64" fn(u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f78e30ea9743 {
  type Function = Binding_f78e30ea9743Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2dcb0104454bFn = unsafe extern "win64" fn() -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2dcb0104454b {
  type Function = Binding_2dcb0104454bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4bf8f21a725fFn = unsafe extern "win64" fn(u32, i32) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4bf8f21a725f {
  type Function = Binding_4bf8f21a725fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_61128154ec65Fn = unsafe extern "win64" fn(u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_61128154ec65 {
  type Function = Binding_61128154ec65Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e3b3a906bda5Fn = unsafe extern "win64" fn(
  u32,
  *mut *mut crate::native::client::sound::SoundData,
  *mut *mut crate::native::client::sound::SoundData,
  u8
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e3b3a906bda5 {
  type Function = Binding_e3b3a906bda5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1f17aeaad5c4Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::UIInputData) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1f17aeaad5c4 {
  type Function = Binding_1f17aeaad5c4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ccaad929aa3dFn = unsafe extern "win64" fn(*mut crate::native::client::ui::UIInputData) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ccaad929aa3d {
  type Function = Binding_ccaad929aa3dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2a804fe0f02cFn = unsafe extern "win64" fn(*mut crate::native::client::ui::UIInputModule, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2a804fe0f02c {
  type Function = Binding_2a804fe0f02cFn;
}
