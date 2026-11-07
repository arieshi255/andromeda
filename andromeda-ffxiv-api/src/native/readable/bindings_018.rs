// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::ui::Achievement {
  /// Readable binding for `get_history_entry_24b6b1b5c2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_history_entry<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_history_entry_24b6b1b5c2::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::Achievement {
  /// Readable binding for `instance_b2f1ce003d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_b2f1ce003d::<P>(context) }
  }
}
impl crate::native::client::game::ui::Achievement {
  /// Readable binding for `is_complete_0a973e0682`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_complete<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_complete_0a973e0682::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::Achievement {
  /// Readable binding for `is_item_barter_warning_achievement_complete_a20a4af2fd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_item_barter_warning_achievement_complete<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_item_barter_warning_achievement_complete_a20a4af2fd::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::Achievement {
  /// Readable binding for `merge_item_barter_warning_completed_achievements_cd747ccdf5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn merge_item_barter_warning_completed_achievements<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::merge_item_barter_warning_completed_achievements_cd747ccdf5::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::Achievement {
  /// Readable binding for `receive_achievement_progress_e459000d98`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn receive_achievement_progress<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::receive_achievement_progress_e459000d98::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::ui::Achievement {
  /// Readable binding for `request_achievement_progress_830fd5579e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_achievement_progress<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::request_achievement_progress_830fd5579e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::Achievement {
  /// Readable binding for `request_all_near_completion_achievements_b418ecee22`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_all_near_completion_achievements<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::request_all_near_completion_achievements_b418ecee22::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::Achievement {
  /// Readable binding for `request_completed_achievements_07fbea2329`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_completed_achievements<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::request_completed_achievements_07fbea2329::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::Achievement {
  /// Readable binding for `request_fate_progress_tab_c1e8482476`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_fate_progress_tab<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::request_fate_progress_tab_c1e8482476::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::Achievement {
  /// Readable binding for `reset_login_near_completion_achievements_d8e3947913`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_login_near_completion_achievements<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_login_near_completion_achievements_d8e3947913::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::Achievement {
  /// Readable binding for `set_achievement_completed_a337d1dcd9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_achievement_completed<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_achievement_completed_a337d1dcd9::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::AutoAttackState {
  /// Readable binding for `get_3fc8e315bc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_3fc8e315bc::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::AutoAttackState {
  /// Readable binding for `on_actor_control_052c8614ce`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_actor_control<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_actor_control_052c8614ce::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::AutoAttackState {
  /// Readable binding for `set_1f173884be`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_1f173884be::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::AutoAttackState {
  /// Readable binding for `set_impl_947eb50889`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_impl<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8,
    arg2: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_impl_947eb50889::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::ui::Cabinet {
  /// Readable binding for `is_item_in_cabinet_65a7749a23`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_item_in_cabinet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_item_in_cabinet_65a7749a23::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::Cabinet {
  /// Readable binding for `store_cabinet_item_063d61453d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn store_cabinet_item<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::store_cabinet_item_063d61453d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::Cabinet {
  /// Readable binding for `withdraw_cabinet_item_fcb6f72b88`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn withdraw_cabinet_item<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::withdraw_cabinet_item_fcb6f72b88::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::CharaCard {
  /// Readable binding for `handle_current_chara_card_data_packet_b975966231`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_current_chara_card_data_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::network::CharaCardPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_current_chara_card_data_packet_b975966231::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::CharaCard {
  /// Readable binding for `instance_84ac59b975`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_84ac59b975::<P>(context) }
  }
}
impl crate::native::client::game::ui::CharaCard {
  /// Readable binding for `request_chara_card_for_content_id_db5fa79953`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_chara_card_for_content_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::request_chara_card_for_content_id_db5fa79953::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::CharaCard {
  /// Readable binding for `request_chara_card_for_game_object_a9d4540bea`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_chara_card_for_game_object<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::request_chara_card_for_game_object_a9d4540bea::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::CharaCard {
  /// Readable binding for `request_chara_card_update_05620931f6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_chara_card_update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::request_chara_card_update_05620931f6::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::CompanionInfo {
  /// Readable binding for `is_buddy_equip_unlocked_c17b6685d6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_buddy_equip_unlocked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_buddy_equip_unlocked_c17b6685d6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::ContentInterface {
  /// Readable binding for `dtor_71c7265777`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::game::ui::ContentInterface, crate::native::support::CallError>
  {
    unsafe { Self::dtor_71c7265777::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ui::ContentInterface {
  /// Readable binding for `get_alliance_party_count_531c2bf0d9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_alliance_party_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_alliance_party_count_531c2bf0d9::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::ContentInterface {
  /// Readable binding for `get_alliance_registration_min_players_54b22a6747`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_alliance_registration_min_players<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_alliance_registration_min_players_54b22a6747::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::ContentInterface {
  /// Readable binding for `get_class_job_category_a68ec89fe8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_class_job_category<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_class_job_category_a68ec89fe8::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::ContentInterface {
  /// Readable binding for `get_content_close_cycle_123491600a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_content_close_cycle<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_content_close_cycle_123491600a::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::ContentInterface {
  /// Readable binding for `get_content_type_icon_6479ccc824`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_content_type_icon<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_content_type_icon_6479ccc824::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ui::ContentInterface {
  /// Readable binding for `get_content_type_8367282a27`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_content_type<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_content_type_8367282a27::<P>(receiver, context) }
  }
}
