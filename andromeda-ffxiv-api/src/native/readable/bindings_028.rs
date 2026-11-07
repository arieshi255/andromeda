// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::graphics::kernel::Texture {
  /// Readable binding for `get_row_pitch_f8c817658d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_row_pitch<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_row_pitch_f8c817658d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::kernel::Texture {
  /// Readable binding for `inc_ref_71afdac622`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn inc_ref<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::inc_ref_71afdac622::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::kernel::Texture {
  /// Readable binding for `initialize_contents_6dab33ea76`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn initialize_contents<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::initialize_contents_6dab33ea76::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::kernel::Texture {
  /// Readable binding for `map2d_684b0af8da`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn map2d<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::graphics::kernel::TextureMapResult
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::map2d_684b0af8da::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::kernel::Texture {
  /// Readable binding for `map2d_array_6a84a77949`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn map2d_array<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: *mut crate::native::client::graphics::kernel::TextureMapResult
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::map2d_array_6a84a77949::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::graphics::kernel::Texture {
  /// Readable binding for `map3d_1998b5c478`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn map3d<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::graphics::kernel::TextureMapResult
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::map3d_1998b5c478::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::kernel::Texture {
  /// Readable binding for `map_cube_c3aeb7692a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn map_cube<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: *mut crate::native::client::graphics::kernel::TextureMapResult
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::map_cube_c3aeb7692a::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::graphics::kernel::Texture {
  /// Readable binding for `map_cube_array_0c96947f28`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn map_cube_array<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u32,
    arg3: *mut crate::native::client::graphics::kernel::TextureMapResult
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::map_cube_array_0c96947f28::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::graphics::kernel::Texture {
  /// Readable binding for `unmap2d_a3d6f603c6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn unmap2d<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::unmap2d_a3d6f603c6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::kernel::Texture {
  /// Readable binding for `unmap2d_array_01157e28a1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn unmap2d_array<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::unmap2d_array_01157e28a1::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::kernel::Texture {
  /// Readable binding for `unmap3d_adb5e334a1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn unmap3d<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::unmap3d_adb5e334a1::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::kernel::Texture {
  /// Readable binding for `unmap_cube_67e760bbe8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn unmap_cube<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::unmap_cube_67e760bbe8::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::kernel::Texture {
  /// Readable binding for `unmap_cube_array_3a9a673507`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn unmap_cube_array<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::unmap_cube_array_3a9a673507::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::graphics::physics::BonePhysicsModule {
  /// Readable binding for `create_job_data_d4c669fbe0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_job_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::physics::BonePhysicsUpdater
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::create_job_data_d4c669fbe0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::physics::BonePhysicsModule {
  /// Readable binding for `get_force_override_simulation_time_ced5616fcf`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_force_override_simulation_time<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::get_force_override_simulation_time_ced5616fcf::<P>(context) }
  }
}
impl crate::native::client::graphics::physics::BonePhysicsModule {
  /// Readable binding for `get_simulation_time_inv_daa82067c8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_simulation_time_inv<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_simulation_time_inv_daa82067c8::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::physics::BonePhysicsModule {
  /// Readable binding for `get_simulation_time_2bf390976f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_simulation_time<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_simulation_time_2bf390976f::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::physics::BonePhysicsModule {
  /// Readable binding for `initialize_1f79d62161`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn initialize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::render::Skeleton
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::initialize_1f79d62161::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::physics::BonePhysicsModule {
  /// Readable binding for `load_a3f3a0682c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::resource::handle::BonePhysicsResourceHandle,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::load_a3f3a0682c::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::physics::BonePhysicsUpdater {
  /// Readable binding for `bone_simulator_task_d511f8de78`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn bone_simulator_task<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::physics::bone_physics_updater_members::UpdateBoneSimulatorJobData
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::bone_simulator_task_d511f8de78::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::physics::BonePhysicsUpdater {
  /// Readable binding for `collision_object_task_0243f6aab9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn collision_object_task<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::physics::bone_physics_updater_members::CollisionObjectJobData
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::collision_object_task_0243f6aab9::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::physics::BoneSimulator {
  /// Readable binding for `clear_skeleton_9758da971e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn clear_skeleton<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::clear_skeleton_9758da971e::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::physics::BoneSimulator {
  /// Readable binding for `ctor_f46fe42f7d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::graphics::physics::BoneSimulator,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_f46fe42f7d::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::physics::BoneSimulator {
  /// Readable binding for `dtor_3b5f7a06cb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::graphics::physics::BoneSimulator,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_3b5f7a06cb::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::physics::BoneSimulator {
  /// Readable binding for `finalizer_5376ce1df5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn finalizer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::finalizer_5376ce1df5::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::physics::BoneSimulator {
  /// Readable binding for `reset_b93596e247`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_b93596e247::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::physics::BoneSimulator {
  /// Readable binding for `set_skeleton_16214e0e4f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_skeleton<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::render::Skeleton
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_skeleton_16214e0e4f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::physics::BoneSimulator {
  /// Readable binding for `update_cf98e41a19`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::physics::BonePhysicsModule
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_cf98e41a19::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::physics::BoneSimulator {
  /// Readable binding for `update_without_integration_04c5cc4b6d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_without_integration<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::physics::BonePhysicsModule
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_without_integration_04c5cc4b6d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::physics::CollisionCapsule {
  /// Readable binding for `ctor_327fe0cfce`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::graphics::physics::CollisionCapsule,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_327fe0cfce::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::physics::CollisionEllipsoid {
  /// Readable binding for `ctor_ab92365d88`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::graphics::physics::CollisionEllipsoid,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_ab92365d88::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::physics::CollisionNormalPlane {
  /// Readable binding for `ctor_2b003dfd3f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::graphics::physics::CollisionNormalPlane,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_2b003dfd3f::<P>(receiver, context) }
  }
}
