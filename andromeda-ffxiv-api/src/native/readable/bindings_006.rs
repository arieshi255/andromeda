// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::event::EventGPoseController {
  /// Readable binding for `toggle_motion_freeze_6e36ae93c1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn toggle_motion_freeze<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::toggle_motion_freeze_6e36ae93c1::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `cancel_by_player_movement_cecb24052e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn cancel_by_player_movement<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::cancel_by_player_movement_cecb24052e::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `cancel_interaction_310b3f848d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn cancel_interaction<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::cancel_interaction_310b3f848d::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `dtor_bd928eb6b2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::game::event::EventHandler, crate::native::support::CallError>
  {
    unsafe { Self::dtor_bd928eb6b2::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `end_event_bfeaaf56ec`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn end_event<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u32,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::end_event_bfeaaf56ec::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `enter_event_e3b0f08090`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn enter_event<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::enter_event_e3b0f08090::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `get_description_515cc8d4b7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_description<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get_description_515cc8d4b7::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `get_director_todos_cdc620da75`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_director_todos<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_directortodo,
    crate::native::support::CallError
  > {
    unsafe { Self::get_director_todos_cdc620da75::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `get_event_item_id_acf0b23d40`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_event_item_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_event_item_id_acf0b23d40::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `get_massive_pc_content_todos_6357cdc396`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_massive_pc_content_todos<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<
    *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_massivepccontenttodo,
    crate::native::support::CallError
  > {
    unsafe { Self::get_massive_pc_content_todos_6357cdc396::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `get_nameplate_icon_for_object_666a64aa0f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_nameplate_icon_for_object<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_nameplate_icon_for_object_666a64aa0f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `get_recommended_level_bdd834f669`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_recommended_level<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_recommended_level_bdd834f669::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `get_relief_text_670a46a189`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_relief_text<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get_relief_text_670a46a189::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `get_time_remaining_33957d9013`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_time_remaining<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_time_remaining_33957d9013::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `get_title_72c28d68fa`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_title<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get_title_72c28d68fa::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `handle_menu_result_2fee96bcb2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_menu_result<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_menu_result_2fee96bcb2::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `handle_start_or_end_command_0833d91ae1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_start_or_end_command<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_start_or_end_command_0833d91ae1::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `has_timer_51b405fc7c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_timer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_timer_51b405fc7c::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `is_active_8e175ef40d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_active<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_active_8e175ef40d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `process_action_timeline_callback_5c6a22f39b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_action_timeline_callback<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::Character,
    arg1: u16,
    arg2: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_action_timeline_callback_5c6a22f39b::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `process_director_update_efec87c4cf`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_director_update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_director_update_efec87c4cf::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `process_enter_territory_621d6a4b9c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_enter_territory<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_enter_territory_621d6a4b9c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `process_event_scene_task_8802b929d9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_event_scene_task<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::process_event_scene_task_8802b929d9::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `process_event_specific_director_update_7070c1bc57`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_event_specific_director_update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u32,
    arg3: u32,
    arg4: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe {
      Self::process_event_specific_director_update_7070c1bc57::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4)
    }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `process_format_string_callback_4e1e91c718`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_format_string_callback<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: *mut crate::native::client::system::string::Utf8String,
    arg2: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_format_string_callback_4e1e91c718::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `process_yield_6e29494453`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_yield<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16,
    arg1: u8,
    arg2: *mut i32,
    arg3: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_yield_6e29494453::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `queue_action_timeline_callback_d3ba786902`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn queue_action_timeline_callback<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::Character,
    arg1: u16,
    arg2: u64
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::queue_action_timeline_callback_d3ba786902::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `queue_format_string_callback_503c244805`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn queue_format_string_callback<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter,
    arg2: u64
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::queue_format_string_callback_503c244805::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `reset_state_c8a3b79400`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_state<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_state_c8a3b79400::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `should_dismiss_ornament_e0f9f5a3c8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn should_dismiss_ornament<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::should_dismiss_ornament_e0f9f5a3c8::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `update_shared_timeline_state_c9dbb07b15`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_shared_timeline_state<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject,
    arg1: u16,
    arg2: u16,
    arg3: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_shared_timeline_state_c9dbb07b15::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::game::event::EventHandler {
  /// Readable binding for `update_targetable_status_314a910ece`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_targetable_status<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_targetable_status_314a910ece::<P>(receiver, context) }
  }
}
