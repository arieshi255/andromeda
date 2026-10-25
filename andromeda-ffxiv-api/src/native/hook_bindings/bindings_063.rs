//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2bbb8b775f7cFn = unsafe extern "win64" fn(
  *mut crate::native::common::component::bg_collision::Mesh,
  *mut crate::native::interop::framework::Matrix4x4,
  *mut crate::native::interop::framework::Vector3
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2bbb8b775f7c {
  type Function = Binding_2bbb8b775f7cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_7bdd8da17370Fn = unsafe extern "win64" fn(
  *mut crate::native::common::component::bg_collision::Mesh,
  *mut crate::native::common::component::bg_collision::math::AABB
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_7bdd8da17370 {
  type Function = Binding_7bdd8da17370Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2916dfa25747Fn = unsafe extern "win64" fn(
  *mut crate::native::common::component::bg_collision::Mesh
) -> *mut crate::native::interop::framework::Vector3;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2916dfa25747 {
  type Function = Binding_2916dfa25747Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_054cceb379a6Fn = unsafe extern "win64" fn(
  *mut crate::native::common::component::bg_collision::Mesh
) -> *mut crate::native::interop::framework::Vector3;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_054cceb379a6 {
  type Function = Binding_054cceb379a6Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a12356001d8cFn =
  unsafe extern "win64" fn(*mut crate::native::common::component::bg_collision::Mesh) -> u16;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a12356001d8c {
  type Function = Binding_a12356001d8cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e95810abd1adFn =
  unsafe extern "win64" fn(*mut crate::native::common::component::bg_collision::Mesh) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e95810abd1ad {
  type Function = Binding_e95810abd1adFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_e024378de42bFn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::bg_collision::Mesh
  ) -> *mut crate::native::common::component::bg_collision::mesh_members::Primitive;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_e024378de42b {
  type Function = Binding_e024378de42bFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_4cccd9e8ebb8Fn = unsafe extern "win64" fn(
  *mut crate::native::common::component::bg_collision::Mesh,
  *mut crate::native::interop::framework::Matrix4x4,
  *mut crate::native::common::component::bg_collision::RaycastHit,
  *mut crate::native::common::component::bg_collision::RaycastParams
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_4cccd9e8ebb8 {
  type Function = Binding_4cccd9e8ebb8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_28af7e1950caFn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::bg_collision::Object,
    u8
  ) -> *mut crate::native::common::component::bg_collision::Object;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_28af7e1950ca {
  type Function = Binding_28af7e1950caFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5f64c85938cdFn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::bg_collision::Resource,
    u8
  ) -> *mut crate::native::common::component::bg_collision::Resource;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5f64c85938cd {
  type Function = Binding_5f64c85938cdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_779f5477c50aFn =
  unsafe extern "win64" fn(*mut crate::native::common::component::bg_collision::Resource) -> *mut u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_779f5477c50a {
  type Function = Binding_779f5477c50aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a3e6dbaa53c4Fn =
  unsafe extern "win64" fn(*mut crate::native::common::component::bg_collision::Resource) -> u32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a3e6dbaa53c4 {
  type Function = Binding_a3e6dbaa53c4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0cb55a1007feFn =
  unsafe extern "win64" fn(*mut crate::native::common::component::bg_collision::Resource) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0cb55a1007fe {
  type Function = Binding_0cb55a1007feFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_64bfef36192dFn =
  unsafe extern "win64" fn(*mut crate::native::common::component::bg_collision::Resource) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_64bfef36192d {
  type Function = Binding_64bfef36192dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_909fbf0ab35fFn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::bg_collision::SceneManager,
    u8
  ) -> *mut crate::native::common::component::bg_collision::SceneManager;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_909fbf0ab35f {
  type Function = Binding_909fbf0ab35fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_277bd88c1699Fn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::bg_collision::SceneWrapper,
    u64,
    *mut crate::native::interop::framework::Vector3,
    *mut crate::native::interop::framework::Vector3,
    *mut crate::native::interop::framework::Vector3
  ) -> *mut crate::native::common::component::bg_collision::ColliderBox;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_277bd88c1699 {
  type Function = Binding_277bd88c1699Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_09b28b62acd2Fn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::bg_collision::SceneWrapper,
    u64,
    *mut crate::native::interop::framework::Vector3,
    *mut crate::native::interop::framework::Vector3,
    *mut crate::native::interop::framework::Vector3
  ) -> *mut crate::native::common::component::bg_collision::ColliderCylinder;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_09b28b62acd2 {
  type Function = Binding_09b28b62acd2Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cea4d491a890Fn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::bg_collision::SceneWrapper,
    u64,
    *mut u8,
    u8,
    *mut crate::native::interop::framework::Vector3,
    *mut crate::native::interop::framework::Vector3,
    *mut crate::native::interop::framework::Vector3
  ) -> *mut crate::native::common::component::bg_collision::ColliderMesh;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cea4d491a890 {
  type Function = Binding_cea4d491a890Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0bb8fdc30777Fn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::bg_collision::SceneWrapper,
    u64,
    *mut crate::native::interop::framework::Vector3,
    *mut crate::native::interop::framework::Vector3,
    *mut crate::native::interop::framework::Vector3
  ) -> *mut crate::native::common::component::bg_collision::ColliderMesh;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0bb8fdc30777 {
  type Function = Binding_0bb8fdc30777Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_94c1a0bf203eFn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::bg_collision::SceneWrapper,
    u64,
    *mut crate::native::interop::framework::Vector3,
    *mut crate::native::interop::framework::Vector3,
    *mut crate::native::interop::framework::Vector3
  ) -> *mut crate::native::common::component::bg_collision::ColliderPlane;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_94c1a0bf203e {
  type Function = Binding_94c1a0bf203eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_076bd7066994Fn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::bg_collision::SceneWrapper,
    u64,
    *mut crate::native::interop::framework::Vector3,
    *mut crate::native::interop::framework::Vector3,
    *mut crate::native::interop::framework::Vector3
  ) -> *mut crate::native::common::component::bg_collision::ColliderPlane;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_076bd7066994 {
  type Function = Binding_076bd7066994Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b52efc285635Fn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::bg_collision::SceneWrapper,
    u64,
    *mut crate::native::interop::framework::Vector3,
    *mut crate::native::interop::framework::Vector3,
    *mut crate::native::interop::framework::Vector3
  ) -> *mut crate::native::common::component::bg_collision::ColliderSphere;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b52efc285635 {
  type Function = Binding_b52efc285635Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cd897169789eFn =
  unsafe extern "win64" fn(
    *mut crate::native::common::component::bg_collision::SceneWrapper,
    u64,
    *mut u8,
    u8
  ) -> *mut crate::native::common::component::bg_collision::ColliderStreamed;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cd897169789e {
  type Function = Binding_cd897169789eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2752bd989857Fn =
  unsafe extern "win64" fn(*mut crate::native::common::component::bg_collision::SceneWrapper) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2752bd989857 {
  type Function = Binding_2752bd989857Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_82da705de974Fn = unsafe extern "win64" fn(
  *mut crate::native::common::component::bg_collision::SceneWrapper,
  *mut core::ffi::c_void,
  u64,
  *mut crate::native::common::component::bg_collision::RaycastMaterialFilter,
  *mut crate::native::interop::framework::Vector3,
  *mut crate::native::interop::framework::Vector3,
  f32
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_82da705de974 {
  type Function = Binding_82da705de974Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_84dd94b08e4cFn = unsafe extern "win64" fn(
  *mut crate::native::common::component::bg_collision::SceneWrapper,
  *mut crate::native::common::component::bg_collision::scene_wrapper_members::ColliderList,
  *mut crate::native::interop::framework::Vector3
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_84dd94b08e4c {
  type Function = Binding_84dd94b08e4cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f7b7225f4441Fn = unsafe extern "win64" fn(
  *mut crate::native::common::component::bg_collision::SceneWrapper,
  *mut crate::native::common::component::bg_collision::scene_wrapper_members::ColliderList,
  u64,
  *mut crate::native::interop::framework::Vector3
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f7b7225f4441 {
  type Function = Binding_f7b7225f4441Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a9dce6c5aba3Fn =
  unsafe extern "win64" fn(*mut crate::native::common::component::bg_collision::SceneWrapper) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a9dce6c5aba3 {
  type Function = Binding_a9dce6c5aba3Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cc5f7d43b01dFn = unsafe extern "win64" fn(
  *mut crate::native::common::component::bg_collision::SceneWrapper,
  *mut crate::native::common::component::bg_collision::RaycastHit,
  u64,
  *mut crate::native::common::component::bg_collision::RaycastParams
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cc5f7d43b01d {
  type Function = Binding_cc5f7d43b01dFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_acc51c13db85Fn = unsafe extern "win64" fn(
  *mut crate::native::common::component::bg_collision::SceneWrapper,
  *mut crate::native::common::component::bg_collision::Collider
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_acc51c13db85 {
  type Function = Binding_acc51c13db85Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1c0e58edddbdFn =
  unsafe extern "win64" fn(*mut crate::native::common::component::bg_collision::SceneWrapper, f32, f32, f32, f32) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1c0e58edddbd {
  type Function = Binding_1c0e58edddbdFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_6cc923504f38Fn =
  unsafe extern "win64" fn(*mut crate::native::common::component::bg_collision::SceneWrapper) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_6cc923504f38 {
  type Function = Binding_6cc923504f38Fn;
}
