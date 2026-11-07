//! Recovered hook types from the same emitted wrappers.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d3e5ecf18e2fFn = unsafe extern "win64" fn(*mut crate::native::recovered33::client::client::system::framework::Framework) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::recovered33::binding_metadata::Binding_d3e5ecf18e2f { type Function = Binding_d3e5ecf18e2fFn; }
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3cf81f82eb7aFn = unsafe extern "win64" fn(*mut crate::native::recovered33::client::client::system::string::Utf8String) -> u64;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::recovered33::binding_metadata::Binding_3cf81f82eb7a { type Function = Binding_3cf81f82eb7aFn; }
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fba0b11602baFn = unsafe extern "win64" fn(*mut crate::native::recovered33::client::component::shell::ShellCommandsPrefix, *mut crate::native::recovered33::client::client::system::string::Utf8String, *mut core::ffi::c_void) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::recovered33::binding_metadata::Binding_fba0b11602ba { type Function = Binding_fba0b11602baFn; }
