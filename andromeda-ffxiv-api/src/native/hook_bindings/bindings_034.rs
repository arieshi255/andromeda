//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4bf279b02d97Fn = unsafe extern "win64" fn(*mut crate::native::client::sound::SoundManager, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4bf279b02d97 {
  type Function = Binding_4bf279b02d97Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c1f386f883a8Fn = unsafe extern "win64" fn(*mut crate::native::client::sound::SoundManager, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c1f386f883a8 {
  type Function = Binding_c1f386f883a8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fe065a85c9bdFn = unsafe extern "win64" fn(*mut crate::native::client::sound::SoundManager, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fe065a85c9bd {
  type Function = Binding_fe065a85c9bdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6deffd2afa0eFn = unsafe extern "win64" fn(*mut crate::native::client::sound::SoundManager, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6deffd2afa0e {
  type Function = Binding_6deffd2afa0eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_87dc42220126Fn =
  unsafe extern "win64" fn(*mut crate::native::client::support_desk::HttpConnection) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_87dc42220126 {
  type Function = Binding_87dc42220126Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_96101abe4529Fn = unsafe extern "win64" fn(
  *mut crate::native::client::support_desk::HttpConnection,
  u8
) -> *mut crate::native::client::support_desk::HttpRequest;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_96101abe4529 {
  type Function = Binding_96101abe4529Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6f040985aca0Fn =
  unsafe extern "win64" fn(*mut crate::native::client::support_desk::HttpConnection) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6f040985aca0 {
  type Function = Binding_6f040985aca0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_45a2a4d3fb87Fn = unsafe extern "win64" fn(*mut crate::native::client::support_desk::HttpRequest) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_45a2a4d3fb87 {
  type Function = Binding_45a2a4d3fb87Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c71aed8728aaFn = unsafe extern "win64" fn(
  *mut crate::native::client::support_desk::HttpRequest,
  u8
) -> *mut crate::native::client::support_desk::HttpRequest;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c71aed8728aa {
  type Function = Binding_c71aed8728aaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5592ae9af68aFn = unsafe extern "win64" fn(*mut crate::native::client::support_desk::HttpRequest) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5592ae9af68a {
  type Function = Binding_5592ae9af68aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8563d7033d49Fn = unsafe extern "win64" fn(
  *mut core::ffi::c_void,
  *mut crate::native::client::support_desk::HttpRequestImpl,
  u32,
  *mut core::ffi::c_void,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8563d7033d49 {
  type Function = Binding_8563d7033d49Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d55255398991Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::configuration::SystemConfig) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d55255398991 {
  type Function = Binding_d55255398991Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b458155b0962Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::crypt::Crc32,
  u8
) -> *mut crate::native::client::system::crypt::Crc32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b458155b0962 {
  type Function = Binding_b458155b0962Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_743f292eab86Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::crypt::Crc32,
  *mut core::ffi::c_void,
  u64
) -> *mut crate::native::client::system::crypt::Crc32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_743f292eab86 {
  type Function = Binding_743f292eab86Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1a369a9026e6Fn = unsafe extern "win64" fn(*mut crate::native::client::system::crypt::Crc32) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1a369a9026e6 {
  type Function = Binding_1a369a9026e6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f35c250196a4Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::file::FileDescriptor, *mut u8, u64, u64, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f35c250196a4 {
  type Function = Binding_f35c250196a4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d5602496c08dFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::file::FileHandle, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d5602496c08d {
  type Function = Binding_d5602496c08dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_370dd58da8c5Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::file::FileHandleIndex) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_370dd58da8c5 {
  type Function = Binding_370dd58da8c5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_80e222c1aec2Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::file::FileHandleIndex) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_80e222c1aec2 {
  type Function = Binding_80e222c1aec2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_205f99038d64Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::file::FileInterface) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_205f99038d64 {
  type Function = Binding_205f99038d64Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bd0e9e395e1fFn = unsafe extern "win64" fn(
  *mut crate::native::client::system::file::FileInterface
) -> *mut crate::native::client::system::file::FileInterface;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bd0e9e395e1f {
  type Function = Binding_bd0e9e395e1fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9650ac528166Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::file::FileInterface,
  u8
) -> *mut crate::native::client::system::file::FileInterface;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9650ac528166 {
  type Function = Binding_9650ac528166Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_49471a46b39cFn =
  unsafe extern "win64" fn(*mut crate::native::client::system::file::FileInterface) -> u64;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_49471a46b39c {
  type Function = Binding_49471a46b39cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bfb33cc92ec9Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::file::FileInterface, *mut core::ffi::c_void, u64) -> i8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bfb33cc92ec9 {
  type Function = Binding_bfb33cc92ec9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0fa39cf6a21dFn = unsafe extern "win64" fn(
  *mut crate::native::client::system::file::FileInterface,
  *mut core::ffi::c_void,
  u64,
  u64
) -> i8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0fa39cf6a21d {
  type Function = Binding_0fa39cf6a21dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_46135c3fff18Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::file::FileInterface, *mut core::ffi::c_void, u64) -> i8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_46135c3fff18 {
  type Function = Binding_46135c3fff18Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d6851ba61d2aFn = unsafe extern "win64" fn(
  *mut crate::native::client::system::file::FileThread,
  *mut crate::native::client::system::file::FileDescriptor,
  i32,
  u8
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d6851ba61d2a {
  type Function = Binding_d6851ba61d2aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_69a944100489Fn = unsafe extern "win64" fn(
  *mut crate::native::client::system::file::FileThread,
  *mut crate::native::client::system::file::FileDescriptor,
  i32,
  u8
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_69a944100489 {
  type Function = Binding_69a944100489Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e264fa5c3178Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::framework::EnvironmentManager, i32, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e264fa5c3178 {
  type Function = Binding_e264fa5c3178Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a8d674cdd0c3Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::framework::EnvironmentManager, u32, i32, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a8d674cdd0c3 {
  type Function = Binding_a8d674cdd0c3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_632e5958eee8Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::framework::EnvironmentManager, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_632e5958eee8 {
  type Function = Binding_632e5958eee8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a563b12da6e6Fn =
  unsafe extern "win64" fn(*mut crate::native::client::system::framework::EnvironmentManager, i16, i16, i16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a563b12da6e6 {
  type Function = Binding_a563b12da6e6Fn;
}
