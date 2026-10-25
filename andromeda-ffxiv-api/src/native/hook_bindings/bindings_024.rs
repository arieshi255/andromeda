//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c2132ad2bc3bFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::animation::AnimationControllerHandle,
  *mut crate::native::client::graphics::animation::PlayAnimationParams
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c2132ad2bc3b {
  type Function = Binding_c2132ad2bc3bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7577c4983345Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::animation::AnimationControllerHandle, u16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7577c4983345 {
  type Function = Binding_7577c4983345Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_feab01f25c8dFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::animation::AnimationControllerHandle, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_feab01f25c8d {
  type Function = Binding_feab01f25c8dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_deecf6a9855fFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::animation::AnimationControllerHandle, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_deecf6a9855f {
  type Function = Binding_deecf6a9855fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2d1ef0e42385Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::animation::AnimationControllerHandle, u16) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2d1ef0e42385 {
  type Function = Binding_2d1ef0e42385Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8f49cda81862Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::animation::AnimationControllerHandle, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8f49cda81862 {
  type Function = Binding_8f49cda81862Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3a794e842b77Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::animation::AnimationControllerHandle) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3a794e842b77 {
  type Function = Binding_3a794e842b77Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_640d24cc5c25Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::animation::AnimationControllerHandle) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_640d24cc5c25 {
  type Function = Binding_640d24cc5c25Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_73845cd54bfbFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::animation::IAnimationControllerListener,
  *mut crate::native::client::graphics::animation::AnimationController
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_73845cd54bfb {
  type Function = Binding_73845cd54bfbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6982e24907ceFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::animation::IAnimationControllerListener,
  *mut crate::native::client::graphics::animation::AnimationController
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6982e24907ce {
  type Function = Binding_6982e24907ceFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9ec7f5a55504Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::animation::IAnimationControllerListener,
  *mut crate::native::client::graphics::animation::AnimationController
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9ec7f5a55504 {
  type Function = Binding_9ec7f5a55504Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0048a3a452a0Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::animation::IAnimationControllerListener,
  *mut crate::native::client::graphics::animation::AnimationController,
  f32,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0048a3a452a0 {
  type Function = Binding_0048a3a452a0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_40a1a86a6727Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::animation::IAnimationControllerListener,
  *mut crate::native::client::graphics::animation::AnimationController,
  f32,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_40a1a86a6727 {
  type Function = Binding_40a1a86a6727Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_deac10690daeFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::animation::IAnimationControllerListener,
  *mut crate::native::client::graphics::animation::AnimationController,
  *mut crate::native::client::graphics::animation::StopControllerParams
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_deac10690dae {
  type Function = Binding_deac10690daeFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_36b0786e5fbaFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::culling::CullingManager,
  *mut crate::native::client::graphics::scene::DrawObject
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_36b0786e5fba {
  type Function = Binding_36b0786e5fbaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_11c8287eb7f0Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::culling::CullingManager,
  *mut crate::native::client::graphics::culling::culling_manager_members::RenderCallbackJobItem
) -> i64;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_11c8287eb7f0 {
  type Function = Binding_11c8287eb7f0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3086d3011bd9Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::culling::CullingManager,
  *mut crate::native::client::graphics::scene::DrawObject
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3086d3011bd9 {
  type Function = Binding_3086d3011bd9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_180d003aae82Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::environment::EnvColorFilterParameters,
  *mut crate::native::common::math::Matrix4x4
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_180d003aae82 {
  type Function = Binding_180d003aae82Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5719bf51d8c9Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::IAllocator, isize, isize) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5719bf51d8c9 {
  type Function = Binding_5719bf51d8c9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_98fb2a0b8e85Fn = unsafe extern "win64" fn(*mut crate::native::client::graphics::IAllocator) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_98fb2a0b8e85 {
  type Function = Binding_98fb2a0b8e85Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ab88484aafd8Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::IAllocator,
  u8
) -> *mut crate::native::client::graphics::IAllocator;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ab88484aafd8 {
  type Function = Binding_ab88484aafd8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e16be109bd56Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::IAllocator, *mut core::ffi::c_void) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e16be109bd56 {
  type Function = Binding_e16be109bd56Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_475f896d6bf2Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::IAllocator, *mut core::ffi::c_void) -> u64;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_475f896d6bf2 {
  type Function = Binding_475f896d6bf2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_136bbd34215fFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::IAllocator,
  *mut core::ffi::c_void,
  isize,
  isize
) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_136bbd34215f {
  type Function = Binding_136bbd34215fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6016f022e819Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::ConstantBuffer,
  i32,
  i32,
  u8
) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6016f022e819 {
  type Function = Binding_6016f022e819Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b47c0da6ec17Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::Context, u64) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b47c0da6ec17 {
  type Function = Binding_b47c0da6ec17Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_eebfc31bf10dFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::Context,
  *mut u32,
  u32,
  *mut core::ffi::c_void
) -> *mut core::ffi::c_void;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_eebfc31bf10d {
  type Function = Binding_eebfc31bf10dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e8858f72b167Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::Context, *mut core::ffi::c_void) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e8858f72b167 {
  type Function = Binding_e8858f72b167Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5f4ce090e6cbFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::Context,
  i32,
  *mut *mut crate::native::client::graphics::kernel::Texture,
  *mut crate::native::client::graphics::kernel::Texture,
  i16,
  i16,
  i16,
  i16
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5f4ce090e6cb {
  type Function = Binding_5f4ce090e6cbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_502f10c11ce8Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::kernel::device_members::CallbackManager,
  Option<unsafe extern "win64" fn(*mut core::ffi::c_void) -> u8>,
  *mut core::ffi::c_void
) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_502f10c11ce8 {
  type Function = Binding_502f10c11ce8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_475eb5a0af92Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::device_members::CallbackManager) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_475eb5a0af92 {
  type Function = Binding_475eb5a0af92Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_bc9af0b415d1Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::kernel::device_members::CallbackManager, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_bc9af0b415d1 {
  type Function = Binding_bc9af0b415d1Fn;
}
