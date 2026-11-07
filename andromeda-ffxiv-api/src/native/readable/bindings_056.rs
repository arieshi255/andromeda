// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `get_animation_time_6b94465615`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_animation_time<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_animation_time_6b94465615::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `import_portrait_data_7db97087a2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn import_portrait_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::ExportedPortraitData
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::import_portrait_data_7db97087a2::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `is_animation_paused_7c18618963`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_animation_paused<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_animation_paused_7c18618963::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `reset_camera_4721e4da36`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_camera<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_camera_4721e4da36::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `reset_eye_direction_e939b0613d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_eye_direction<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_eye_direction_e939b0613d::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `reset_head_direction_ec01e66bf4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_head_direction<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_head_direction_ec01e66bf4::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `set_ambient_lighting_brightness_2eb131fee3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_ambient_lighting_brightness_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_ambient_lighting_brightness_2eb131fee3::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `set_ambient_lighting_color_82013b4585`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_ambient_lighting_color<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_ambient_lighting_color_82013b4585::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `set_background_abc4c22df1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_background<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_background_abc4c22df1::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `set_camera_position_cfcc2148ed`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_camera_position_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::HalfVector4,
    arg1: *mut crate::native::common::math::HalfVector4
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_camera_position_cfcc2148ed::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `set_camera_zoom_16d81d5c4e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_camera_zoom_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_camera_zoom_16d81d5c4e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `set_directional_lighting_angle_2d152d2ff5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_directional_lighting_angle<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16,
    arg1: i16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_directional_lighting_angle_2d152d2ff5::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `set_directional_lighting_brightness_dbbebbeb02`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_directional_lighting_brightness_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_directional_lighting_brightness_dbbebbeb02::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `set_directional_lighting_color_76fe1d2eca`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_directional_lighting_color<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_directional_lighting_color_76fe1d2eca::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `set_expression_78489ed2d5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_expression<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_expression_78489ed2d5::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `set_eye_direction_06bb1051ce`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_eye_direction<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32,
    arg1: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_eye_direction_06bb1051ce::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `set_head_direction_bdc20e7f11`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_head_direction<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32,
    arg1: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_head_direction_bdc20e7f11::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `set_pose_e3d1117d8a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_pose<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_pose_e3d1117d8a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `set_pose_timed_56f27d7aad`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_pose_timed<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_pose_timed_56f27d7aad::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `setup_56309b4fc1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::ui::misc::CharaViewCharacterData,
    arg2: *mut crate::native::client::ui::agent::AgentInterface,
    arg3: i32,
    arg4: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::setup_56309b4fc1::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `toggle_animation_playback_7551e7fec7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn toggle_animation_playback<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::toggle_animation_playback_7551e7fec7::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `toggle_character_visibility_ba484f49c8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn toggle_character_visibility<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::toggle_character_visibility_ba484f49c8::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::CharaViewPortrait {
  /// Readable binding for `toggle_gear_visibility_b0d7a31534`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn toggle_gear_visibility<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8,
    arg2: u8,
    arg3: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::toggle_gear_visibility_b0d7a31534::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::ui::misc::config_module_members::ConfigEventInterface {
  /// Readable binding for `on_config_change_b3d5112d06`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_config_change<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_config_change_b3d5112d06::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::ConfigModule {
  /// Readable binding for `get_value_by_index_0a1d2f5f7a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_value_by_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_value_by_index_0a1d2f5f7a::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::ConfigModule {
  /// Readable binding for `is_value_changed_c4aee7056c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_value_changed<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_value_changed_c4aee7056c::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::ConfigModule {
  /// Readable binding for `register_config_event_5cba4d1ab3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn register_config_event<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::config_module_members::ConfigEventInterface
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::register_config_event_5cba4d1ab3::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::ConfigModule {
  /// Readable binding for `reset_options_by_category_mask_4aa904b16e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_options_by_category_mask<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_options_by_category_mask_4aa904b16e::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::ConfigModule {
  /// Readable binding for `set_value_by_index_5259fb482f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_value_by_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32,
    arg2: i32,
    arg3: u8,
    arg4: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_value_by_index_5259fb482f::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::client::ui::misc::ConfigModule {
  /// Readable binding for `unregister_config_event_e951820e05`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn unregister_config_event<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::misc::config_module_members::ConfigEventInterface
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::unregister_config_event_e951820e05::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::EmoteHistoryModule {
  /// Readable binding for `add_to_favorites_bdf021066c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_to_favorites<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::add_to_favorites_bdf021066c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::EmoteHistoryModule {
  /// Readable binding for `add_to_history_2d18aba23f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_to_history<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::add_to_history_2d18aba23f::<P>(receiver, context, arg0) }
  }
}
