// Generated from accepted wrapper signatures; do not edit.
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `setup_component_from_uld_resource_handle_52bd293637`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_component_from_uld_resource_handle<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u8,
    arg1: u32,
    arg2: *mut u16,
    arg3: *mut crate::native::component::gui::AtkUldAsset,
    arg4: *mut crate::native::component::gui::AtkUldPartsList,
    arg5: u16,
    arg6: u16,
    arg7: *mut crate::native::component::gui::AtkResourceRendererManager,
    arg8: u8,
    arg9: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe {
      Self::setup_component_from_uld_resource_handle_52bd293637::<P>(
        receiver, context, arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8, arg9
      )
    }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `setup_component_timeline_from_uld_resource_handle_eae8a9f794`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_component_timeline_from_uld_resource_handle<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u8,
    arg1: u32,
    arg2: *mut crate::native::component::gui::AtkTimelineManager,
    arg3: *mut crate::native::component::gui::AtkResNode
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe {
      Self::setup_component_timeline_from_uld_resource_handle_eae8a9f794::<P>(receiver, context, arg0, arg1, arg2, arg3)
    }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `setup_from_uld_resource_handle_20a2e4cf0f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_from_uld_resource_handle<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u8,
    arg1: *mut u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::setup_from_uld_resource_handle_20a2e4cf0f::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `setup_text_ac4b4c3cd3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_text<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::setup_text_ac4b4c3cd3::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `setup_text_recursive_7dc7c17a40`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_text_recursive<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::setup_text_recursive_7dc7c17a40::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `setup_texture_49e6cae5cd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_texture<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::memory::IMemorySpace,
    arg1: *mut crate::native::component::gui::AtkResNode,
    arg2: *mut *mut crate::native::component::gui::AtkUldPartsList,
    arg3: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::setup_texture_49e6cae5cd::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `setup_timeline_from_uld_resource_handle_ba6d0c5b89`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_timeline_from_uld_resource_handle<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::memory::IMemorySpace,
    arg1: *mut u8,
    arg2: *mut u8,
    arg3: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::setup_timeline_from_uld_resource_handle_ba6d0c5b89::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::component::gui::AtkUldManager {
  /// Readable binding for `update_draw_node_list_5a795c1b96`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_draw_node_list<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_draw_node_list_5a795c1b96::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `check_window_collision_at_coords_a7241d8fed`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn check_window_collision_at_coords<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16,
    arg1: i16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::check_window_collision_at_coords_a7241d8fed::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `clear_operation_guide_b28c33ed59`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn clear_operation_guide<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::clear_operation_guide_b28c33ed59::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `close_59c5b45945`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn close<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::close_59c5b45945::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `contains_node_4570c70d95`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn contains_node<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkResNode
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::contains_node_4570c70d95::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `ctor_0ed9c5c971`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::component::gui::AtkUnitBase, crate::native::support::CallError> {
    unsafe { Self::ctor_0ed9c5c971::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `destructor_d6f61f8757`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn destructor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::destructor_d6f61f8757::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `draw_f29b3bfa35`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn draw<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::draw_f29b3bfa35::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `finalizer_007d01a8e9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn finalizer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::finalizer_007d01a8e9::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `fire_callback_3804b1774d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn fire_callback<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::component::gui::AtkValue,
    arg2: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::fire_callback_3804b1774d::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `fire_callback_int_f366ff23b2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn fire_callback_int<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::fire_callback_int_f366ff23b2::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `fire_callback_with_result_25667c4a8c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn fire_callback_with_result<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkValue,
    arg1: u32,
    arg2: *mut crate::native::component::gui::AtkValue
  ) -> core::result::Result<*mut crate::native::component::gui::AtkValue, crate::native::support::CallError> {
    unsafe { Self::fire_callback_with_result_25667c4a8c::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `fire_close_callback_cff959c8dd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn fire_close_callback<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::fire_close_callback_cff959c8dd::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `focus_a395fd1c7a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn focus<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::focus_a395fd1c7a::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_component_button_by_id_d8821dce15`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_component_button_by_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkComponentButton, crate::native::support::CallError>
  {
    unsafe { Self::get_component_button_by_id_d8821dce15::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_component_by_node_id_a2fd53190a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_component_by_node_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkComponentBase, crate::native::support::CallError> {
    unsafe { Self::get_component_by_node_id_a2fd53190a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_component_list_by_id_08c15f5bad`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_component_list_by_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkComponentList, crate::native::support::CallError> {
    unsafe { Self::get_component_list_by_id_08c15f5bad::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_global_ui_scale_c079044cbc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_global_ui_scale<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_global_ui_scale_c079044cbc::<P>(context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_image_node_by_id_ca17546630`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_image_node_by_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkImageNode, crate::native::support::CallError> {
    unsafe { Self::get_image_node_by_id_ca17546630::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_node_by_id_ba11987627`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_node_by_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkResNode, crate::native::support::CallError> {
    unsafe { Self::get_node_by_id_ba11987627::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_position_7717da1a06`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_position<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut i16,
    arg1: *mut i16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get_position_7717da1a06::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_root_bounds_fc3340cbef`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_root_bounds<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::Bounds
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get_root_bounds_fc3340cbef::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_root_node_6626206f47`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_root_node<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::component::gui::AtkResNode, crate::native::support::CallError> {
    unsafe { Self::get_root_node_6626206f47::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_scaled_height_17f384a836`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_scaled_height<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_scaled_height_17f384a836::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_scaled_width_ab0cf87f8a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_scaled_width<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_scaled_width_ab0cf87f8a::<P>(receiver, context, arg0) }
  }
}
