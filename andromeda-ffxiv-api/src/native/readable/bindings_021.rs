// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::ui::ContentInterface {
  /// Readable binding for `is_unrestricted_party_allowed_967cfaf4f4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_unrestricted_party_allowed<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_unrestricted_party_allowed_967cfaf4f4::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::ContentInterface {
  /// Readable binding for `unknown63_cbed4280e1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn unknown63<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::unknown63_cbed4280e1::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::ContentsFinder {
  /// Readable binding for `get_queue_info_c87fb6a792`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_queue_info<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::game::ui::ContentsFinderQueueInfo,
    crate::native::support::CallError
  > {
    unsafe { Self::get_queue_info_c87fb6a792::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::ContentsFinder {
  /// Readable binding for `instance_e5894238ef`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_e5894238ef::<P>(context) }
  }
}
impl crate::native::client::game::ui::ContentsFinderQueueInfo {
  /// Readable binding for `cancel_queue_853d4e6912`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn cancel_queue<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::cancel_queue_853d4e6912::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::ContentsFinderQueueInfo {
  /// Readable binding for `on_queue_withdrawn_9de534f920`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_queue_withdrawn<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_queue_withdrawn_9de534f920::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::ui::ContentsFinderQueueInfo {
  /// Readable binding for `queue_duties_3a25a010cd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn queue_duties<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u32,
    arg1: i32,
    arg2: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::queue_duties_3a25a010cd::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::ui::ContentsFinderQueueInfo {
  /// Readable binding for `queue_roulette_d594857e68`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn queue_roulette<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::queue_roulette_d594857e68::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::ui::ContentsFinderQueueInfo {
  /// Readable binding for `set_queued_content_finder_conditions_2099cef86f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_queued_content_finder_conditions<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_queued_content_finder_conditions_2099cef86f::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::ui::ContentsFinderQueueInfo {
  /// Readable binding for `set_queued_job_and_roulette_32412eb281`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_queued_job_and_roulette<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u8,
    arg2: u8,
    arg3: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_queued_job_and_roulette_32412eb281::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::game::ui::ContentsFinderQueueInfo {
  /// Readable binding for `set_queued_languages_ff79f8a4c4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_queued_languages<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_queued_languages_ff79f8a4c4::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::ContentsNote {
  /// Readable binding for `instance_9b9f0c919f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_9b9f0c919f::<P>(context) }
  }
}
impl crate::native::client::game::ui::Hotbar {
  /// Readable binding for `cancel_cast_d399b1d592`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn cancel_cast<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::cancel_cast_d399b1d592::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::Hotbar {
  /// Readable binding for `reset_pv_e_hotbars_for_class_at_level_2a1f1083b9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_pv_e_hotbars_for_class_at_level<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_pv_e_hotbars_for_class_at_level_2a1f1083b9::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::ui::Hotbar {
  /// Readable binding for `reset_pv_p_hotbars_for_class_inner_c8b4d80289`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_pv_p_hotbars_for_class_inner<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_pv_p_hotbars_for_class_inner_c8b4d80289::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::instance_content_members::ContentUI {
  /// Readable binding for `ctor_871568ae19`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::game::ui::instance_content_members::ContentUI,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_871568ae19::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::instance_content_members::ContentUI {
  /// Readable binding for `dtor_0a78edcade`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::game::ui::instance_content_members::ContentUI,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_0a78edcade::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::instance_content_members::ContentUI {
  /// Readable binding for `get_content_interface_33e5316587`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_content_interface<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::game::ui::ContentInterface, crate::native::support::CallError>
  {
    unsafe { Self::get_content_interface_33e5316587::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::instance_content_members::ContentUI {
  /// Readable binding for `load_by_content_finder_condition_id_e1a1f83026`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_by_content_finder_condition_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::load_by_content_finder_condition_id_e1a1f83026::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::instance_content_members::ContentUI {
  /// Readable binding for `load_by_content_lookup_info_99f67476db`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_by_content_lookup_info<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::agent::ContentsId
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::load_by_content_lookup_info_99f67476db::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::InstanceContent {
  /// Readable binding for `get_penalty_remaining_in_minutes_84f77175ee`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_penalty_remaining_in_minutes<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_penalty_remaining_in_minutes_84f77175ee::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::InstanceContent {
  /// Readable binding for `instance_044eb1d0f6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_044eb1d0f6::<P>(context) }
  }
}
impl crate::native::client::game::ui::InstanceContent {
  /// Readable binding for `is_roulette_incomplete_579491ac68`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_roulette_incomplete<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_roulette_incomplete_579491ac68::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::InstanceContent {
  /// Readable binding for `process_spectator_list_packet_e6644003fe`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_spectator_list_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::network::SpectatorListPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_spectator_list_packet_e6644003fe::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::Journal {
  /// Readable binding for `instance_c9fff6f665`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_c9fff6f665::<P>(context) }
  }
}
impl crate::native::client::game::ui::Journal {
  /// Readable binding for `is_quest_accepted_ea00778886`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_quest_accepted<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_quest_accepted_ea00778886::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::LimitBreakController {
  /// Readable binding for `get_action_id_41195842b4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_action_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::Character,
    arg1: u8
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_action_id_41195842b4::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::ui::LimitBreakController {
  /// Readable binding for `instance_5271154f3b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_5271154f3b::<P>(context) }
  }
}
impl crate::native::client::game::ui::Loot {
  /// Readable binding for `instance_b76a788a78`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_b76a788a78::<P>(context) }
  }
}
impl crate::native::client::game::ui::Map {
  /// Readable binding for `add_housing_marker_91f14694ae`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_housing_marker<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: *mut crate::native::client::game::outdoor_territory_members::HousingMapMarkerInfo,
    arg3: u16,
    arg4: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::add_housing_marker_91f14694ae::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::client::game::ui::Map {
  /// Readable binding for `instance_5900ca00ca`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_5900ca00ca::<P>(context) }
  }
}
impl crate::native::client::game::ui::MapMarkerData {
  /// Readable binding for `set_data_f26ca640b6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::system::string::Utf8String,
    arg2: u32,
    arg3: f32,
    arg4: f32,
    arg5: f32,
    arg6: f32,
    arg7: u16,
    arg8: u32,
    arg9: u32,
    arg10: u32,
    arg11: u16,
    arg12: i8
  ) -> core::result::Result<*mut crate::native::client::game::ui::MapMarkerData, crate::native::support::CallError> {
    unsafe {
      Self::set_data_f26ca640b6::<P>(
        receiver, context, arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8, arg9, arg10, arg11, arg12
      )
    }
  }
}
