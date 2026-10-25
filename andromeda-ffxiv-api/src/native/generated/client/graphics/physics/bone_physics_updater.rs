// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BonePhysicsUpdater {
  pub __pad_0: [u8; 32],
  #[doc = "source-name: CollisionObjectJob"]
  pub collision_object_job: crate::native::client::graphics::JobSystem,
  #[doc = "source-name: BoneSimulatorJob"]
  pub bone_simulator_job: crate::native::client::graphics::JobSystem,
  #[doc = "source-name: TransformUpdaterJob"]
  pub transform_updater_job: crate::native::client::graphics::JobSystem,
  #[doc = "source-name: Enabled"]
  pub enabled: u8,
  #[doc = "source-name: LastUpdateState"]
  pub last_update_state: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::physics::BonePhysicsUpdater {
  /// source-name: BoneSimulatorTask
  /// Generated native callable for BoneSimulatorTask.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn bone_simulator_task_d511f8de78<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    data: *mut crate::native::client::graphics::physics::bone_physics_updater_members::UpdateBoneSimulatorJobData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d511f8de78f0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::physics::bone_physics_updater_members::UpdateBoneSimulatorJobData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, data) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::physics::BonePhysicsUpdater {
  /// source-name: CollisionObjectTask
  /// Generated native callable for CollisionObjectTask.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn collision_object_task_0243f6aab9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    data: *mut crate::native::client::graphics::physics::bone_physics_updater_members::CollisionObjectJobData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0243f6aab985>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::physics::bone_physics_updater_members::CollisionObjectJobData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, data) });
    }
  }
}