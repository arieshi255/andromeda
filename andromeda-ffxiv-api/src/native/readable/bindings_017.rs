// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::RetainerManager {
  /// Readable binding for `request_ventures_timers_bf0381190a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_ventures_timers<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: isize
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::request_ventures_timers_bf0381190a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::SatisfactionSupplyManager {
  /// Readable binding for `get_reset_timestamp_9aa4d4ed02`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_reset_timestamp<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_reset_timestamp_9aa4d4ed02::<P>(receiver, context) }
  }
}
impl crate::native::client::game::SatisfactionSupplyManager {
  /// Readable binding for `get_used_allowances_753ea74b28`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_used_allowances<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_used_allowances_753ea74b28::<P>(receiver, context) }
  }
}
impl crate::native::client::game::SatisfactionSupplyManager {
  /// Readable binding for `instance_b4257413e5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_b4257413e5::<P>(context) }
  }
}
impl crate::native::client::game::SavedAppearanceManager {
  /// Readable binding for `get_slot_f158b13b5e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_slot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::game::SavedAppearanceSlot, crate::native::support::CallError>
  {
    unsafe { Self::get_slot_f158b13b5e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::SavedAppearanceManager {
  /// Readable binding for `get_slot_count_bb2216899a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_slot_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_slot_count_bb2216899a::<P>(receiver, context) }
  }
}
impl crate::native::client::game::SavedAppearanceManager {
  /// Readable binding for `is_slot_created_664899c954`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_slot_created<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_slot_created_664899c954::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ServerRequestCallbackInterface {
  /// Readable binding for `dtor_8a32f77f9e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::game::ServerRequestCallbackInterface,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_8a32f77f9e::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ServerRequestCallbackInterface {
  /// Readable binding for `on_receive_packet_803278b7c0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_receive_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut core::ffi::c_void,
    arg2: usize
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_receive_packet_803278b7c0::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::ServerRequestCallbackManager {
  /// Readable binding for `instance_943cacb9f0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_943cacb9f0::<P>(context) }
  }
}
impl crate::native::client::game::ServerRequestCallbackManager {
  /// Readable binding for `process_packet_b3855e0c51`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32,
    arg2: *mut core::ffi::c_void,
    arg3: usize
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_packet_b3855e0c51::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::game::ServerRequestCallbackManager {
  /// Readable binding for `request_ef82bdf399`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::ServerRequestCallbackInterface,
    arg1: i32,
    arg2: *mut i32,
    arg3: usize
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::request_ef82bdf399::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::game::ServerRequestCallbackManager {
  /// Readable binding for `request_simple_4e59505364`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_simple<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::ServerRequestCallbackInterface,
    arg1: i32,
    arg2: i32,
    arg3: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::request_simple_4e59505364::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::game::SpectatorManager {
  /// Readable binding for `initialize_f63a313451`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn initialize<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u8,
    arg3: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::initialize_f63a313451::<P>(context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::game::SpectatorManager {
  /// Readable binding for `instance_3a4f5d5e15`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_3a4f5d5e15::<P>(context) }
  }
}
impl crate::native::client::game::SpectatorManager {
  /// Readable binding for `read_spectator_row_19bfbe7f0e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn read_spectator_row<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::read_spectator_row_19bfbe7f0e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::SpectatorManager {
  /// Readable binding for `should_show_spectator_ui_0f97a75a15`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn should_show_spectator_ui<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::should_show_spectator_ui_0f97a75a15::<P>(receiver, context) }
  }
}
impl crate::native::client::game::SpectatorManager {
  /// Readable binding for `show_spectator_ui_65236a4b93`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn show_spectator_ui<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::show_spectator_ui_65236a4b93::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::SpectatorManager {
  /// Readable binding for `update_08c64cfd31`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_08c64cfd31::<P>(receiver, context) }
  }
}
impl crate::native::client::game::StatusManager {
  /// Readable binding for `add_status_376185080c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_status<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: u16,
    arg2: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::add_status_376185080c::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::StatusManager {
  /// Readable binding for `execute_status_off_a4b79b7c21`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn execute_status_off<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::execute_status_off_a4b79b7c21::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::game::StatusManager {
  /// Readable binding for `get_remaining_time_9de1e2110d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_remaining_time<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_remaining_time_9de1e2110d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::StatusManager {
  /// Readable binding for `get_source_id_cbca8545ed`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_source_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_source_id_cbca8545ed::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::StatusManager {
  /// Readable binding for `get_status_id_df7e4fbcf0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_status_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_status_id_df7e4fbcf0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::StatusManager {
  /// Readable binding for `get_status_index_e4e85c5936`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_status_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_status_index_e4e85c5936::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::StatusManager {
  /// Readable binding for `has_status_ea5dd17704`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_status<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_status_ea5dd17704::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::StatusManager {
  /// Readable binding for `process_hot_dot_95d9071a4e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_hot_dot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::BattleChara,
    arg1: u32,
    arg2: i32,
    arg3: u32,
    arg4: u32,
    arg5: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_hot_dot_95d9071a4e::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4, arg5) }
  }
}
impl crate::native::client::game::StatusManager {
  /// Readable binding for `remove_status_6c89e70fe7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn remove_status<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::remove_status_6c89e70fe7::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::TitleController {
  /// Readable binding for `send_title_id_update_b156e24217`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn send_title_id_update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::send_title_id_update_b156e24217::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::TitleList {
  /// Readable binding for `is_title_unlocked_3bb145a54a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_title_unlocked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_title_unlocked_3bb145a54a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::TitleList {
  /// Readable binding for `request_title_list_9b306cb92e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_title_list<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::request_title_list_9b306cb92e::<P>(receiver, context) }
  }
}
impl crate::native::client::game::TitleList {
  /// Readable binding for `set_title_unlocked_6689c7e036`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_title_unlocked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_title_unlocked_6689c7e036::<P>(receiver, context, arg0) }
  }
}
