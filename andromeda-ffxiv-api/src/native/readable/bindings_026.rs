// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::graphics::animation::AnimationController {
  /// Readable binding for `create_animation_control_92f3ed80ee`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_animation_control<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::havok::animation::animation::hkaAnimationBinding,
    arg1: u8,
    arg2: i16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::create_animation_control_92f3ed80ee::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::graphics::animation::AnimationController {
  /// Readable binding for `ease_out_fd6996889b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ease_out<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::ease_out_fd6996889b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::animation::AnimationController {
  /// Readable binding for `set_pap_resource_handle_304a786466`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_pap_resource_handle_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::resource::handle::PartialAnimationPackResourceHandle
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_pap_resource_handle_304a786466::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::animation::AnimationController {
  /// Readable binding for `set_play_params_338fbc27c0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_play_params<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::animation::PlayAnimationParams
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_play_params_338fbc27c0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::animation::AnimationControllerHandle {
  /// Readable binding for `add_controller_014190cdca`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_controller<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::animation::AnimationController
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::add_controller_014190cdca::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::animation::AnimationControllerHandle {
  /// Readable binding for `ease_out_40ae044558`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ease_out<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::ease_out_40ae044558::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::animation::AnimationControllerHandle {
  /// Readable binding for `get_longest_animation_duration_ca968a5786`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_longest_animation_duration<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_longest_animation_duration_ca968a5786::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::animation::AnimationControllerHandle {
  /// Readable binding for `pause_9c00e6a061`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn pause<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::pause_9c00e6a061::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::animation::AnimationControllerHandle {
  /// Readable binding for `remove_controller_34869dce95`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn remove_controller<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::animation::AnimationController
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::remove_controller_34869dce95::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::animation::AnimationControllerHandle {
  /// Readable binding for `set_end_time_ab57622990`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_end_time<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_end_time_ab57622990::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::animation::AnimationControllerHandle {
  /// Readable binding for `set_initial_parameters_c2132ad2bc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_initial_parameters<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::animation::PlayAnimationParams
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_initial_parameters_c2132ad2bc::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::animation::AnimationControllerHandle {
  /// Readable binding for `set_local_time_7577c49833`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_local_time<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_local_time_7577c49833::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::animation::AnimationControllerHandle {
  /// Readable binding for `set_overflow_count_feab01f25c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_overflow_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_overflow_count_feab01f25c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::animation::AnimationControllerHandle {
  /// Readable binding for `set_playback_speed_deecf6a985`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_playback_speed<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_playback_speed_deecf6a985::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::animation::AnimationControllerHandle {
  /// Readable binding for `set_start_time_2d1ef0e423`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_start_time<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_start_time_2d1ef0e423::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::animation::AnimationControllerHandle {
  /// Readable binding for `set_weight_8f49cda818`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_weight<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_weight_8f49cda818::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::animation::AnimationControllerHandle {
  /// Readable binding for `toggle_pause_3a794e842b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn toggle_pause<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::toggle_pause_3a794e842b::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::animation::AnimationControllerHandle {
  /// Readable binding for `unpause_640d24cc5c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn unpause<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::unpause_640d24cc5c::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::animation::IAnimationControllerListener {
  /// Readable binding for `controller_created_73845cd54b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn controller_created<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::animation::AnimationController
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::controller_created_73845cd54b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::animation::IAnimationControllerListener {
  /// Readable binding for `controller_ease_in_finished_6982e24907`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn controller_ease_in_finished<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::animation::AnimationController
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::controller_ease_in_finished_6982e24907::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::animation::IAnimationControllerListener {
  /// Readable binding for `controller_ease_out_finished_9ec7f5a555`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn controller_ease_out_finished<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::animation::AnimationController
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::controller_ease_out_finished_9ec7f5a555::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::animation::IAnimationControllerListener {
  /// Readable binding for `controller_loop_overflow_0048a3a452`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn controller_loop_overflow<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::animation::AnimationController,
    arg1: f32,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::controller_loop_overflow_0048a3a452::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::graphics::animation::IAnimationControllerListener {
  /// Readable binding for `controller_loop_underflow_40a1a86a67`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn controller_loop_underflow<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::animation::AnimationController,
    arg1: f32,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::controller_loop_underflow_40a1a86a67::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::graphics::animation::IAnimationControllerListener {
  /// Readable binding for `controller_stop_deac10690d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn controller_stop<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::animation::AnimationController,
    arg1: *mut crate::native::client::graphics::animation::StopControllerParams
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::controller_stop_deac10690d::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::culling::CullingManager {
  /// Readable binding for `add_occluder_36b0786e5f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_occluder<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::scene::DrawObject
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::add_occluder_36b0786e5f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::culling::CullingManager {
  /// Readable binding for `execute_render_callback_job_11c8287eb7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn execute_render_callback_job<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::culling::culling_manager_members::RenderCallbackJobItem
  ) -> core::result::Result<i64, crate::native::support::CallError> {
    unsafe { Self::execute_render_callback_job_11c8287eb7::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::culling::CullingManager {
  /// Readable binding for `instance_c32e97ff54`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_c32e97ff54::<P>(context) }
  }
}
impl crate::native::client::graphics::culling::CullingManager {
  /// Readable binding for `remove_occluder_3086d3011b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn remove_occluder<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::scene::DrawObject
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::remove_occluder_3086d3011b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::environment::EnvColorFilterParameters {
  /// Readable binding for `build_matrix_180d003aae`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn build_matrix<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::Matrix4x4
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::build_matrix_180d003aae::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::environment::EnvManager {
  /// Readable binding for `instance_b6b0426842`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_b6b0426842::<P>(context) }
  }
}
impl crate::native::client::graphics::IAllocator {
  /// Readable binding for `allocate_5719bf51d8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn allocate<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: isize,
    arg1: isize
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::allocate_5719bf51d8::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::IAllocator {
  /// Readable binding for `cleanup_98fb2a0b8e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn cleanup<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::cleanup_98fb2a0b8e::<P>(receiver, context) }
  }
}
