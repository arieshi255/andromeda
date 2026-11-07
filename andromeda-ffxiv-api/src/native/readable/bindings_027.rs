// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::graphics::IAllocator {
  /// Readable binding for `dtor_ab88484aaf`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::graphics::IAllocator, crate::native::support::CallError> {
    unsafe { Self::dtor_ab88484aaf::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::IAllocator {
  /// Readable binding for `free_e16be109bd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn free<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::free_e16be109bd::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::IAllocator {
  /// Readable binding for `get_size_475f896d6b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_size<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<u64, crate::native::support::CallError> {
    unsafe { Self::get_size_475f896d6b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::IAllocator {
  /// Readable binding for `reallocate_136bbd3421`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reallocate<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: isize,
    arg2: isize
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::reallocate_136bbd3421::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::graphics::kernel::ConstantBuffer {
  /// Readable binding for `load_source_pointer_6016f022e8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_source_pointer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32,
    arg2: u8
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::load_source_pointer_6016f022e8::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::graphics::kernel::Context {
  /// Readable binding for `allocate_command_b47c0da6ec`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn allocate_command<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::allocate_command_b47c0da6ec::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::kernel::Context {
  /// Readable binding for `gather_commands_eebfc31bf1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn gather_commands<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u32,
    arg1: u32,
    arg2: *mut core::ffi::c_void
  ) -> core::result::Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    unsafe { Self::gather_commands_eebfc31bf1::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::graphics::kernel::Context {
  /// Readable binding for `push_back_command_e8858f72b1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn push_back_command<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::push_back_command_e8858f72b1::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::kernel::Context {
  /// Readable binding for `set_render_targets_5f4ce090e6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_render_targets<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut *mut crate::native::client::graphics::kernel::Texture,
    arg2: *mut crate::native::client::graphics::kernel::Texture,
    arg3: i16,
    arg4: i16,
    arg5: i16,
    arg6: i16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_render_targets_5f4ce090e6::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4, arg5, arg6) }
  }
}
impl crate::native::client::graphics::kernel::device_members::CallbackManager {
  /// Readable binding for `add_callback_502f10c11c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_callback<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: Option<unsafe extern "win64" fn(*mut core::ffi::c_void) -> u8>,
    arg1: *mut core::ffi::c_void
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::add_callback_502f10c11c::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::kernel::device_members::CallbackManager {
  /// Readable binding for `execute_callbacks_475eb5a0af`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn execute_callbacks<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::execute_callbacks_475eb5a0af::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::kernel::device_members::CallbackManager {
  /// Readable binding for `remove_callback_bc9af0b415`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn remove_callback<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::remove_callback_bc9af0b415::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// Readable binding for `do_clear_command_c0d28ce4cc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn do_clear_command<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::kernel::RenderCommandClear
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::do_clear_command_c0d28ce4cc::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// Readable binding for `do_clear_command_via_draw_691c4bf8fd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn do_clear_command_via_draw<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::kernel::RenderCommandClear
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::do_clear_command_via_draw_691c4bf8fd::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// Readable binding for `do_set_target_command_eb54365098`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn do_set_target_command<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::kernel::RenderCommandSetTarget
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::do_set_target_command_eb54365098::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// Readable binding for `execute_commands_da8ead6eb5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn execute_commands<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut u32,
    arg2: *mut crate::native::client::graphics::kernel::RenderCommandBufferGroup
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::execute_commands_da8ead6eb5::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// Readable binding for `preprocess_commands_a0180a64b7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn preprocess_commands<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::kernel::RenderCommandBufferGroup,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::preprocess_commands_a0180a64b7::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// Readable binding for `process_commands_c8f6fe0282`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_commands<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::kernel::RenderCommandBufferGroup,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_commands_c8f6fe0282::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// Readable binding for `set_default_state_6e53c45dbe`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_default_state<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_default_state_6e53c45dbe::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// Readable binding for `set_multi_viewports_aec1c51f34`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_multi_viewports<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::common::math::IntRectangle,
    arg2: *mut f32,
    arg3: *mut f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_multi_viewports_aec1c51f34::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// Readable binding for `set_pixel_shader_481d77a0b4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_pixel_shader<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::kernel::PixelShader,
    arg1: *mut *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_pixel_shader_481d77a0b4::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// Readable binding for `set_vertex_shader_ee4ebc54b6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_vertex_shader<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::kernel::VertexShader,
    arg1: *mut *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_vertex_shader_ee4ebc54b6::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::kernel::ImmediateContext {
  /// Readable binding for `set_viewport_0c84f0f2ad`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_viewport<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::IntRectangle,
    arg1: f32,
    arg2: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_viewport_0c84f0f2ad::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::graphics::kernel::Notifier {
  /// Readable binding for `begin_frame_acb42f383c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn begin_frame<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::begin_frame_acb42f383c::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::kernel::Notifier {
  /// Readable binding for `end_frame_dd04dd1a9a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn end_frame<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::end_frame_dd04dd1a9a::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::kernel::Notifier {
  /// Readable binding for `link_8431ad4e0d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn link<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::link_8431ad4e0d::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::kernel::Notifier {
  /// Readable binding for `list_head_a20e2eed41`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn list_head<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::list_head_a20e2eed41::<P>(context) }
  }
}
impl crate::native::client::graphics::kernel::Notifier {
  /// Readable binding for `unlink_dafdad8c05`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn unlink<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::unlink_dafdad8c05::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::kernel::NotifierBase {
  /// Readable binding for `dtor_23dd9ea362`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::graphics::kernel::NotifierBase, crate::native::support::CallError>
  {
    unsafe { Self::dtor_23dd9ea362::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::kernel::SwapChain {
  /// Readable binding for `present_3aa8c6e4b6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn present<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::present_3aa8c6e4b6::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::kernel::Texture {
  /// Readable binding for `dec_ref_d3f54ef951`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dec_ref<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::dec_ref_d3f54ef951::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::kernel::Texture {
  /// Readable binding for `get_depth_pitch_4420b14619`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_depth_pitch<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_depth_pitch_4420b14619::<P>(receiver, context, arg0) }
  }
}
