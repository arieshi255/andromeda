//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_698636893364Fn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::environment::AllocatorInterface,
    u8
  ) -> *mut crate::native::common::component::environment::AllocatorInterface;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_698636893364 {
  type Function = Binding_698636893364Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2061579472d9Fn = unsafe extern "win64" fn(
  *mut crate::native::common::component::environment::AllocatorInterface,
  *mut core::ffi::c_void
) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2061579472d9 {
  type Function = Binding_2061579472d9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f4686caec33aFn = unsafe extern "win64" fn(
  *mut crate::native::common::component::environment::AllocatorInterface,
  u64
) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f4686caec33a {
  type Function = Binding_f4686caec33aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8889d61f5498Fn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::environment::DebugInterface,
    u8
  ) -> *mut crate::native::common::component::environment::DebugInterface;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8889d61f5498 {
  type Function = Binding_8889d61f5498Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9dcb27656ad5Fn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::environment::ResourceInterface,
    u8
  ) -> *mut crate::native::common::component::environment::ResourceInterface;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9dcb27656ad5 {
  type Function = Binding_9dcb27656ad5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_49acafb5ff0bFn = unsafe extern "win64" fn(*mut crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface, u8) -> *mut crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_49acafb5ff0b {
  type Function = Binding_49acafb5ff0bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cf830843076eFn = unsafe extern "win64" fn(
  *mut crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface
) -> *mut u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cf830843076e {
  type Function = Binding_cf830843076eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_868fa7382487Fn = unsafe extern "win64" fn(
  *mut crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface
) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_868fa7382487 {
  type Function = Binding_868fa7382487Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_12f5d3f6a35fFn = unsafe extern "win64" fn(
  *mut crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_12f5d3f6a35f {
  type Function = Binding_12f5d3f6a35fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f16b96e5b4faFn = unsafe extern "win64" fn(
  *mut crate::native::common::component::environment::resource_interface_members::ResourceHandleInterface
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f16b96e5b4fa {
  type Function = Binding_f16b96e5b4faFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_137a517170ecFn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::excel::ExcelResourceListener,
    u8
  ) -> *mut crate::native::common::component::excel::ExcelResourceListener;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_137a517170ec {
  type Function = Binding_137a517170ecFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_29ef8b8429c8Fn =
  unsafe extern "win64" fn(*mut crate::native::common::component::excel::ExcelResourceListener, isize) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_29ef8b8429c8 {
  type Function = Binding_29ef8b8429c8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c06a808c64c8Fn = unsafe extern "win64" fn(
  *mut crate::native::common::component::excel::ExcelSheet,
  *mut crate::native::common::component::excel::ExcelSheetWaiter
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c06a808c64c8 {
  type Function = Binding_c06a808c64c8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e34373e3df49Fn =
  unsafe extern "win64" fn(*mut crate::native::common::component::excel::ExcelSheet) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e34373e3df49 {
  type Function = Binding_e34373e3df49Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8d70b6c67911Fn = unsafe extern "win64" fn(
  *mut crate::native::common::component::excel::ExcelSheet,
  *mut crate::native::component::excel::ExcelRowDescriptor,
  *mut u32
) -> *mut crate::native::component::excel::IExcelRowWrapper;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8d70b6c67911 {
  type Function = Binding_8d70b6c67911Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_52a0373ad661Fn = unsafe extern "win64" fn(
  *mut crate::native::common::component::excel::ExcelSheet,
  u32,
  *mut u32
) -> *mut crate::native::component::excel::IExcelRowWrapper;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_52a0373ad661 {
  type Function = Binding_52a0373ad661Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_02545cace1f5Fn = unsafe extern "win64" fn(
  *mut crate::native::common::component::excel::ExcelSheet,
  u32,
  *mut crate::native::component::excel::ExcelRowDescriptor
) -> *mut crate::native::component::excel::IExcelRowWrapper;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_02545cace1f5 {
  type Function = Binding_02545cace1f5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_284be1415f75Fn = unsafe extern "win64" fn(
  *mut crate::native::common::component::excel::ExcelSheet,
  *mut crate::native::component::excel::ExcelRowDescriptor,
  *mut u32
) -> *mut crate::native::component::excel::IExcelRowWrapper;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_284be1415f75 {
  type Function = Binding_284be1415f75Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cd5347871e3eFn = unsafe extern "win64" fn(
  *mut crate::native::common::component::excel::ExcelSheet,
  *mut crate::native::common::component::excel::ExcelSheetWaiter
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cd5347871e3e {
  type Function = Binding_cd5347871e3eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6acde312f105Fn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::excel::ExcelSheetWaiter,
    u8
  ) -> *mut crate::native::common::component::excel::ExcelSheetWaiter;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6acde312f105 {
  type Function = Binding_6acde312f105Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_af4e5bf1a21cFn =
  unsafe extern "win64" fn(*mut crate::native::common::component::excel::ExcelSheetWaiter, u32, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_af4e5bf1a21c {
  type Function = Binding_af4e5bf1a21cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f8044f547e51Fn =
  unsafe extern "win64" fn(*mut crate::native::common::component::excel::ExcelSheetWaiter, u32, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f8044f547e51 {
  type Function = Binding_f8044f547e51Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_99ffd796ce01Fn =
  unsafe extern "win64" fn(*mut crate::native::common::component::excel::ExcelSheetWaiter) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_99ffd796ce01 {
  type Function = Binding_99ffd796ce01Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ffed31ec588dFn = unsafe extern "win64" fn(
  *mut crate::native::common::component::excel::ExcelSheetWaiter,
  u32,
  *mut crate::native::component::excel::ExcelRowDescriptor
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ffed31ec588d {
  type Function = Binding_ffed31ec588dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fab37a9ee342Fn =
  unsafe extern "win64" fn(*mut crate::native::common::component::excel::ExcelSheetWaiter, i64) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fab37a9ee342 {
  type Function = Binding_fab37a9ee342Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1b10b7acc882Fn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::excel::LinkList_ee793e6c,
    u8
  ) -> *mut crate::native::common::component::excel::LinkList_ee793e6c;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1b10b7acc882 {
  type Function = Binding_1b10b7acc882Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_44857b4841b2Fn = unsafe extern "win64" fn(
  *mut crate::native::common::configuration::ConfigBase,
  u32
) -> *mut crate::native::common::configuration::ConfigEntry;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_44857b4841b2 {
  type Function = Binding_44857b4841b2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b4c77b009be0Fn = unsafe extern "win64" fn(*mut crate::native::common::lua::LuaThread, u8) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b4c77b009be0 {
  type Function = Binding_b4c77b009be0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_57864fc40902Fn = unsafe extern "win64" fn(
  *mut crate::native::common::math::QuantizedTransform,
  *mut crate::native::client::graphics::Transform
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_57864fc40902 {
  type Function = Binding_57864fc40902Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_de5b79a43438Fn = unsafe extern "win64" fn(
  *mut crate::native::common::math::QuantizedTransform,
  *mut crate::native::common::math::Quaternion
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_de5b79a43438 {
  type Function = Binding_de5b79a43438Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e48306f44b25Fn = unsafe extern "win64" fn(
  *mut crate::native::common::math::QuantizedTransform,
  *mut crate::native::client::graphics::Transform
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e48306f44b25 {
  type Function = Binding_e48306f44b25Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3858029aa817Fn = unsafe extern "win64" fn(u16) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3858029aa817 {
  type Function = Binding_3858029aa817Fn;
}
