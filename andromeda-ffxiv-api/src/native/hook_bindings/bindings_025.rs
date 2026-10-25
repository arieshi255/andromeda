//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c0d28ce4cc05Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::ImmediateContext,
  *mut crate::native::client::graphics::kernel::RenderCommandClear
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c0d28ce4cc05 {
  type Function = Binding_c0d28ce4cc05Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_691c4bf8fd34Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::ImmediateContext,
  *mut crate::native::client::graphics::kernel::RenderCommandClear
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_691c4bf8fd34 {
  type Function = Binding_691c4bf8fd34Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_eb54365098b0Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::ImmediateContext,
  *mut crate::native::client::graphics::kernel::RenderCommandSetTarget
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_eb54365098b0 {
  type Function = Binding_eb54365098b0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_da8ead6eb506Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::ImmediateContext,
  u32,
  *mut u32,
  *mut crate::native::client::graphics::kernel::RenderCommandBufferGroup
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_da8ead6eb506 {
  type Function = Binding_da8ead6eb506Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a0180a64b782Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::ImmediateContext,
  *mut crate::native::client::graphics::kernel::RenderCommandBufferGroup,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a0180a64b782 {
  type Function = Binding_a0180a64b782Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c8f6fe02822bFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::ImmediateContext,
  *mut crate::native::client::graphics::kernel::RenderCommandBufferGroup,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c8f6fe02822b {
  type Function = Binding_c8f6fe02822bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6e53c45dbe0fFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::ImmediateContext) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6e53c45dbe0f {
  type Function = Binding_6e53c45dbe0fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_aec1c51f34c9Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::ImmediateContext,
  u32,
  *mut crate::native::common::math::IntRectangle,
  *mut f32,
  *mut f32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_aec1c51f34c9 {
  type Function = Binding_aec1c51f34c9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_481d77a0b428Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::ImmediateContext,
  *mut crate::native::client::graphics::kernel::PixelShader,
  *mut *mut core::ffi::c_void
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_481d77a0b428 {
  type Function = Binding_481d77a0b428Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ee4ebc54b672Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::ImmediateContext,
  *mut crate::native::client::graphics::kernel::VertexShader,
  *mut *mut core::ffi::c_void
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ee4ebc54b672 {
  type Function = Binding_ee4ebc54b672Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0c84f0f2ad2fFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::ImmediateContext,
  *mut crate::native::common::math::IntRectangle,
  f32,
  f32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0c84f0f2ad2f {
  type Function = Binding_0c84f0f2ad2fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_acb42f383c14Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::Notifier) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_acb42f383c14 {
  type Function = Binding_acb42f383c14Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_dd04dd1a9a33Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::Notifier) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_dd04dd1a9a33 {
  type Function = Binding_dd04dd1a9a33Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8431ad4e0d09Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::Notifier) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8431ad4e0d09 {
  type Function = Binding_8431ad4e0d09Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_dafdad8c0531Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::Notifier) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_dafdad8c0531 {
  type Function = Binding_dafdad8c0531Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_23dd9ea36200Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::graphics::kernel::NotifierBase,
    u8
  ) -> *mut crate::native::client::graphics::kernel::NotifierBase;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_23dd9ea36200 {
  type Function = Binding_23dd9ea36200Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3aa8c6e4b627Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::SwapChain) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3aa8c6e4b627 {
  type Function = Binding_3aa8c6e4b627Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d3f54ef95106Fn = unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::Texture) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d3f54ef95106 {
  type Function = Binding_d3f54ef95106Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4420b146190bFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::Texture, u32) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4420b146190b {
  type Function = Binding_4420b146190bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f8c817658db1Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::Texture, u32) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f8c817658db1 {
  type Function = Binding_f8c817658db1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_71afdac62288Fn = unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::Texture) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_71afdac62288 {
  type Function = Binding_71afdac62288Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6dab33ea7618Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::Texture, *mut core::ffi::c_void) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6dab33ea7618 {
  type Function = Binding_6dab33ea7618Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_684b0af8da55Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::Texture,
  u32,
  *mut crate::native::client::graphics::kernel::TextureMapResult
) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_684b0af8da55 {
  type Function = Binding_684b0af8da55Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6a84a77949c9Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::Texture,
  u32,
  u32,
  *mut crate::native::client::graphics::kernel::TextureMapResult
) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6a84a77949c9 {
  type Function = Binding_6a84a77949c9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1998b5c4788eFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::Texture,
  u32,
  *mut crate::native::client::graphics::kernel::TextureMapResult
) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1998b5c4788e {
  type Function = Binding_1998b5c4788eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c3aeb7692a7cFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::Texture,
  u32,
  u32,
  *mut crate::native::client::graphics::kernel::TextureMapResult
) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c3aeb7692a7c {
  type Function = Binding_c3aeb7692a7cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0c96947f288aFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::Texture,
  u32,
  u32,
  u32,
  *mut crate::native::client::graphics::kernel::TextureMapResult
) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0c96947f288a {
  type Function = Binding_0c96947f288aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a3d6f603c638Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::Texture, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a3d6f603c638 {
  type Function = Binding_a3d6f603c638Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_01157e28a167Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::Texture, u32, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_01157e28a167 {
  type Function = Binding_01157e28a167Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_adb5e334a12aFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::Texture, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_adb5e334a12a {
  type Function = Binding_adb5e334a12aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_67e760bbe854Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::Texture, u32, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_67e760bbe854 {
  type Function = Binding_67e760bbe854Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3a9a6735079cFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::Texture, u32, u32, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3a9a6735079c {
  type Function = Binding_3a9a6735079cFn;
}
