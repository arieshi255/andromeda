//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3274c71b1191Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::ReferencedClassBase,
  u8
)
  -> *mut crate::native::client::graphics::ReferencedClassBase;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3274c71b1191 {
  type Function = Binding_3274c71b1191Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_024ac1d59f1bFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::ReferencedClassBase) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_024ac1d59f1b {
  type Function = Binding_024ac1d59f1bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5c3e82f20871Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::render::Model,
  *mut crate::native::client::system::resource::handle::ModelResourceHandle,
  *mut crate::native::client::graphics::render::model_renderer_members::Callback,
  *mut crate::native::client::graphics::render::model_renderer_members::Callback
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5c3e82f20871 {
  type Function = Binding_5c3e82f20871Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2913f06f02abFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::render::ModelRenderer,
  *mut crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams2,
  *mut crate::native::client::graphics::render::Material,
  u32
) -> *mut u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2913f06f02ab {
  type Function = Binding_2913f06f02abFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2154bbbb478cFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::render::RenderTargetManager,
  u32
) -> *mut crate::native::client::graphics::kernel::Texture;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2154bbbb478c {
  type Function = Binding_2154bbbb478cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_97e5954a02c7Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::render::Skeleton, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_97e5954a02c7 {
  type Function = Binding_97e5954a02c7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6a3f77a9ee59Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::render::Skeleton, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6a3f77a9ee59 {
  type Function = Binding_6a3f77a9ee59Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_66bd2545de5dFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::render::Skeleton) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_66bd2545de5d {
  type Function = Binding_66bd2545de5dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_61986d980499Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::render::SkeletonUpdater,
  *mut crate::native::client::graphics::render::Skeleton
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_61986d980499 {
  type Function = Binding_61986d980499Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4eefebb21879Fn = unsafe extern "win64" fn(*mut crate::native::client::graphics::render::Skeleton, f32, *mut crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_sampleandblend_hkasampleblendjob) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4eefebb21879 {
  type Function = Binding_4eefebb21879Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a504e1919c15Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::render::TerrainPlate,
  *mut crate::native::common::math::AxisAlignedBounds
) -> *mut crate::native::common::math::AxisAlignedBounds;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a504e1919c15 {
  type Function = Binding_a504e1919c15Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6a9118e12283Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::render::VerticalFogPlate,
  *mut crate::native::common::math::AxisAlignedBounds
) -> *mut crate::native::common::math::AxisAlignedBounds;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6a9118e12283 {
  type Function = Binding_6a9118e12283Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ef5bfded312aFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::render::WaterPlate,
  *mut crate::native::common::math::AxisAlignedBounds
) -> *mut crate::native::common::math::AxisAlignedBounds;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ef5bfded312a {
  type Function = Binding_ef5bfded312aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b2761219a6e3Fn = unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::BgObject) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b2761219a6e3 {
  type Function = Binding_b2761219a6e3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c0925a2eefa7Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::BgObjectStainBuffer,
  *mut crate::native::client::system::resource::handle::ModelResourceHandle
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c0925a2eefa7 {
  type Function = Binding_c0925a2eefa7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c83fd479edecFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::Camera,
  *mut crate::native::client::graphics::Ray,
  i32,
  i32
) -> *mut crate::native::client::graphics::Ray;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c83fd479edec {
  type Function = Binding_c83fd479edecFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_95edb80877a9Fn = unsafe extern "win64" fn(
  *mut crate::native::common::math::Vector2,
  *mut crate::native::common::math::Vector3
) -> *mut crate::native::common::math::Vector2;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_95edb80877a9 {
  type Function = Binding_95edb80877a9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_09471c71c8aaFn =
  unsafe extern "win64" fn(
    u32,
    *mut crate::native::client::game::character::CustomizeData,
    *mut crate::native::client::game::character::EquipmentModelId,
    u8
  ) -> *mut crate::native::client::graphics::scene::CharacterBase;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_09471c71c8aa {
  type Function = Binding_09471c71c8aaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5ae5e126819bFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::CharacterBase, u32) -> isize;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5ae5e126819b {
  type Function = Binding_5ae5e126819bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_da23291b08d3Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::CharacterBase,
  *mut crate::native::client::system::resource::handle::ModelResourceHandle,
  isize
) -> *mut crate::native::client::graphics::render::Model;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_da23291b08d3 {
  type Function = Binding_da23291b08d3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6adb9b363facFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::CharacterBase) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6adb9b363fac {
  type Function = Binding_6adb9b363facFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0a5aeee6d415Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::CharacterBase, u32, u32) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0a5aeee6d415 {
  type Function = Binding_0a5aeee6d415Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a2778e577ba4Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::CharacterBase,
  *mut crate::native::client::game::character::EquipmentModelId,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a2778e577ba4 {
  type Function = Binding_a2778e577ba4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c3f029bbbce1Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::CharacterBase,
  *mut crate::native::client::game::character::EquipmentModelId,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c3f029bbbce1 {
  type Function = Binding_c3f029bbbce1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4c1716b46852Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::CharacterBase, u8) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4c1716b46852 {
  type Function = Binding_4c1716b46852Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_411d6f98730eFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::CharacterBase, u32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_411d6f98730e {
  type Function = Binding_411d6f98730eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_8256ed90a125Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::CharacterBase,
  *mut crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_8256ed90a125 {
  type Function = Binding_8256ed90a125Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ba05a687cc8cFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::CharacterBase,
  *mut crate::native::client::graphics::render::Model
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ba05a687cc8c {
  type Function = Binding_ba05a687cc8cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6130f79ab847Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::CharacterBase) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6130f79ab847 {
  type Function = Binding_6130f79ab847Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_64272c063730Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::CharacterBase,
  u32,
  *mut crate::native::client::game::character::EquipmentModelId
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_64272c063730 {
  type Function = Binding_64272c063730Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_94722321d3abFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::scene::CharacterBase,
  *mut crate::native::client::graphics::kernel::Texture
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_94722321d3ab {
  type Function = Binding_94722321d3abFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_878e5a5c0faeFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::scene::CharacterBase, u8, u8) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_878e5a5c0fae {
  type Function = Binding_878e5a5c0faeFn;
}
