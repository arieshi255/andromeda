//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_68395dcb1aa0Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::CharacterBase,
  u32,
  *mut crate::native::client::game::character::EquipmentModelId
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_68395dcb1aa0 {
  type Function = Binding_68395dcb1aa0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_565d224e3386Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::CharacterBase, u32) -> isize;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_565d224e3386 {
  type Function = Binding_565d224e3386Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e55bf0928d8bFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::Demihuman
) -> *mut crate::native::client::graphics::scene::Demihuman;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e55bf0928d8b {
  type Function = Binding_e55bf0928d8bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7cf5f27aad4cFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::Demihuman, *mut u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7cf5f27aad4c {
  type Function = Binding_7cf5f27aad4cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fd902fa2e7bfFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::DrawObject,
  *mut crate::native::common::math::AxisAlignedBounds
) -> *mut crate::native::common::math::AxisAlignedBounds;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fd902fa2e7bf {
  type Function = Binding_fd902fa2e7bfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_472be4f22334Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::DrawObject,
  *mut crate::native::common::math::OrientedBounds
) -> *mut crate::native::common::math::OrientedBounds;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_472be4f22334 {
  type Function = Binding_472be4f22334Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1c62793ffc6cFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::DrawObject,
  *mut crate::native::common::math::SphereBounds
) -> *mut crate::native::common::math::SphereBounds;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1c62793ffc6c {
  type Function = Binding_1c62793ffc6cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c2e7152dca0bFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::DrawObject,
  *mut crate::native::common::math::Vector3,
  i32
) -> *mut crate::native::common::math::Vector3;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c2e7152dca0b {
  type Function = Binding_c2e7152dca0bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a447845c9788Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::DrawObject,
  i32
) -> *mut crate::native::common::math::Vector3;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a447845c9788 {
  type Function = Binding_a447845c9788Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2993ef37b538Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::DrawObject,
  *mut crate::native::common::math::Matrix4x4,
  i32
) -> *mut crate::native::common::math::Matrix4x4;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2993ef37b538 {
  type Function = Binding_2993ef37b538Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b643520fb326Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::DrawObject) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b643520fb326 {
  type Function = Binding_b643520fb326Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fb7ec22f6ce0Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::DrawObject) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fb7ec22f6ce0 {
  type Function = Binding_fb7ec22f6ce0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_919ec7978ff4Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::DrawObject, i32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_919ec7978ff4 {
  type Function = Binding_919ec7978ff4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_af6bf982d76cFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::DrawObject,
  *mut crate::native::client::graphics::Ray,
  *mut crate::native::common::math::Vector3
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_af6bf982d76c {
  type Function = Binding_af6bf982d76cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0246b38739b4Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::DrawObject,
  *mut crate::native::client::graphics::Ray
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0246b38739b4 {
  type Function = Binding_0246b38739b4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_62139cec1871Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::DrawObject, i32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_62139cec1871 {
  type Function = Binding_62139cec1871Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6530f4be29bfFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::DrawObject, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6530f4be29bf {
  type Function = Binding_6530f4be29bfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c2f72439cafbFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::DrawObject) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c2f72439cafb {
  type Function = Binding_c2f72439cafbFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_492f855e11b1Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::DrawObject) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_492f855e11b1 {
  type Function = Binding_492f855e11b1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_62cf08c74c36Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::DrawObject, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_62cf08c74c36 {
  type Function = Binding_62cf08c74c36Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5a11b6390626Fn =
  unsafe extern "win64" fn() -> *mut crate::native::client::graphics::scene::EnvLocation;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5a11b6390626 {
  type Function = Binding_5a11b6390626Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0e081241d37fFn =
  unsafe extern "win64" fn(*mut *mut crate::native::client::graphics::scene::EnvLocation) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0e081241d37f {
  type Function = Binding_0e081241d37fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0a8d1066f907Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::EnvScene,
  *mut crate::native::client::graphics::scene::EnvLocation
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0a8d1066f907 {
  type Function = Binding_0a8d1066f907Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9ef034582c65Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::EnvScene,
  *mut crate::native::client::graphics::scene::EnvLocation
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9ef034582c65 {
  type Function = Binding_9ef034582c65Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fbe598c8e9dfFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::Human
) -> *mut crate::native::client::graphics::scene::Human;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fbe598c8e9df {
  type Function = Binding_fbe598c8e9dfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ef4d82cb1297Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::graphics::scene::human_members::DrawData
  ) -> *mut crate::native::client::graphics::scene::human_members::DrawData;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ef4d82cb1297 {
  type Function = Binding_ef4d82cb1297Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8b087ec368cfFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::Human,
  *mut crate::native::client::graphics::scene::human_members::DrawData
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8b087ec368cf {
  type Function = Binding_8b087ec368cfFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_88135d148e0eFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::Human, u16, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_88135d148e0e {
  type Function = Binding_88135d148e0eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_79fe7427261eFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::Human,
  *mut crate::native::client::graphics::scene::human_members::DrawData,
  u8
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_79fe7427261e {
  type Function = Binding_79fe7427261eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_517e1cdffda6Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::Monster
) -> *mut crate::native::client::graphics::scene::Monster;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_517e1cdffda6 {
  type Function = Binding_517e1cdffda6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_db79774bbdceFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::graphics::scene::monster_members::DrawData
  ) -> *mut crate::native::client::graphics::scene::monster_members::DrawData;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_db79774bbdce {
  type Function = Binding_db79774bbdceFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e9d98eb97cbbFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::monster_members::DrawData, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e9d98eb97cbb {
  type Function = Binding_e9d98eb97cbbFn;
}
