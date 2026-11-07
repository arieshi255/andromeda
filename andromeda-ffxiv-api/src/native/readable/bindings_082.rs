// Generated from accepted wrapper signatures; do not edit.
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_scale_17b60af06c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_scale<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_scale_17b60af06c::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_size_510a3d56ed`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_size<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u16,
    arg1: *mut u16,
    arg2: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get_size_510a3d56ed::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_text_node_by_id_6c5cc56fd6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_text_node_by_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::component::gui::AtkTextNode, crate::native::support::CallError> {
    unsafe { Self::get_text_node_by_id_6c5cc56fd6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_unit_base_for_focus_05a6a8b4d9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_unit_base_for_focus<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::component::gui::AtkUnitBase, crate::native::support::CallError> {
    unsafe { Self::get_unit_base_for_focus_05a6a8b4d9::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_window_bounds_5fdb1d3e67`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_window_bounds<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::Bounds
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get_window_bounds_5fdb1d3e67::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_x_5261e1d578`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_x<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i16, crate::native::support::CallError> {
    unsafe { Self::get_x_5261e1d578::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `get_y_157558b396`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_y<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i16, crate::native::support::CallError> {
    unsafe { Self::get_y_157558b396::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `handle_back_button_input_345e6506d4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_back_button_input<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::handle_back_button_input_345e6506d4::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `handle_cursor_type_change_1228173f95`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_cursor_type_change<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::handle_cursor_type_change_1228173f95::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `handle_custom_input_bc0ada2529`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_custom_input<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::atk_event_data_members::AtkInputData
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::handle_custom_input_bc0ada2529::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `handle_d_pad_input_45bab40fc1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_d_pad_input<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::handle_d_pad_input_45bab40fc1::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `hide_648f5ffb8a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn hide<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::hide_648f5ffb8a::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `hide2_61afed5b18`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn hide2<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::hide2_61afed5b18::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `initialize_b1b8f47102`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn initialize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::initialize_b1b8f47102::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `is_fully_loaded_514922f453`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_fully_loaded<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_fully_loaded_514922f453::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `load_uld_resource_handle_3e8d42399c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_uld_resource_handle<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::load_uld_resource_handle_3e8d42399c::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `move_delta_7c6586ad7f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn move_delta<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut i16,
    arg1: *mut i16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::move_delta_7c6586ad7f::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `on_config_loaded_835a8cd8f6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_config_loaded<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_config_loaded_835a8cd8f6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `on_focus_change_6304efde2e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_focus_change<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_focus_change_6304efde2e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `on_mouse_out_716523193b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_mouse_out<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_mouse_out_716523193b::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `on_mouse_over_9c96b961b8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_mouse_over<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_mouse_over_9c96b961b8::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `on_move_df762109f5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_move<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_move_df762109f5::<P>(receiver, context) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `on_refresh_4351585956`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_refresh<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::component::gui::AtkValue
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::on_refresh_4351585956::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `on_requested_update_10a553b57b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_requested_update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut *mut crate::native::component::gui::NumberArrayData,
    arg1: *mut *mut crate::native::component::gui::StringArrayData
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_requested_update_10a553b57b::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `on_screen_size_change_9a575b7b9c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_screen_size_change<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_screen_size_change_9a575b7b9c::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `on_setup_0f4d339400`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_setup<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::component::gui::AtkValue
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_setup_0f4d339400::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `open_f8badcf1e6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::open_f8badcf1e6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `play_sound_effect_a44e4d0e6a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn play_sound_effect<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::play_sound_effect_a44e4d0e6a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `set_alpha_8a202a2a8f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_alpha_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_alpha_8a202a2a8f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `set_atk_values_b203684f52`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_atk_values_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::component::gui::AtkValue
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_atk_values_b203684f52::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `set_close_transition_405de7ea55`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_close_transition<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32,
    arg1: i16,
    arg2: i16,
    arg3: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_close_transition_405de7ea55::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::component::gui::AtkUnitBase {
  /// Readable binding for `set_component_focus_node_7996753c80`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_component_focus_node_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkComponentBase
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_component_focus_node_7996753c80::<P>(receiver, context, arg0) }
  }
}
