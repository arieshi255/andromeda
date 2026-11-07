// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::ui::misc::TofuData {
  /// Readable binding for `get_item_ui_index_aab4f43a33`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_item_ui_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_item_ui_index_aab4f43a33::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::TofuData {
  /// Readable binding for `is_item_valid_30cdbc332d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_item_valid<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_item_valid_30cdbc332d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::TofuData {
  /// Readable binding for `swap_items_3179bbb400`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn swap_items<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::swap_items_3179bbb400::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::TofuHelper {
  /// Readable binding for `handle_real_time_update_packet_26c06811e3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_real_time_update_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_real_time_update_packet_26c06811e3::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::TofuHelper {
  /// Readable binding for `handle_start_sharing_packet_0fb4fc5bcd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_start_sharing_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_start_sharing_packet_0fb4fc5bcd::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::TofuHelper {
  /// Readable binding for `handle_stop_sharing_packet_e95fc03374`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_stop_sharing_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_stop_sharing_packet_e95fc03374::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::TofuHelper {
  /// Readable binding for `handle_tofu_confirmation_packet_0ba7a599bb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_tofu_confirmation_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_tofu_confirmation_packet_0ba7a599bb::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::tofu_helper_members::TofuHelperData {
  /// Readable binding for `handle_share_packet_98816c2254`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_share_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: *mut core::ffi::c_void
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::handle_share_packet_98816c2254::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::tofu_helper_members::TofuHelperData {
  /// Readable binding for `save_board_and_play_sound_597e2b684c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn save_board_and_play_sound<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::network::TofuStartSharingPacket,
    arg1: *mut crate::native::client::ui::misc::TofuPackedBoard,
    arg2: u32,
    arg3: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::save_board_and_play_sound_597e2b684c::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::ui::misc::tofu_helper_members::TofuHelperData {
  /// Readable binding for `send_verification_packet_160bb04878`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn send_verification_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::send_verification_packet_160bb04878::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::tofu_helper_members::TofuHelperData {
  /// Readable binding for `show_shared_notification_ad34f8acdb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn show_shared_notification<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::show_shared_notification_ad34f8acdb::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::TofuModule {
  /// Readable binding for `delete_everything_499a5feaf2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn delete_everything<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::delete_everything_499a5feaf2::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::TofuUnpackedBoard {
  /// Readable binding for `read_packed_board_83e4ca342b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn read_packed_board<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut i32,
    arg1: *mut u8,
    arg2: i32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::read_packed_board_83e4ca342b::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::misc::UiDataModule {
  /// Readable binding for `mji_create_workshop_preset_a703afe81c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn mji_create_workshop_preset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut u32,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::mji_create_workshop_preset_a703afe81c::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::misc::ui_data_module_members::MuteList {
  /// Readable binding for `get_by_account_id_7bc2af6df3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_by_account_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64
  ) -> core::result::Result<
    *mut crate::native::client::ui::misc::ui_data_module_members::mute_list_members::MuteListEntry,
    crate::native::support::CallError
  > {
    unsafe { Self::get_by_account_id_7bc2af6df3::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::ui_data_module_members::MuteList {
  /// Readable binding for `remove_cfda488828`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn remove<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::remove_cfda488828::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::UiSavePackModule {
  /// Readable binding for `get_segment_9e8eaa8496`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_segment<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<isize, crate::native::support::CallError> {
    unsafe { Self::get_segment_9e8eaa8496::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::user_file_manager_members::UserFileEvent {
  /// Readable binding for `get_data_size_ed8eac4700`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_data_size<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_data_size_ed8eac4700::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::user_file_manager_members::UserFileEvent {
  /// Readable binding for `get_file_size_e6b01af5dd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_file_size<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_file_size_e6b01af5dd::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::user_file_manager_members::UserFileEvent {
  /// Readable binding for `get_file_type_f23561b7a5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_file_type<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_file_type_f23561b7a5::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::user_file_manager_members::UserFileEvent {
  /// Readable binding for `get_file_version_9c8842bceb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_file_version<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_file_version_9c8842bceb::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::user_file_manager_members::UserFileEvent {
  /// Readable binding for `get_has_changes_474bbd2106`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_has_changes<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_has_changes_474bbd2106::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::user_file_manager_members::UserFileEvent {
  /// Readable binding for `get_is_save_pending_184cfccf59`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_is_save_pending<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_is_save_pending_184cfccf59::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::misc::user_file_manager_members::UserFileEvent {
  /// Readable binding for `read_file_1e59ff81d7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn read_file<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: *mut u8,
    arg2: u16,
    arg3: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::read_file_1e59ff81d7::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::ui::misc::user_file_manager_members::UserFileEvent {
  /// Readable binding for `save_file_2e8ebfb9b1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn save_file<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::save_file_2e8ebfb9b1::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::user_file_manager_members::UserFileEvent {
  /// Readable binding for `set_character_content_id_4eaa2a416e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_character_content_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_character_content_id_4eaa2a416e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::misc::user_file_manager_members::UserFileEvent {
  /// Readable binding for `write_file_5d15a4f286`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn write_file<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u8,
    arg1: u32
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::write_file_5d15a4f286::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::misc::XBMNoteModule {
  /// Readable binding for `is_new_pet_seen_bf5833f108`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_new_pet_seen<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_new_pet_seen_bf5833f108::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::PreviewController {
  /// Readable binding for `ctor_c9bb690c43`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkStage
  ) -> core::result::Result<*mut crate::native::client::ui::PreviewController, crate::native::support::CallError> {
    unsafe { Self::ctor_c9bb690c43::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::PreviewController {
  /// Readable binding for `detach_acfe7c98b4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn detach<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::detach_acfe7c98b4::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::PreviewController {
  /// Readable binding for `set_character_display_mode_01fc626636`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_character_display_mode<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_character_display_mode_01fc626636::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::PreviewController {
  /// Readable binding for `set_character_display_mode_check_box_3d5d9dea27`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_character_display_mode_check_box_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkComponentCheckBox,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_character_display_mode_check_box_3d5d9dea27::<P>(receiver, context, arg0, arg1) }
  }
}
