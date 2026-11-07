// Generated from accepted wrapper signatures; do not edit.
impl crate::native::application::network::lobby_client::LobbyRequestCallback {
  /// Readable binding for `dtor_d008b05ce9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::application::network::lobby_client::LobbyRequestCallback,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_d008b05ce9::<P>(receiver, context, arg0) }
  }
}
impl crate::native::application::network::lobby_client::LobbyRequestCallback {
  /// Readable binding for `report_error_a03f77a815`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn report_error<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::application::network::lobby_client::LobbyStatusCode
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::report_error_a03f77a815::<P>(receiver, context, arg0) }
  }
}
impl crate::native::application::network::LogoutCallbackInterface {
  /// Readable binding for `on_logout_aaf5ef3508`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_logout<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::application::network::logout_callback_interface_members::LogoutParams
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_logout_aaf5ef3508::<P>(receiver, context, arg0) }
  }
}
impl crate::native::application::network::ZoneClient {
  /// Readable binding for `send_packet_e518dca0fd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn send_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: isize,
    arg1: u32,
    arg2: u32,
    arg3: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::send_packet_e518dca0fd::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::application::network::ZoneLoginCallbackInterface {
  /// Readable binding for `on_zone_login_1db594fa2b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_zone_login<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_zone_login_1db594fa2b::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `assign_blue_mage_action_to_slot_a63edad403`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn assign_blue_mage_action_to_slot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::assign_blue_mage_action_to_slot_a63edad403::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `auto_face_target_position_188bb0d426`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn auto_face_target_position<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::interop::framework::Vector3,
    arg1: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::auto_face_target_position_188bb0d426::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `can_use_action_on_target_f8d74cc5fc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn can_use_action_on_target<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::object::GameObject
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::can_use_action_on_target_f8d74cc5fc::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `get_action_in_range_or_lo_s_35af922e13`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_action_in_range_or_lo_s<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::object::GameObject,
    arg2: *mut crate::native::client::game::object::GameObject
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_action_in_range_or_lo_s_35af922e13::<P>(context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `get_action_range_c47af653cb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_action_range<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_action_range_c47af653cb::<P>(context, arg0) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `get_active_blue_mage_action_in_slot_e42761e8d1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_active_blue_mage_action_in_slot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_active_blue_mage_action_in_slot_e42761e8d1::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `get_adjusted_action_id_21fb2f3969`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_adjusted_action_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_adjusted_action_id_21fb2f3969::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `get_current_charges_a60f1f51f7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_charges<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_current_charges_a60f1f51f7::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `get_extra_param_for_summon_action_6f18dc62b6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_extra_param_for_summon_action<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_extra_param_for_summon_action_6f18dc62b6::<P>(context, arg0) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `get_ground_position_for_cursor_18a1aebae5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_ground_position_for_cursor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::interop::framework::Vector3
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_ground_position_for_cursor_18a1aebae5::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `get_max_charges_878755d64d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_max_charges<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_max_charges_878755d64d::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `get_recast_group_7102db5aa3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_recast_group<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_recast_group_7102db5aa3::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `get_recast_group_detail_21be38c63a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_recast_group_detail<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<*mut crate::native::client::game::RecastDetail, crate::native::support::CallError> {
    unsafe { Self::get_recast_group_detail_21be38c63a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `get_recast_time_for_group_096e20ee48`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_recast_time_for_group<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_recast_time_for_group_096e20ee48::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `instance_e7c41fa3bc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_e7c41fa3bc::<P>(context) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `on_cast_cancelled_f9ab032d70`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_cast_cancelled<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_cast_cancelled_f9ab032d70::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `set_blue_mage_actions_886fbbd075`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_blue_mage_actions<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_blue_mage_actions_886fbbd075::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `swap_blue_mage_action_slots_224cc8cd94`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn swap_blue_mage_action_slots<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::swap_blue_mage_action_slots_224cc8cd94::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::ActionManager {
  /// Readable binding for `update_0a56668531`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_0a56668531::<P>(receiver, context) }
  }
}
impl crate::native::client::game::BGMSystem {
  /// Readable binding for `instance_904ac17538`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_904ac17538::<P>(context) }
  }
}
impl crate::native::client::game::BGMSystem {
  /// Readable binding for `reset_bgm_d10e471dee`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_bgm<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_bgm_d10e471dee::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::BGMSystem {
  /// Readable binding for `set_bgm_0c0ebad8b7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_bgm<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: u32,
    arg2: u8,
    arg3: u8,
    arg4: u32,
    arg5: u32,
    arg6: u32,
    arg7: u8,
    arg8: u8,
    arg9: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_bgm_0c0ebad8b7::<P>(context, arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8, arg9) }
  }
}
impl crate::native::client::game::BattleLog {
  /// Readable binding for `add_log_message_2535b25e6f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_log_message<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::character::BattleChara,
    arg2: i32,
    arg3: i32,
    arg4: i32,
    arg5: i32,
    arg6: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::add_log_message_2535b25e6f::<P>(context, arg0, arg1, arg2, arg3, arg4, arg5, arg6) }
  }
}
impl crate::native::client::game::BattleLog {
  /// Readable binding for `add_log_message3_params_7d0afdafd9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_log_message3_params<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::character::BattleChara,
    arg2: i32,
    arg3: i32,
    arg4: i32,
    arg5: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::add_log_message3_params_7d0afdafd9::<P>(context, arg0, arg1, arg2, arg3, arg4, arg5) }
  }
}
impl crate::native::client::game::BattleLog {
  /// Readable binding for `add_to_screen_log_with_log_message_id_b4db93c8d1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_to_screen_log_with_log_message_id<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::BattleChara,
    arg1: *mut crate::native::client::game::character::BattleChara,
    arg2: i32,
    arg3: u8,
    arg4: u32,
    arg5: i32,
    arg6: i32,
    arg7: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe {
      Self::add_to_screen_log_with_log_message_id_b4db93c8d1::<P>(
        context, arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7
      )
    }
  }
}
impl crate::native::client::game::BattleLog {
  /// Readable binding for `add_to_screen_log_with_screen_log_kind_b037f005f6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_to_screen_log_with_screen_log_kind<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::BattleChara,
    arg1: *mut crate::native::client::game::character::BattleChara,
    arg2: i32,
    arg3: u8,
    arg4: u8,
    arg5: u32,
    arg6: i32,
    arg7: i32,
    arg8: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe {
      Self::add_to_screen_log_with_screen_log_kind_b037f005f6::<P>(
        context, arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7, arg8
      )
    }
  }
}
impl crate::native::client::game::CSBonusManager {
  /// Readable binding for `instance_1fa4a3b55d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_1fa4a3b55d::<P>(context) }
  }
}
