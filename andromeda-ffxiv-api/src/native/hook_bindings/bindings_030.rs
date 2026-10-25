//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5f152afc91a9Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::layout_engine::group::TimeLineContainer,
    u32
  ) -> *mut crate::native::client::layout_engine::group::TimeLineLayoutInstance;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5f152afc91a9 {
  type Function = Binding_5f152afc91a9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e7e7aa058e29Fn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance,
  *mut crate::native::client::graphics::ByteColor
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e7e7aa058e29 {
  type Function = Binding_e7e7aa058e29Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2dacaedc8a4dFn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance,
  *mut crate::native::client::layout_engine::Transform,
  *mut core::ffi::c_void
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2dacaedc8a4d {
  type Function = Binding_2dacaedc8a4dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b83719a92f66Fn =
  unsafe extern "win64" fn(*mut crate::native::client::layout_engine::ILayoutInstance) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b83719a92f66 {
  type Function = Binding_b83719a92f66Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fabacd351948Fn =
  unsafe extern "win64" fn(*mut crate::native::client::layout_engine::ILayoutInstance) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fabacd351948 {
  type Function = Binding_fabacd351948Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_db5dd7b2710eFn =
  unsafe extern "win64" fn(*mut crate::native::client::layout_engine::ILayoutInstance) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_db5dd7b2710e {
  type Function = Binding_db5dd7b2710eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ea54797cd145Fn =
  unsafe extern "win64" fn(*mut crate::native::client::layout_engine::ILayoutInstance) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ea54797cd145 {
  type Function = Binding_ea54797cd145Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ac90c812de7cFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::layout_engine::ILayoutInstance,
    u8
  ) -> *mut crate::native::client::layout_engine::ILayoutInstance;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ac90c812de7c {
  type Function = Binding_ac90c812de7cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6595afca7cd8Fn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance,
  *mut crate::native::common::math::AxisAlignedBounds
) -> *mut crate::native::common::math::AxisAlignedBounds;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6595afca7cd8 {
  type Function = Binding_6595afca7cd8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4595a01baa1dFn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance,
  *mut crate::native::interop::framework::Vector4
) -> *mut crate::native::interop::framework::Vector4;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4595a01baa1d {
  type Function = Binding_4595a01baa1dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a9f4d77848adFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::layout_engine::ILayoutInstance
  ) -> *mut crate::native::common::component::bg_collision::Collider;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a9f4d77848ad {
  type Function = Binding_a9f4d77848adFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6233d58888dbFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::layout_engine::ILayoutInstance
  ) -> *mut crate::native::common::component::bg_collision::Collider;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6233d58888db {
  type Function = Binding_6233d58888dbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c869537c0d08Fn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance,
  *mut crate::native::interop::framework::Vector4
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c869537c0d08 {
  type Function = Binding_c869537c0d08Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_870d3bc4b639Fn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance
) -> *mut crate::native::client::graphics::scene::Object;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_870d3bc4b639 {
  type Function = Binding_870d3bc4b639Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e4b7fc82c9eaFn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance
) -> *mut crate::native::client::graphics::scene::Object;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e4b7fc82c9ea {
  type Function = Binding_e4b7fc82c9eaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_293214d0be45Fn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance,
  *mut crate::native::common::math::OrientedBounds
) -> *mut crate::native::common::math::OrientedBounds;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_293214d0be45 {
  type Function = Binding_293214d0be45Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_35f189a5d0fbFn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance,
  *mut crate::native::interop::framework::Quaternion
) -> *mut crate::native::interop::framework::Quaternion;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_35f189a5d0fb {
  type Function = Binding_35f189a5d0fbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c28dd716ddc6Fn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance
) -> *mut crate::native::interop::framework::Quaternion;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c28dd716ddc6 {
  type Function = Binding_c28dd716ddc6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ff08d57fe564Fn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance,
  *mut crate::native::interop::framework::Vector3
) -> *mut crate::native::interop::framework::Vector3;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ff08d57fe564 {
  type Function = Binding_ff08d57fe564Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_218c50339ca1Fn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance
) -> *mut crate::native::interop::framework::Vector3;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_218c50339ca1 {
  type Function = Binding_218c50339ca1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ede7d5302be2Fn =
  unsafe extern "win64" fn(*mut crate::native::client::layout_engine::ILayoutInstance) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ede7d5302be2 {
  type Function = Binding_ede7d5302be2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_362884784f0aFn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance,
  *mut crate::native::common::math::SphereBounds
) -> *mut crate::native::common::math::SphereBounds;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_362884784f0a {
  type Function = Binding_362884784f0aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b65e8066cfebFn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance,
  *mut crate::native::client::layout_engine::Transform
) -> *mut crate::native::client::layout_engine::Transform;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b65e8066cfeb {
  type Function = Binding_b65e8066cfebFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e911d77beedcFn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance
) -> *mut crate::native::client::layout_engine::Transform;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e911d77beedc {
  type Function = Binding_e911d77beedcFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_55c9088287e0Fn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance,
  *mut crate::native::interop::framework::Vector3
) -> *mut crate::native::interop::framework::Vector3;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_55c9088287e0 {
  type Function = Binding_55c9088287e0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_44e1dcb9a84dFn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance
) -> *mut crate::native::interop::framework::Vector3;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_44e1dcb9a84d {
  type Function = Binding_44e1dcb9a84dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_69da980e997fFn =
  unsafe extern "win64" fn(*mut crate::native::client::layout_engine::ILayoutInstance) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_69da980e997f {
  type Function = Binding_69da980e997fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f819c00ec7d9Fn =
  unsafe extern "win64" fn(*mut crate::native::client::layout_engine::ILayoutInstance) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f819c00ec7d9 {
  type Function = Binding_f819c00ec7d9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_34271ca9c2b4Fn = unsafe extern "win64" fn(
  *mut crate::native::client::layout_engine::ILayoutInstance,
  *mut core::ffi::c_void,
  *mut u8
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_34271ca9c2b4 {
  type Function = Binding_34271ca9c2b4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_78e0c63f1bf5Fn =
  unsafe extern "win64" fn(*mut crate::native::client::layout_engine::ILayoutInstance) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_78e0c63f1bf5 {
  type Function = Binding_78e0c63f1bf5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1753eab82bd0Fn =
  unsafe extern "win64" fn(*mut crate::native::client::layout_engine::ILayoutInstance) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1753eab82bd0 {
  type Function = Binding_1753eab82bd0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5b5c6eee5600Fn =
  unsafe extern "win64" fn(*mut crate::native::client::layout_engine::ILayoutInstance) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5b5c6eee5600 {
  type Function = Binding_5b5c6eee5600Fn;
}
