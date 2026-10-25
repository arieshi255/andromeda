//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2a0b44376c50Fn = unsafe extern "win64" fn(u16) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2a0b44376c50 {
  type Function = Binding_2a0b44376c50Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d9834c4d74b5Fn = unsafe extern "win64" fn(
  *mut crate::native::component::completion::CategoryData,
  u8,
  u8
) -> *mut crate::native::component::completion::CategoryData;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d9834c4d74b5 {
  type Function = Binding_d9834c4d74b5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_77c598e1b3c0Fn =
  unsafe extern "win64" fn(*mut crate::native::component::completion::CategoryData) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_77c598e1b3c0 {
  type Function = Binding_77c598e1b3c0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bdec7bea7569Fn =
  unsafe extern "win64" fn(*mut crate::native::component::completion::CompletionModule) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bdec7bea7569 {
  type Function = Binding_bdec7bea7569Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0c0e4b615899Fn = unsafe extern "win64" fn(
  *mut crate::native::component::completion::CompletionModule,
  *mut crate::native::component::completion::category_data_members::CompletionDataStruct,
  i32,
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String
) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0c0e4b615899 {
  type Function = Binding_0c0e4b615899Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0f48881e0765Fn = unsafe extern "win64" fn(
  *mut crate::native::component::completion::CompletionModule,
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String,
  *mut crate::native::client::system::string::Utf8String,
  isize
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0f48881e0765 {
  type Function = Binding_0f48881e0765Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_27614a49eb2cFn =
  unsafe extern "win64" fn(
    *mut crate::native::component::excel::ExcelModuleInterface
  ) -> *mut crate::native::component::excel::excel_module_interface_members::ExcelLanguage;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_27614a49eb2c {
  type Function = Binding_27614a49eb2cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f97fcfced008Fn = unsafe extern "win64" fn(
  *mut crate::native::component::excel::ExcelPage,
  *mut crate::native::component::excel::ExcelRowDescriptor
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f97fcfced008 {
  type Function = Binding_f97fcfced008Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_21ab737ee221Fn =
  unsafe extern "win64" fn(*mut crate::native::component::excel::ExcelRow, u32) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_21ab737ee221 {
  type Function = Binding_21ab737ee221Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fc1d06deb675Fn = unsafe extern "win64" fn(*mut crate::native::component::excel::ExcelRow, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fc1d06deb675 {
  type Function = Binding_fc1d06deb675Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ad5bb4bec9ddFn = unsafe extern "win64" fn(*mut core::ffi::c_void) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ad5bb4bec9dd {
  type Function = Binding_ad5bb4bec9ddFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f9ae726c708fFn =
  unsafe extern "win64" fn(*mut crate::native::component::excel::ExcelRowDescriptor, i32, *mut i16, i16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f9ae726c708f {
  type Function = Binding_f9ae726c708fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_af45a24ab302Fn =
  unsafe extern "win64" fn(*mut crate::native::component::excel::IExcelPageRowResolver) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_af45a24ab302 {
  type Function = Binding_af45a24ab302Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8d85d02b448cFn =
  unsafe extern "win64" fn(
    *mut crate::native::component::excel::IExcelPageRowResolver,
    u8
  ) -> *mut crate::native::component::excel::IExcelPageRowResolver;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8d85d02b448c {
  type Function = Binding_8d85d02b448cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_56f349dcc3c6Fn =
  unsafe extern "win64" fn(*mut crate::native::component::excel::IExcelPageRowResolver) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_56f349dcc3c6 {
  type Function = Binding_56f349dcc3c6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_af4cc9908f01Fn = unsafe extern "win64" fn(
  *mut crate::native::component::excel::IExcelPageRowResolver,
  *mut crate::native::component::excel::ExcelRowDescriptor
) -> *mut crate::native::component::excel::IExcelRowWrapper;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_af4cc9908f01 {
  type Function = Binding_af4cc9908f01Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3e9620c3de74Fn = unsafe extern "win64" fn(
  *mut crate::native::component::excel::IExcelPageRowResolver,
  u32,
  *mut crate::native::component::excel::ExcelRowDescriptor
) -> *mut crate::native::component::excel::IExcelRowWrapper;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3e9620c3de74 {
  type Function = Binding_3e9620c3de74Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ebc17fc560abFn =
  unsafe extern "win64" fn(*mut crate::native::component::excel::IExcelPageRowResolver, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ebc17fc560ab {
  type Function = Binding_ebc17fc560abFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7a638ad36b5bFn = unsafe extern "win64" fn(
  *mut crate::native::component::excel::IExcelPageRowResolver,
  *mut crate::native::component::excel::ExcelRowDescriptor,
  *mut crate::native::component::excel::ExcelRow
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7a638ad36b5b {
  type Function = Binding_7a638ad36b5bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_730bd41b3cbcFn =
  unsafe extern "win64" fn(*mut crate::native::component::excel::IExcelRowWrapper) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_730bd41b3cbc {
  type Function = Binding_730bd41b3cbcFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_56fef9e96a49Fn = unsafe extern "win64" fn(
  *mut crate::native::component::excel::IExcelRowWrapper,
  u8
) -> *mut crate::native::component::excel::IExcelRowWrapper;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_56fef9e96a49 {
  type Function = Binding_56fef9e96a49Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9aff65008e9cFn = unsafe extern "win64" fn(u32) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9aff65008e9c {
  type Function = Binding_9aff65008e9cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_036ed433268aFn = unsafe extern "win64" fn(*mut core::ffi::c_void) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_036ed433268a {
  type Function = Binding_036ed433268aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c73d9905af34Fn = unsafe extern "win64" fn(*mut core::ffi::c_void) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c73d9905af34 {
  type Function = Binding_c73d9905af34Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a884623c8f2aFn = unsafe extern "win64" fn(u32) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a884623c8f2a {
  type Function = Binding_a884623c8f2aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c73b26887e77Fn = unsafe extern "win64" fn(u32) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c73b26887e77 {
  type Function = Binding_c73b26887e77Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e5b0959b9e12Fn = unsafe extern "win64" fn(
  *mut crate::native::component::exd::ExdModule,
  *mut crate::native::common::component::excel::ExcelSheet,
  u32
) -> *mut crate::native::component::excel::ExcelRow;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e5b0959b9e12 {
  type Function = Binding_e5b0959b9e12Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_27bf5b5b9372Fn = unsafe extern "win64" fn(
  *mut crate::native::component::exd::ExdModule,
  *mut crate::native::common::component::excel::ExcelSheet,
  u32
) -> *mut crate::native::component::excel::ExcelRow;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_27bf5b5b9372 {
  type Function = Binding_27bf5b5b9372Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_34eecf3ea13cFn = unsafe extern "win64" fn(
  *mut crate::native::component::exd::ExdModule,
  u32,
  u32
) -> *mut crate::native::component::excel::ExcelRow;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_34eecf3ea13c {
  type Function = Binding_34eecf3ea13cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a93eef025377Fn = unsafe extern "win64" fn(
  *mut crate::native::component::exd::ExdModule,
  u32,
  u32
) -> *mut crate::native::component::excel::ExcelRow;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a93eef025377 {
  type Function = Binding_a93eef025377Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_579a0c82fd15Fn = unsafe extern "win64" fn(
  *mut crate::native::component::exd::ExdModule,
  *mut crate::native::common::component::excel::ExcelSheet
) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_579a0c82fd15 {
  type Function = Binding_579a0c82fd15Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8585f0a443dcFn = unsafe extern "win64" fn(*mut crate::native::component::exd::ExdModule, u32) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8585f0a443dc {
  type Function = Binding_8585f0a443dcFn;
}
