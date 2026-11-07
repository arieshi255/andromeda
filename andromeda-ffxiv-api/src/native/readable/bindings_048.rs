// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::ui::agent::AgentInterface {
  /// Readable binding for `show_483bc17aed`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn show<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::show_483bc17aed::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentInterface {
  /// Readable binding for `show_addon_6a39d826cf`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn show_addon<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::show_addon_6a39d826cf::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentInterface {
  /// Readable binding for `show_from_lua_59213380c5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn show_from_lua<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut i32,
    arg2: i64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::show_from_lua_59213380c5::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::agent::AgentInterface {
  /// Readable binding for `update_8efd28160c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_8efd28160c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::agent_inventory_context_members::InventoryContextEvent {
  /// Readable binding for `handle_close_00e0d44df7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_close<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::handle_close_00e0d44df7::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentItemComp {
  /// Readable binding for `compare_item_e53be4d12b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn compare_item<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: u32,
    arg2: u8,
    arg3: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::compare_item_e53be4d12b::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::ui::agent::AgentItemDetail {
  /// Readable binding for `on_item_hovered_fbd140dc9d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_item_hovered<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut *mut crate::native::client::game::InventoryItem,
    arg1: *mut crate::native::client::game::InventoryType,
    arg2: *mut i16,
    arg3: u32,
    arg4: u32,
    arg5: *mut crate::native::client::game::InventoryItem
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::on_item_hovered_fbd140dc9d::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4, arg5) }
  }
}
impl crate::native::client::ui::agent::AgentItemInspection {
  /// Readable binding for `open_result_f889181aca`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_result<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut crate::native::client::game::InventoryItem
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_result_f889181aca::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentLobby {
  /// Readable binding for `handle_logout_c47078dd2c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_logout<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_logout_c47078dd2c::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentLobby {
  /// Readable binding for `open_login_wait_dialog_f26de4744d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_login_wait_dialog<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_login_wait_dialog_f26de4744d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentLobby {
  /// Readable binding for `send_login_request_packet_f50503974b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn send_login_request_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::send_login_request_packet_f50503974b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentLobby {
  /// Readable binding for `update_chara_select_display_0d870091c9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_chara_select_display<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i8,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::update_chara_select_display_0d870091c9::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentLobby {
  /// Readable binding for `update_lobby_ui_stage_446f96ef90`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_lobby_ui_stage<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_lobby_ui_stage_446f96ef90::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentLobby {
  /// Readable binding for `update_login_position_6af35e5e21`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_login_position<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_login_position_6af35e5e21::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentLookingForGroup {
  /// Readable binding for `open_listing_d8414450a4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_listing<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::open_listing_d8414450a4::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentLookingForGroup {
  /// Readable binding for `open_listing_by_content_id_c93ef4d9bb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_listing_by_content_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::open_listing_by_content_id_c93ef4d9bb::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentLookingForGroup {
  /// Readable binding for `populate_listing_data_7f92bce7e3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn populate_listing_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::agent::agent_looking_for_group_members::Detailed
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::populate_listing_data_7f92bce7e3::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentLookingForGroup {
  /// Readable binding for `populate_recruitment_criteria_popup_dfe3281d4b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn populate_recruitment_criteria_popup<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::populate_recruitment_criteria_popup_dfe3281d4b::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentLookingForGroup {
  /// Readable binding for `request_category_listings_ff52f5782d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_category_listings<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::request_category_listings_ff52f5782d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentLookingForGroup {
  /// Readable binding for `request_listings_update_dedfe4da3d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_listings_update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::request_listings_update_dedfe4da3d::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentLotteryDaily {
  /// Readable binding for `update_number_c22bf2c8bc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_number<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_number_c22bf2c8bc::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentLotteryDaily {
  /// Readable binding for `update_payout_748f8daf2c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_payout<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_payout_748f8daf2c::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentMJICraftSchedule {
  /// Readable binding for `set_displayed_cycle_d9e8e80f42`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_displayed_cycle<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_displayed_cycle_d9e8e80f42::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentMJIGatheringHouse {
  /// Readable binding for `is_expedition_unlocked_7dcf3347aa`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_expedition_unlocked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::agent::agent_mji_gathering_house_members::ExpeditionData
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_expedition_unlocked_7dcf3347aa::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentMJIGatheringNoteBook {
  /// Readable binding for `select_item_c4a41c47a0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn select_item<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::select_item_c4a41c47a0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentMJIMinionNoteBook {
  /// Readable binding for `get_selected_minion_id_36a9059876`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_selected_minion_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u8,
    arg1: *mut u8,
    arg2: *mut u8
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_selected_minion_id_36a9059876::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::agent::AgentMJIMinionNoteBook {
  /// Readable binding for `handle_command_399f075a76`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_command<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_command_399f075a76::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentMJIPouch {
  /// Readable binding for `get_pouch_item_allocation_76c38c7f7e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_pouch_item_allocation<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: i8
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_pouch_item_allocation_76c38c7f7e::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentMJIPouch {
  /// Readable binding for `get_pouch_item_count_bc782d16c5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_pouch_item_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_pouch_item_count_bc782d16c5::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentMJIPouch {
  /// Readable binding for `has_material_deficit_ad5eb4b56f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_material_deficit<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_material_deficit_ad5eb4b56f::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentMJIPouch {
  /// Readable binding for `is_item_unlocked_c1b2fe5833`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_item_unlocked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::ui::agent::agent_mji_pouch_members::PouchInventoryItem,
    arg1: *mut i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_item_unlocked_c1b2fe5833::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentMJIPouch {
  /// Readable binding for `is_pouch_item_unlocked_4aee7494d0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_pouch_item_unlocked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_pouch_item_unlocked_4aee7494d0::<P>(receiver, context, arg0) }
  }
}
