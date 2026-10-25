//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c46d4df553b3Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkImageNode, u32, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c46d4df553b3 {
  type Function = Binding_c46d4df553b3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_17a31949fcd4Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkImageNode) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_17a31949fcd4 {
  type Function = Binding_17a31949fcd4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a3941c042ed9Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkInputManager,
  *mut crate::native::client::ui::RaptureAtkUnitManager,
  *mut crate::native::component::gui::atk_input_manager_members::FocusEntry,
  *mut crate::native::component::gui::atk_event_dispatcher_members::Event
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a3941c042ed9 {
  type Function = Binding_a3941c042ed9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_78c3f3a5f6feFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkInputManager,
  *mut crate::native::component::gui::AtkUnitManager,
  *mut crate::native::component::gui::AtkCollisionManager
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_78c3f3a5f6fe {
  type Function = Binding_78c3f3a5f6feFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d218e08f0bdeFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkInputManager,
  *mut crate::native::component::gui::AtkResNode,
  *mut crate::native::component::gui::AtkUnitBase,
  i32
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d218e08f0bde {
  type Function = Binding_d218e08f0bdeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_445cde7d4947Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkManagedInterface
) -> *mut crate::native::component::gui::AtkUnitBase;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_445cde7d4947 {
  type Function = Binding_445cde7d4947Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_dd02d60008f3Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkManagedInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_dd02d60008f3 {
  type Function = Binding_dd02d60008f3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1243c5d1f4eaFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkManagedInterface,
  i32,
  *mut core::ffi::c_void,
  *mut crate::native::component::gui::AtkResNode
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1243c5d1f4ea {
  type Function = Binding_1243c5d1f4eaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_74e34cb1cde8Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkModule,
  *mut crate::native::component::gui::AtkValue,
  *mut crate::native::component::gui::AtkValue,
  u32
) -> *mut crate::native::component::gui::AtkValue;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_74e34cb1cde8 {
  type Function = Binding_74e34cb1cde8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f873051ad85aFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkModule,
  *mut crate::native::client::ui::UIInputData,
  u8
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f873051ad85a {
  type Function = Binding_f873051ad85aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_01e3b0cfdfe6Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkModule, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_01e3b0cfdfe6 {
  type Function = Binding_01e3b0cfdfe6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e688e87390e1Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkModule) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e688e87390e1 {
  type Function = Binding_e688e87390e1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6e17ecfe70a5Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkModule, u32, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6e17ecfe70a5 {
  type Function = Binding_6e17ecfe70a5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0675bd500ca0Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkModule, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0675bd500ca0 {
  type Function = Binding_0675bd500ca0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b0b2b16ba211Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkModuleEvent,
  *mut crate::native::component::gui::AtkValue,
  u32,
  *mut crate::native::component::gui::AtkValue,
  u32
) -> *mut crate::native::component::gui::AtkValue;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b0b2b16ba211 {
  type Function = Binding_b0b2b16ba211Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ddb6b8b77bf0Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface,
  *mut crate::native::component::gui::AtkValue,
  *mut crate::native::component::gui::AtkValue,
  u32,
  u64
) -> *mut crate::native::component::gui::AtkValue;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ddb6b8b77bf0 {
  type Function = Binding_ddb6b8b77bf0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f4558cc479a0Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface,
  *mut crate::native::component::gui::AtkValue,
  *mut crate::native::component::gui::AtkValue,
  u32,
  u64
) -> *mut crate::native::component::gui::AtkValue;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f4558cc479a0 {
  type Function = Binding_f4558cc479a0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_02ee569aa067Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkModuleInterface, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_02ee569aa067 {
  type Function = Binding_02ee569aa067Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9192008e061aFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkModuleInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9192008e061a {
  type Function = Binding_9192008e061aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_490b68ac53f7Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkModuleInterface, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_490b68ac53f7 {
  type Function = Binding_490b68ac53f7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_19fce569bba2Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkModuleInterface, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_19fce569bba2 {
  type Function = Binding_19fce569bba2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2293a4a2ea90Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkModuleInterface, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2293a4a2ea90 {
  type Function = Binding_2293a4a2ea90Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e73b1d61b93bFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkModuleInterface,
  u8
) -> *mut crate::native::component::gui::AtkModuleInterface;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e73b1d61b93b {
  type Function = Binding_e73b1d61b93bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_06a7ae334cccFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkModuleInterface, u32, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_06a7ae334ccc {
  type Function = Binding_06a7ae334cccFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1f26ae60f295Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkModuleInterface,
  i32
) -> *mut crate::native::component::gui::ExtendArrayData;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1f26ae60f295 {
  type Function = Binding_1f26ae60f295Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d3eabbc48ceeFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkModuleInterface,
  i32
) -> *mut crate::native::component::gui::NumberArrayData;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d3eabbc48cee {
  type Function = Binding_d3eabbc48ceeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_43d0793527e4Fn =
  unsafe extern "win64" fn(
    *mut crate::native::component::gui::AtkModuleInterface
  ) -> *mut crate::native::client::system::input::SoftKeyboardDeviceInterface;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_43d0793527e4 {
  type Function = Binding_43d0793527e4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_627c8ed4918dFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkModuleInterface,
  i32
) -> *mut crate::native::component::gui::StringArrayData;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_627c8ed4918d {
  type Function = Binding_627c8ed4918dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_63ebd8ac883dFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkModuleInterface, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_63ebd8ac883d {
  type Function = Binding_63ebd8ac883dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e3ba47fe7632Fn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkModuleInterface) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e3ba47fe7632 {
  type Function = Binding_e3ba47fe7632Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_156cea06011eFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkModuleInterface, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_156cea06011e {
  type Function = Binding_156cea06011eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_dd235fa39054Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkModuleInterface,
  u32,
  u32,
  *mut crate::native::component::gui::AtkValue
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_dd235fa39054 {
  type Function = Binding_dd235fa39054Fn;
}
