//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_83e4ca342be7Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::TofuUnpackedBoard, *mut i32, *mut u8, i32) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_83e4ca342be7 {
  type Function = Binding_83e4ca342be7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a703afe81c38Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::UiDataModule, u32, *mut u32, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a703afe81c38 {
  type Function = Binding_a703afe81c38Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7bc2af6df3f3Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::misc::ui_data_module_members::MuteList, u64) -> *mut crate::native::client::ui::misc::ui_data_module_members::mute_list_members::MuteListEntry;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7bc2af6df3f3 {
  type Function = Binding_7bc2af6df3f3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cfda4888289aFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::ui_data_module_members::MuteList, u64) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cfda4888289a {
  type Function = Binding_cfda4888289aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9e8eaa84969bFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::UiSavePackModule, u8) -> isize;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9e8eaa84969b {
  type Function = Binding_9e8eaa84969bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ed8eac470028Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ed8eac470028 {
  type Function = Binding_ed8eac470028Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e6b01af5ddbdFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e6b01af5ddbd {
  type Function = Binding_e6b01af5ddbdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f23561b7a527Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f23561b7a527 {
  type Function = Binding_f23561b7a527Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9c8842bceb95Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9c8842bceb95 {
  type Function = Binding_9c8842bceb95Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_474bbd210604Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_474bbd210604 {
  type Function = Binding_474bbd210604Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_184cfccf59adFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_184cfccf59ad {
  type Function = Binding_184cfccf59adFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1e59ff81d778Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent,
  u8,
  *mut u8,
  u16,
  u32
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1e59ff81d778 {
  type Function = Binding_1e59ff81d778Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2e8ebfb9b1f1Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2e8ebfb9b1f1 {
  type Function = Binding_2e8ebfb9b1f1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4eaa2a416effFn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent, u64) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4eaa2a416eff {
  type Function = Binding_4eaa2a416effFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5d15a4f28668Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::misc::user_file_manager_members::UserFileEvent,
  *mut u8,
  u32
) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5d15a4f28668 {
  type Function = Binding_5d15a4f28668Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bf5833f10857Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::misc::XBMNoteModule, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bf5833f10857 {
  type Function = Binding_bf5833f10857Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c9bb690c4352Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::PreviewController,
  *mut crate::native::component::gui::AtkStage
) -> *mut crate::native::client::ui::PreviewController;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c9bb690c4352 {
  type Function = Binding_c9bb690c4352Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_acfe7c98b43dFn = unsafe extern "win64" fn(*mut crate::native::client::ui::PreviewController) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_acfe7c98b43d {
  type Function = Binding_acfe7c98b43dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_01fc62663633Fn = unsafe extern "win64" fn(*mut crate::native::client::ui::PreviewController, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_01fc62663633 {
  type Function = Binding_01fc62663633Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3d5d9dea276aFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::PreviewController,
  *mut crate::native::component::gui::AtkComponentCheckBox,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3d5d9dea276a {
  type Function = Binding_3d5d9dea276aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_191978b4ddccFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::PreviewController,
  *mut crate::native::component::gui::AtkUnitBase,
  i32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_191978b4ddcc {
  type Function = Binding_191978b4ddccFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7f760ce28ec0Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::PreviewController,
  *mut crate::native::component::gui::AtkResNode
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7f760ce28ec0 {
  type Function = Binding_7f760ce28ec0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_27d40fff652fFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::PreviewController,
  *mut crate::native::component::gui::AtkResNode
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_27d40fff652f {
  type Function = Binding_27d40fff652fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6dd8e487dffeFn = unsafe extern "win64" fn(*mut crate::native::client::ui::PreviewController, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6dd8e487dffe {
  type Function = Binding_6dd8e487dffeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ea36b237465cFn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::PreviewController,
  *mut crate::native::client::graphics::kernel::Texture
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ea36b237465c {
  type Function = Binding_ea36b237465cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9333292855a1Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::PreviewController,
  *mut crate::native::component::gui::AtkComponentButton,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9333292855a1 {
  type Function = Binding_9333292855a1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c00b4cafcf55Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::RaptureAtkHistory
) -> *mut crate::native::client::system::string::Utf8String;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c00b4cafcf55 {
  type Function = Binding_c00b4cafcf55Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bec7e325e327Fn = unsafe extern "win64" fn(
  *mut crate::native::client::ui::RaptureAtkHistory
) -> *mut crate::native::client::system::string::Utf8String;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bec7e325e327 {
  type Function = Binding_bec7e325e327Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9d04518659ceFn = unsafe extern "win64" fn(*mut crate::native::client::ui::RaptureAtkHistory) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9d04518659ce {
  type Function = Binding_9d04518659ceFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2c4a844d551cFn = unsafe extern "win64" fn(*mut crate::native::client::ui::RaptureAtkHistory) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2c4a844d551c {
  type Function = Binding_2c4a844d551cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8f66d8d40feaFn = unsafe extern "win64" fn(*mut crate::native::client::ui::RaptureAtkHistory) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8f66d8d40fea {
  type Function = Binding_8f66d8d40feaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a754b88835f6Fn =
  unsafe extern "win64" fn(*mut crate::native::client::ui::rapture_atk_module_members::ItemCache) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a754b88835f6 {
  type Function = Binding_a754b88835f6Fn;
}
