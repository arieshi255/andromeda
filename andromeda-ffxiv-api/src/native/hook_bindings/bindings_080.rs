//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fbd29e8f31acFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUnitBase, u8, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fbd29e8f31ac {
  type Function = Binding_fbd29e8f31acFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_930e0365d7faFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUnitBase, u8, u8, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_930e0365d7fa {
  type Function = Binding_930e0365d7faFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1b5c86c313cbFn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUnitBase, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1b5c86c313cb {
  type Function = Binding_1b5c86c313cbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0edf18c0d283Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUnitBase) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0edf18c0d283 {
  type Function = Binding_0edf18c0d283Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_044583921f18Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUnitBase, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_044583921f18 {
  type Function = Binding_044583921f18Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7372997d9667Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUnitManager,
  u16,
  *mut *mut crate::native::component::gui::NumberArrayData,
  *mut *mut crate::native::component::gui::StringArrayData,
  u8
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7372997d9667 {
  type Function = Binding_7372997d9667Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_67252051c198Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUnitManager,
  u16
) -> *mut crate::native::component::gui::AtkUnitBase;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_67252051c198 {
  type Function = Binding_67252051c198Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3151eb11ed0bFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUnitManager,
  *mut crate::native::component::gui::AtkResNode
) -> *mut crate::native::component::gui::AtkUnitBase;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3151eb11ed0b {
  type Function = Binding_3151eb11ed0bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e963c4cf4bfdFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUnitManager,
  *mut crate::native::component::gui::AddonCollision,
  i16,
  i16
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e963c4cf4bfd {
  type Function = Binding_e963c4cf4bfdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9050f3def796Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUnitManager,
  *mut crate::native::component::gui::AtkUnitBase,
  u32,
  *mut crate::native::component::gui::AtkValue
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9050f3def796 {
  type Function = Binding_9050f3def796Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ec0ea78ea97fFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUnitManager, u16, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ec0ea78ea97f {
  type Function = Binding_ec0ea78ea97fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_aa8ddcd3e477Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUnitManager,
  *mut crate::native::component::gui::AtkUnitBase,
  u32,
  u16,
  u16
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_aa8ddcd3e477 {
  type Function = Binding_aa8ddcd3e477Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c1534cd446a0Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUnitManager,
  *mut crate::native::component::gui::AtkUnitBase,
  *mut crate::native::component::gui::AtkUnitBase,
  u8
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c1534cd446a0 {
  type Function = Binding_c1534cd446a0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c48073bc28beFn =
  unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUnitManager, u16, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c48073bc28be {
  type Function = Binding_c48073bc28beFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_db1d7081a14fFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUnitManager,
  *mut crate::native::component::gui::AtkUnitBase
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_db1d7081a14f {
  type Function = Binding_db1d7081a14fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a633b34b7656Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkUnitManager,
  *mut crate::native::component::gui::AtkUnitBase
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a633b34b7656 {
  type Function = Binding_a633b34b7656Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1f3b38d5edbcFn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUnitManager) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1f3b38d5edbc {
  type Function = Binding_1f3b38d5edbcFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_95e9e4f77136Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkUnitManager) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_95e9e4f77136 {
  type Function = Binding_95e9e4f77136Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6cd6885178c7Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkValue,
  *mut crate::native::component::gui::AtkValue
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6cd6885178c7 {
  type Function = Binding_6cd6885178c7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_679981d5a0f8Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkValue,
  u32,
  *mut crate::native::component::gui::AtkValue
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_679981d5a0f8 {
  type Function = Binding_679981d5a0f8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_45c4a2111e56Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkValue, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_45c4a2111e56 {
  type Function = Binding_45c4a2111e56Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b6d6fa62e9e0Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkValue,
  *mut crate::native::component::gui::AtkValue
) -> *mut crate::native::component::gui::AtkValue;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b6d6fa62e9e0 {
  type Function = Binding_b6d6fa62e9e0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b63eac2bfbc8Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkValue) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b63eac2bfbc8 {
  type Function = Binding_b63eac2bfbc8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4b28631fbc9fFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkValue,
  *mut crate::native::component::gui::AtkValue
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4b28631fbc9f {
  type Function = Binding_4b28631fbc9fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_18d67cd747ceFn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkValue) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_18d67cd747ce {
  type Function = Binding_18d67cd747ceFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_73499fd918e9Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkValue) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_73499fd918e9 {
  type Function = Binding_73499fd918e9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2b0dc371014fFn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkValue,
  u32
) -> *mut crate::native::component::gui::AtkValue;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2b0dc371014f {
  type Function = Binding_2b0dc371014fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f8fed2a9c94fFn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkValue) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f8fed2a9c94f {
  type Function = Binding_f8fed2a9c94fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0165f36cf3a4Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkValue, *mut u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0165f36cf3a4 {
  type Function = Binding_0165f36cf3a4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_61b00d726d45Fn = unsafe extern "win64" fn(*mut crate::native::component::gui::AtkValue, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_61b00d726d45 {
  type Function = Binding_61b00d726d45Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b2fa05b73dd7Fn = unsafe extern "win64" fn(
  *mut crate::native::component::gui::AtkValue,
  u32,
  *mut crate::native::component::gui::AtkValue
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b2fa05b73dd7 {
  type Function = Binding_b2fa05b73dd7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9b6e1de8b759Fn =
  unsafe extern "win64" fn(
    *mut crate::native::component::gui::ListComponentCallBackInterface,
    u8
  ) -> *mut crate::native::component::gui::ListComponentCallBackInterface;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9b6e1de8b759 {
  type Function = Binding_9b6e1de8b759Fn;
}
