//! Generated raw Win64 hook function aliases and marker associations.
#![allow(non_camel_case_types, dead_code)]

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d4c669fbe0eaFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::physics::BonePhysicsModule,
  *mut crate::native::client::graphics::physics::BonePhysicsUpdater
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d4c669fbe0ea {
  type Function = Binding_d4c669fbe0eaFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_daa82067c88fFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::physics::BonePhysicsModule) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_daa82067c88f {
  type Function = Binding_daa82067c88fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2bf390976f9aFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::physics::BonePhysicsModule) -> f32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2bf390976f9a {
  type Function = Binding_2bf390976f9aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_1f79d621619cFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::physics::BonePhysicsModule,
  *mut crate::native::client::graphics::render::Skeleton
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_1f79d621619c {
  type Function = Binding_1f79d621619cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_a3f3a0682c58Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::physics::BonePhysicsModule,
  *mut crate::native::client::system::resource::handle::BonePhysicsResourceHandle,
  u32
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_a3f3a0682c58 {
  type Function = Binding_a3f3a0682c58Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d511f8de78f0Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::physics::BonePhysicsUpdater,
  *mut crate::native::client::graphics::physics::bone_physics_updater_members::UpdateBoneSimulatorJobData
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d511f8de78f0 {
  type Function = Binding_d511f8de78f0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_0243f6aab985Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::physics::BonePhysicsUpdater,
  *mut crate::native::client::graphics::physics::bone_physics_updater_members::CollisionObjectJobData
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_0243f6aab985 {
  type Function = Binding_0243f6aab985Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_9758da971ee9Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::physics::BoneSimulator) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_9758da971ee9 {
  type Function = Binding_9758da971ee9Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f46fe42f7d5aFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::graphics::physics::BoneSimulator
  ) -> *mut crate::native::client::graphics::physics::BoneSimulator;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f46fe42f7d5a {
  type Function = Binding_f46fe42f7d5aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_3b5f7a06cb05Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::graphics::physics::BoneSimulator,
    u8
  ) -> *mut crate::native::client::graphics::physics::BoneSimulator;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_3b5f7a06cb05 {
  type Function = Binding_3b5f7a06cb05Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_5376ce1df5b7Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::physics::BoneSimulator) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_5376ce1df5b7 {
  type Function = Binding_5376ce1df5b7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_b93596e247c1Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::physics::BoneSimulator) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_b93596e247c1 {
  type Function = Binding_b93596e247c1Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_16214e0e4f1eFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::physics::BoneSimulator,
  *mut crate::native::client::graphics::render::Skeleton
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_16214e0e4f1e {
  type Function = Binding_16214e0e4f1eFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_cf98e41a19c0Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::physics::BoneSimulator,
  *mut crate::native::client::graphics::physics::BonePhysicsModule
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_cf98e41a19c0 {
  type Function = Binding_cf98e41a19c0Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_04c5cc4b6d86Fn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::physics::BoneSimulator,
  *mut crate::native::client::graphics::physics::BonePhysicsModule
) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_04c5cc4b6d86 {
  type Function = Binding_04c5cc4b6d86Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_327fe0cfcee8Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::graphics::physics::CollisionCapsule
  ) -> *mut crate::native::client::graphics::physics::CollisionCapsule;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_327fe0cfcee8 {
  type Function = Binding_327fe0cfcee8Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_ab92365d8814Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::graphics::physics::CollisionEllipsoid
  ) -> *mut crate::native::client::graphics::physics::CollisionEllipsoid;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_ab92365d8814 {
  type Function = Binding_ab92365d8814Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_2b003dfd3f2aFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::graphics::physics::CollisionNormalPlane
  ) -> *mut crate::native::client::graphics::physics::CollisionNormalPlane;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_2b003dfd3f2a {
  type Function = Binding_2b003dfd3f2aFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d0b87251d8e5Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::graphics::physics::CollisionSphere
  ) -> *mut crate::native::client::graphics::physics::CollisionSphere;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d0b87251d8e5 {
  type Function = Binding_d0b87251d8e5Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_14d878abd843Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::graphics::physics::CollisionThreePointPlane
  ) -> *mut crate::native::client::graphics::physics::CollisionThreePointPlane;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_14d878abd843 {
  type Function = Binding_14d878abd843Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_d3a033d1682fFn =
  unsafe extern "win64" fn(
    *mut crate::native::client::graphics::physics::ConstraintAttract
  ) -> *mut crate::native::client::graphics::physics::ConstraintAttract;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_d3a033d1682f {
  type Function = Binding_d3a033d1682fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_35b17aa5f432Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::graphics::physics::ConstraintBase,
    u8
  ) -> *mut crate::native::client::graphics::physics::ConstraintBase;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_35b17aa5f432 {
  type Function = Binding_35b17aa5f432Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f03c66878419Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::physics::ConstraintBase) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f03c66878419 {
  type Function = Binding_f03c66878419Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_f08b9a0454acFn = unsafe extern "win64" fn(
  *mut crate::native::client::graphics::physics::ConstraintBase,
  *mut crate::native::client::graphics::render::Skeleton
) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_f08b9a0454ac {
  type Function = Binding_f08b9a0454acFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_af8fbf481318Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::graphics::physics::ConstraintPin
  ) -> *mut crate::native::client::graphics::physics::ConstraintPin;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_af8fbf481318 {
  type Function = Binding_af8fbf481318Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c0bdedee29a4Fn =
  unsafe extern "win64" fn(
    *mut crate::native::client::graphics::physics::ConstraintSpring
  ) -> *mut crate::native::client::graphics::physics::ConstraintSpring;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c0bdedee29a4 {
  type Function = Binding_c0bdedee29a4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_c36c0f1ccec7Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::post_effect::PostEffectColorFilterDarkBlend) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_c36c0f1ccec7 {
  type Function = Binding_c36c0f1ccec7Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_fbf300b8dc9fFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::post_effect::PostEffectPart) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_fbf300b8dc9f {
  type Function = Binding_fbf300b8dc9fFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_23889f21cc53Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::post_effect::PostEffectPart) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_23889f21cc53 {
  type Function = Binding_23889f21cc53Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_46ada289c6e4Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::post_effect::PostEffectPart) -> u8;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_46ada289c6e4 {
  type Function = Binding_46ada289c6e4Fn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_de3f0502f54cFn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::ReferencedClassBase) -> ();
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_de3f0502f54c {
  type Function = Binding_de3f0502f54cFn;
}

#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
pub type Binding_92529a1195e1Fn =
  unsafe extern "win64" fn(*mut crate::native::client::graphics::ReferencedClassBase) -> i32;
#[cfg(all(target_arch = "x86_64", target_os = "windows"))]
unsafe impl andromeda_native::support::HookBinding for crate::native::binding_metadata::Binding_92529a1195e1 {
  type Function = Binding_92529a1195e1Fn;
}
