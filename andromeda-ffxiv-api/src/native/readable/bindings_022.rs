// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::ui::MarkingController {
  /// Readable binding for `clear_field_marker_e48d9ef8dd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn clear_field_marker<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::clear_field_marker_e48d9ef8dd::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::MarkingController {
  /// Readable binding for `clear_field_markers_4dd87ca594`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn clear_field_markers<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::clear_field_markers_4dd87ca594::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::MarkingController {
  /// Readable binding for `instance_a5275d4a8e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_a5275d4a8e::<P>(context) }
  }
}
impl crate::native::client::game::ui::MarkingController {
  /// Readable binding for `place_field_marker_156f8d5c76`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn place_field_marker<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::interop::framework::Vector3
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::place_field_marker_156f8d5c76::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::ui::MarkingController {
  /// Readable binding for `place_preset_7198f767ce`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn place_preset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::ui::MarkerPresetPlacement
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::place_preset_7198f767ce::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::MobHunt {
  /// Readable binding for `get_available_hunt_order_row_id_978815b39b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_available_hunt_order_row_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_available_hunt_order_row_id_978815b39b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::MobHunt {
  /// Readable binding for `get_kill_count_44bc6c0347`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_kill_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_kill_count_44bc6c0347::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::ui::MobHunt {
  /// Readable binding for `get_mark_index_from_item_id_9df1a53bfe`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_mark_index_from_item_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_mark_index_from_item_id_9df1a53bfe::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::MobHunt {
  /// Readable binding for `get_obtained_hunt_order_row_id_0120067e71`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_obtained_hunt_order_row_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_obtained_hunt_order_row_id_0120067e71::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::MobHunt {
  /// Readable binding for `instance_f39ce27812`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_f39ce27812::<P>(context) }
  }
}
impl crate::native::client::game::ui::MobHunt {
  /// Readable binding for `is_hunt_target_ee47c49223`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_hunt_target<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::Character
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_hunt_target_ee47c49223::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::MobHunt {
  /// Readable binding for `is_mark_bill_unlocked_72f10322c3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_mark_bill_unlocked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_mark_bill_unlocked_72f10322c3::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::NpcTrade {
  /// Readable binding for `can_satisfy_requests_ed45cfc4d1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn can_satisfy_requests<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::can_satisfy_requests_ed45cfc4d1::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::NpcTrade {
  /// Readable binding for `dtor_30646f6873`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::game::ui::NpcTrade, crate::native::support::CallError> {
    unsafe { Self::dtor_30646f6873::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::NpcYell {
  /// Readable binding for `instance_0d65fcc8f4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_0d65fcc8f4::<P>(context) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `get_beast_tribe_current_reputation_1604959f28`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_beast_tribe_current_reputation<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_beast_tribe_current_reputation_1604959f28::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `get_beast_tribe_needed_reputation_0bedf2c307`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_beast_tribe_needed_reputation<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_beast_tribe_needed_reputation_0bedf2c307::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `get_beast_tribe_rank_aadb6e6730`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_beast_tribe_rank<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_beast_tribe_rank_aadb6e6730::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `get_class_job_exp_96011246f8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_class_job_exp<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_class_job_exp_96011246f8::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `get_class_job_level_1f9e4869f2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_class_job_level<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_class_job_level_1f9e4869f2::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `get_class_job_needed_exp_7253ab2075`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_class_job_needed_exp<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_class_job_needed_exp_7253ab2075::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `get_current_class_job_content_max_level_2e6b3a0003`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_class_job_content_max_level<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_current_class_job_content_max_level_2e6b3a0003::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `get_current_class_job_exp_ce7a02a852`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_class_job_exp<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_current_class_job_exp_ce7a02a852::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `get_current_class_job_max_level_df5fb7be04`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_class_job_max_level<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_current_class_job_max_level_df5fb7be04::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `get_current_class_job_needed_exp_0e57fbccbc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_class_job_needed_exp<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_current_class_job_needed_exp_0e57fbccbc::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `get_grand_company_rank_940383b528`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_grand_company_rank<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_grand_company_rank_940383b528::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `get_weekly_bingo_exp_multiplier_e29f41818d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_weekly_bingo_exp_multiplier<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_weekly_bingo_exp_multiplier_e29f41818d::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `get_weekly_bingo_expire_unix_timestamp_0918976cf7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_weekly_bingo_expire_unix_timestamp<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_weekly_bingo_expire_unix_timestamp_0918976cf7::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `get_weekly_bingo_flags_value_e98aab9511`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_weekly_bingo_flags_value<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_weekly_bingo_flags_value_e98aab9511::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `instance_1b7e53f4bf`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_1b7e53f4bf::<P>(context) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `is_adventure_complete_b2bb1526db`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_adventure_complete<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_adventure_complete_b2bb1526db::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::PlayerState {
  /// Readable binding for `is_aether_current_zone_complete_93914ec7eb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_aether_current_zone_complete<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_aether_current_zone_complete_93914ec7eb::<P>(receiver, context, arg0) }
  }
}
