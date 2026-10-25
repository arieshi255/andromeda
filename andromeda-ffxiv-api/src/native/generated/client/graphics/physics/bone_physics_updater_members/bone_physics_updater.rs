// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CollisionObjectJobData {
  #[doc = "source-name: CollisionObject"]
  pub collision_object: *mut crate::native::client::graphics::physics::CollisionBase
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct UpdateBoneSimulatorJobData {
  #[doc = "source-name: BoneSimulator"]
  pub bone_simulator: *mut crate::native::client::graphics::physics::BoneSimulator,
  #[doc = "source-name: BonePhysicsModule"]
  pub bone_physics_module: *mut crate::native::client::graphics::physics::BonePhysicsModule
}
