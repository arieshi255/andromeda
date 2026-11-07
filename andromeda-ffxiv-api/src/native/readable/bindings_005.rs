// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::CurrencyManager {
  /// Readable binding for `set_item_data_edd37cfc26`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_item_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i8,
    arg1: u32,
    arg2: u32,
    arg3: u32,
    arg4: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_item_data_edd37cfc26::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::client::game::DomanEnclaveManager {
  /// Readable binding for `instance_7151d9a6c7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_7151d9a6c7::<P>(context) }
  }
}
impl crate::native::client::game::DutyActionManager {
  /// Readable binding for `get_duty_action_id_c72a51fb20`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_duty_action_id<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_duty_action_id_c72a51fb20::<P>(context, arg0) }
  }
}
impl crate::native::client::game::DutyActionManager {
  /// Readable binding for `get_instance_if_ready_cf474e84e8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_instance_if_ready<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::game::DutyActionManager, crate::native::support::CallError> {
    unsafe { Self::get_instance_if_ready_cf474e84e8::<P>(context) }
  }
}
impl crate::native::client::game::event::ActionTimelineCallbackInterface {
  /// Readable binding for `dtor_d33528d9e2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::game::event::ActionTimelineCallbackInterface,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_d33528d9e2::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::ActionTimelineCallbackInterface {
  /// Readable binding for `handle_callback_4271a6942b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_callback<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::Character,
    arg1: u16,
    arg2: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_callback_4271a6942b::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::event::CraftEventHandler {
  /// Readable binding for `end_crafting_mode_ad2ce6e24e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn end_crafting_mode<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::end_crafting_mode_ad2ce6e24e::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::DailyQuestMap {
  /// Readable binding for `calculate_available_quests_af647c2bb8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn calculate_available_quests<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::Character,
    arg1: *mut crate::native::std::helper::red_black_tree_members::std_members::std_pair_members::ffxiv_members::client_members::game_members::event_members::daily_quest_map_members::entry_uint_ffxiv_client_structs_members::std_members::helper_members::pair_key_extractor_members::ffxiv_members::client_members::game_members::event_members::daily_quest_map_members::entry__members::Node__ffxivclientstructs_std_stdpair_uint_ffxivclientstructs_ffxiv_client_game_event_dailyquestmap_entry__uint__ffxivclientstr_b7d16ede,
    arg2: u8,
    arg3: u8,
    arg4: u8,
    arg5: u8,
    arg6: *mut *mut crate::native::client::game::event::QuestEventHandler
  ) -> core::result::Result<i64, crate::native::support::CallError> {
    unsafe {
      Self::calculate_available_quests_af647c2bb8::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4, arg5, arg6)
    }
  }
}
impl crate::native::client::game::event::Director {
  /// Readable binding for `populate_map_markers_33a37025e8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn populate_map_markers<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_mapmarkerdata
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::populate_map_markers_33a37025e8::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::event::EventFramework {
  /// Readable binding for `can_leave_current_content_a836f44d32`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn can_leave_current_content<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::can_leave_current_content_a836f44d32::<P>(context) }
  }
}
impl crate::native::client::game::event::EventFramework {
  /// Readable binding for `check_interact_range_b414dad74a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn check_interact_range<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject,
    arg1: *mut crate::native::client::game::object::GameObject,
    arg2: u8,
    arg3: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::check_interact_range_b414dad74a::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::game::event::EventFramework {
  /// Readable binding for `get_content_director_428b462021`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_content_director<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::game::instance_content::ContentDirector,
    crate::native::support::CallError
  > {
    unsafe { Self::get_content_director_428b462021::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::EventFramework {
  /// Readable binding for `get_current_content_id_5bbb88cb3f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_content_id<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_current_content_id_5bbb88cb3f::<P>(context) }
  }
}
impl crate::native::client::game::event::EventFramework {
  /// Readable binding for `get_event_handler_by_id_beb9ae87f6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_event_handler_by_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::client::game::event::EventHandler, crate::native::support::CallError>
  {
    unsafe { Self::get_event_handler_by_id_beb9ae87f6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventFramework {
  /// Readable binding for `get_event_map_markers_4ed5d82f4f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_event_map_markers<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_mapmarkerdata
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get_event_map_markers_4ed5d82f4f::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::event::EventFramework {
  /// Readable binding for `get_initializing_scene_data_2c5513dd87`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_initializing_scene_data<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::get_initializing_scene_data_2c5513dd87::<P>(context) }
  }
}
impl crate::native::client::game::event::EventFramework {
  /// Readable binding for `get_instance_content_director_94cad3a377`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_instance_content_director<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::game::instance_content::InstanceContentDirector,
    crate::native::support::CallError
  > {
    unsafe { Self::get_instance_content_director_94cad3a377::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::EventFramework {
  /// Readable binding for `get_massive_pc_content_director_e93d5e271d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_massive_pc_content_director<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::game::massive_pc_content::MassivePcContentDirector,
    crate::native::support::CallError
  > {
    unsafe { Self::get_massive_pc_content_director_e93d5e271d::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::EventFramework {
  /// Readable binding for `get_public_content_director_c2ba6f4ccd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_public_content_director<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::game::instance_content::PublicContentDirector,
    crate::native::support::CallError
  > {
    unsafe { Self::get_public_content_director_c2ba6f4ccd::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::EventFramework {
  /// Readable binding for `instance_e0472ba73d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_e0472ba73d::<P>(context) }
  }
}
impl crate::native::client::game::event::EventFramework {
  /// Readable binding for `interact_with_handler_from_selector_905c87cc82`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn interact_with_handler_from_selector<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::interact_with_handler_from_selector_905c87cc82::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventFramework {
  /// Readable binding for `interact_with_reaction_event_object_98d7c3c314`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn interact_with_reaction_event_object<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::interact_with_reaction_event_object_98d7c3c314::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventFramework {
  /// Readable binding for `leave_current_content_371748f484`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn leave_current_content<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::leave_current_content_371748f484::<P>(context, arg0) }
  }
}
impl crate::native::client::game::event::EventFramework {
  /// Readable binding for `set_territory_type_id_69e2bd6b1b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_territory_type_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_territory_type_id_69e2bd6b1b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventGPoseController {
  /// Readable binding for `add_character_to_g_pose_9614bf40a7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_character_to_g_pose<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::Character,
    arg1: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::add_character_to_g_pose_9614bf40a7::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::event::EventGPoseController {
  /// Readable binding for `disable_camera_light_2b7f434658`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn disable_camera_light<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::disable_camera_light_2b7f434658::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventGPoseController {
  /// Readable binding for `enable_camera_light_d9424c2e3f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn enable_camera_light<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::enable_camera_light_d9424c2e3f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventGPoseController {
  /// Readable binding for `is_face_camera_enabled_ecaff89f2f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_face_camera_enabled<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_face_camera_enabled_ecaff89f2f::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::EventGPoseController {
  /// Readable binding for `is_gaze_camera_enabled_c83e170b97`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_gaze_camera_enabled<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_gaze_camera_enabled_c83e170b97::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::EventGPoseController {
  /// Readable binding for `remove_character_from_g_pose_5d32adb37f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn remove_character_from_g_pose<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::Character
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::remove_character_from_g_pose_5d32adb37f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::event::EventGPoseController {
  /// Readable binding for `toggle_face_camera_c957760b2e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn toggle_face_camera<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::toggle_face_camera_c957760b2e::<P>(receiver, context) }
  }
}
impl crate::native::client::game::event::EventGPoseController {
  /// Readable binding for `toggle_gaze_camera_d96ca7c2b1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn toggle_gaze_camera<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::toggle_gaze_camera_d96ca7c2b1::<P>(receiver, context) }
  }
}
