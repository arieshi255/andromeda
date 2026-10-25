// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BoneCollisions {
    #[doc = "source-name: BoneCollision_1"]
    pub bone_collision_1: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_physics_collisionbase,
    #[doc = "source-name: BoneCollision_2"]
    pub bone_collision_2: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_physics_collisionbase,
    #[doc = "source-name: BoneCollision_3"]
    pub bone_collision_3: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_physics_collisionbase,
    #[doc = "source-name: BoneCollision_4"]
    pub bone_collision_4: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_physics_collisionbase,
    #[doc = "source-name: BoneCollision_5"]
    pub bone_collision_5: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_physics_collisionbase,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BonePhysicsModule {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: SkeletonWorldMatrix"]
  pub skeleton_world_matrix: crate::native::common::math::Matrix4x4,
  #[doc = "source-name: SkeletonInvWorldMatrix"]
  pub skeleton_inv_world_matrix: crate::native::common::math::Matrix4x4,
  #[doc = "source-name: WindScale"]
  pub wind_scale: f32,
  #[doc = "source-name: WindVariation"]
  pub wind_variation: f32,
  #[doc = "source-name: Skeleton"]
  pub skeleton: *mut crate::native::client::graphics::render::Skeleton,
  #[doc = "source-name: BoneSimulators"]
  pub bone_simulators: crate::native::client::graphics::physics::BoneSimulators,
  #[doc = "source-name: BoneCollisions"]
  pub bone_collisions: crate::native::client::graphics::physics::BoneCollisions,
  #[doc = "source-name: _bonePhysicsResourceHandles"]
  pub _bone_physics_resource_handles:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_resourcehandle; 5],
  #[doc = "source-name: FrameDeltaTime"]
  pub frame_delta_time: f32,
  pub __pad_1: [u8; 956],
  #[doc = "source-name: OverrideSimulationTime"]
  pub override_simulation_time: f32,
  pub __pad_2: [u8; 12],
  #[doc = "source-name: UseOverrideSimulationTime"]
  pub use_override_simulation_time: u8,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BoneSimulators {
    #[doc = "source-name: BoneSimulator_1"]
    pub bone_simulator_1: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_physics_bonesimulator,
    #[doc = "source-name: BoneSimulator_2"]
    pub bone_simulator_2: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_physics_bonesimulator,
    #[doc = "source-name: BoneSimulator_3"]
    pub bone_simulator_3: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_physics_bonesimulator,
    #[doc = "source-name: BoneSimulator_4"]
    pub bone_simulator_4: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_physics_bonesimulator,
    #[doc = "source-name: BoneSimulator_5"]
    pub bone_simulator_5: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_physics_bonesimulator,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::physics::BonePhysicsModule {
  /// source-name: CreateJobData
  /// Generated native callable for CreateJobData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_job_data_d4c669fbe0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    updater: *mut crate::native::client::graphics::physics::BonePhysicsUpdater
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d4c669fbe0ea>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::physics::BonePhysicsUpdater
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, updater) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::physics::BonePhysicsModule {
  /// source-name: GetForceOverrideSimulationTime
  /// Generated static data accessor for GetForceOverrideSimulationTime.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn get_force_override_simulation_time_ced5616fcf<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_ced5616fcf4b>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::physics::BonePhysicsModule {
  /// source-name: GetSimulationTimeInv
  /// Generated native callable for GetSimulationTimeInv.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_simulation_time_inv_daa82067c8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<f32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_daa82067c88f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> f32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::physics::BonePhysicsModule {
  /// source-name: GetSimulationTime
  /// Generated native callable for GetSimulationTime.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_simulation_time_2bf390976f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<f32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2bf390976f9a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> f32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::physics::BonePhysicsModule {
  /// source-name: Initialize
  /// Generated native callable for Initialize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn initialize_1f79d62161<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    skeleton: *mut crate::native::client::graphics::render::Skeleton
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1f79d621619c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::render::Skeleton
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, skeleton) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::physics::BonePhysicsModule {
  /// source-name: Load
  /// Generated native callable for Load.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_a3f3a0682c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    handle: *mut crate::native::client::system::resource::handle::BonePhysicsResourceHandle,
    resource_index: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a3f3a0682c58>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::resource::handle::BonePhysicsResourceHandle,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, handle, resource_index) });
    }
  }
}