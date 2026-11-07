// Generated from accepted wrapper signatures; do not edit.
impl crate::native::component::gui::AtkTextNode {
  /// Readable binding for `set_number_acf449b68d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_number<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8,
    arg2: u8,
    arg3: u8,
    arg4: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_number_acf449b68d::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::component::gui::AtkTexture {
  /// Readable binding for `ctor_d0459813e0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::component::gui::AtkTexture, crate::native::support::CallError> {
    unsafe { Self::ctor_d0459813e0::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkTexture {
  /// Readable binding for `destroy_90b141372b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn destroy<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::destroy_90b141372b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkTexture {
  /// Readable binding for `get_kernel_texture_ca338d5f7d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_kernel_texture<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::graphics::kernel::Texture, crate::native::support::CallError>
  {
    unsafe { Self::get_kernel_texture_ca338d5f7d::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkTexture {
  /// Readable binding for `get_load_state_8901b4aec9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_load_state<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_load_state_8901b4aec9::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkTexture {
  /// Readable binding for `get_texture_height_b99dc8eeba`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_texture_height<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_texture_height_b99dc8eeba::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkTexture {
  /// Readable binding for `get_texture_width_0e4d3e71f4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_texture_width<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_texture_width_0e4d3e71f4::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkTexture {
  /// Readable binding for `is_texture_ready_917f39ecae`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_texture_ready<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_texture_ready_917f39ecae::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkTexture {
  /// Readable binding for `release_texture_f581e14f07`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn release_texture<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::release_texture_f581e14f07::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkTextureResourceManager {
  /// Readable binding for `unload_texture_62c32cbb55`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn unload_texture<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::unload_texture_62c32cbb55::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkTimeline {
  /// Readable binding for `update_child_timelines_c8cad30123`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_child_timelines<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_child_timelines_c8cad30123::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkTimer {
  /// Readable binding for `ctor_2b221f80a1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::component::gui::AtkTimer, crate::native::support::CallError> {
    unsafe { Self::ctor_2b221f80a1::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkTimer {
  /// Readable binding for `dtor_3fa306fdd2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::component::gui::AtkTimer, crate::native::support::CallError> {
    unsafe { Self::dtor_3fa306fdd2::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkTimer {
  /// Readable binding for `start_b482d71fc8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn start<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::start_b482d71fc8::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkTimerHolder {
  /// Readable binding for `register_timer_654c61482b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn register_timer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkTimer
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::register_timer_654c61482b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::atk_tooltip_manager_members::AtkTooltipArgs {
  /// Readable binding for `ctor_ffade75fcf`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::component::gui::atk_tooltip_manager_members::AtkTooltipArgs,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_ffade75fcf::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkTooltipManager {
  /// Readable binding for `detach_tooltip_63a2aa4cd6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn detach_tooltip<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkResNode
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::detach_tooltip_63a2aa4cd6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkTooltipManager {
  /// Readable binding for `detach_tooltip_by_addon_id_1c38c2dccc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn detach_tooltip_by_addon_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::detach_tooltip_by_addon_id_1c38c2dccc::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkTooltipManager {
  /// Readable binding for `hide_tooltip_cde7a0e0b1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn hide_tooltip<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::hide_tooltip_cde7a0e0b1::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkUIColorHolder {
  /// Readable binding for `get_color_9bdf5bbc4e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_color<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_color_9bdf5bbc4e::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkUIColorHolder {
  /// Readable binding for `set_active_color_theme_type_9bf3831e8f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_active_color_theme_type<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_active_color_theme_type_9bf3831e8f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `bind_timeline_426b20138a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn bind_timeline<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u8,
    arg1: *mut crate::native::component::gui::AtkUldObjectInfo,
    arg2: *mut u8,
    arg3: *mut crate::native::component::gui::AtkTimelineManager
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::bind_timeline_426b20138a::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `create_atk_component_c9a6b2b9ac`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_atk_component<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkComponentBase, crate::native::support::CallError> {
    unsafe { Self::create_atk_component_c9a6b2b9ac::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `create_atk_node_954406bbb8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_atk_node<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkResNode, crate::native::support::CallError> {
    unsafe { Self::create_atk_node_954406bbb8::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `duplicate_component_node_936b2d2e5e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn duplicate_component_node<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkResNode, crate::native::support::CallError> {
    unsafe { Self::duplicate_component_node_936b2d2e5e::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `expand_node_list_size_28dea83e8d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn expand_node_list_size<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::expand_node_list_size_28dea83e8d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `finalizer_adbd5346e1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn finalizer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::finalizer_adbd5346e1::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `get_duplicated_node_d33d69820f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_duplicated_node<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkResNode, crate::native::support::CallError> {
    unsafe { Self::get_duplicated_node_d33d69820f::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `get_node_count_8bffa8e22d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_node_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkResNode
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_node_count_8bffa8e22d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `initialize_resource_renderer_manager_4ff03bc658`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn initialize_resource_renderer_manager<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::initialize_resource_renderer_manager_4ff03bc658::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `read_atk_text_node_data_f565bc5cad`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn read_atk_text_node_data<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkTextNode,
    arg1: *mut u8,
    arg2: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::read_atk_text_node_data_f565bc5cad::<P>(context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `search_node_by_id_37bc2d1de4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn search_node_by_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkResNode, crate::native::support::CallError> {
    unsafe { Self::search_node_by_id_37bc2d1de4::<P>(receiver, context, arg0) }
  }
}
