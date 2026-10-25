//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f180f6866b41Fn = unsafe extern "win64" fn(
  *mut crate::native::component::exd::ExdModule,
  u32
) -> *mut crate::native::common::component::excel::ExcelSheet;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f180f6866b41 {
  type Function = Binding_f180f6866b41Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_27550d53380fFn =
  unsafe extern "win64" fn(*mut crate::native::component::exd::ExdModule, u32, u32, u32, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_27550d53380f {
  type Function = Binding_27550d53380fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_423523063359Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkArrayDataHolder,
  i32
) -> *mut crate::native::component::gui::ExtendArrayData;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_423523063359 {
  type Function = Binding_423523063359Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a06392f2ad5cFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkArrayDataHolder,
  i32
) -> *mut crate::native::component::gui::NumberArrayData;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a06392f2ad5c {
  type Function = Binding_a06392f2ad5cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3c9bc44e0f32Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkArrayDataHolder,
  i32
) -> *mut crate::native::component::gui::StringArrayData;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3c9bc44e0f32 {
  type Function = Binding_3c9bc44e0f32Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3cfc4355b19fFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentBase, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3cfc4355b19f {
  type Function = Binding_3cfc4355b19fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f36b268a2e25Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentBase,
  *mut crate::native::component::gui::AtkComponentBase
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f36b268a2e25 {
  type Function = Binding_f36b268a2e25Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6929a55d0ff8Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentBase
) -> *mut crate::native::component::gui::AtkComponentBase;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6929a55d0ff8 {
  type Function = Binding_6929a55d0ff8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d3f710c38caeFn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentBase) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d3f710c38cae {
  type Function = Binding_d3f710c38caeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_49816d0043abFn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentBase) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_49816d0043ab {
  type Function = Binding_49816d0043abFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d2ed1a38a76bFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentBase
) -> *mut crate::native::component::gui::AtkResNode;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d2ed1a38a76b {
  type Function = Binding_d2ed1a38a76bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ca0d91d6915dFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentBase,
  i16,
  i16
) -> *mut crate::native::component::gui::AtkResNode;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ca0d91d6915d {
  type Function = Binding_ca0d91d6915dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4801b5e0119aFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentBase,
  u32
) -> *mut crate::native::component::gui::AtkComponentBase;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4801b5e0119a {
  type Function = Binding_4801b5e0119aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_df9d22e08375Fn =
  unsafe extern "win64" fn(
    *mut crate::native::component::gui::AtkComponentBase,
    u32
  ) -> *mut crate::native::component::gui::AtkComponentListItemRenderer;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_df9d22e08375 {
  type Function = Binding_df9d22e08375Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2e12bbd6c1a7Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentBase
) -> *mut crate::native::component::gui::AtkResNode;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2e12bbd6c1a7 {
  type Function = Binding_2e12bbd6c1a7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_03e8c34631cbFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentBase,
  u32
) -> *mut crate::native::component::gui::AtkImageNode;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_03e8c34631cb {
  type Function = Binding_03e8c34631cbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1753cc98be42Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentBase,
  u32
) -> *mut crate::native::component::gui::AtkResNode;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1753cc98be42 {
  type Function = Binding_1753cc98be42Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3cac3e8251feFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentBase,
  u32
) -> *mut crate::native::component::gui::AtkTextNode;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3cac3e8251fe {
  type Function = Binding_3cac3e8251feFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d107142701bdFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentBase,
  u32
) -> *mut crate::native::component::gui::AtkUldAsset;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d107142701bd {
  type Function = Binding_d107142701bdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_02d105579bc3Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentBase) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_02d105579bc3 {
  type Function = Binding_02d105579bc3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_378485d51797Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentBase, *mut core::ffi::c_void) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_378485d51797 {
  type Function = Binding_378485d51797Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0fd640e19dafFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentBase,
  *mut crate::native::component::gui::AtkResNode
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0fd640e19daf {
  type Function = Binding_0fd640e19dafFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_06a637d6ff58Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentBase) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_06a637d6ff58 {
  type Function = Binding_06a637d6ff58Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8478d9cd0874Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentBase, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8478d9cd0874 {
  type Function = Binding_8478d9cd0874Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cbe2654fe651Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentBase, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cbe2654fe651 {
  type Function = Binding_cbe2654fe651Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1c905937d852Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentBase) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1c905937d852 {
  type Function = Binding_1c905937d852Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d629bfaeef71Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentBase, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d629bfaeef71 {
  type Function = Binding_d629bfaeef71Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_dbbf27c4960cFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentButton
) -> *mut crate::native::component::gui::AtkComponentButton;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_dbbf27c4960c {
  type Function = Binding_dbbf27c4960cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b3596d757946Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentButton, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b3596d757946 {
  type Function = Binding_b3596d757946Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1d2278c51496Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentDragDrop,
  *mut crate::native::component::gui::atk_event_data_members::AtkMouseData
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1d2278c51496 {
  type Function = Binding_1d2278c51496Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_303763dab2c0Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkComponentDragDrop
) -> *mut crate::native::component::gui::AtkComponentDragDrop;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_303763dab2c0 {
  type Function = Binding_303763dab2c0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_80127e0248ecFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkComponentDragDrop) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_80127e0248ec {
  type Function = Binding_80127e0248ecFn;
}
