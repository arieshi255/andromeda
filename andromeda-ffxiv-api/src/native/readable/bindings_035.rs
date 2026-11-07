// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::layout_engine::OutdoorAreaLayoutData {
  /// Readable binding for `set_fixture_stain_e8e747497b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_fixture_stain<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_fixture_stain_e8e747497b::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::layout_engine::OutdoorPlotLayoutData {
  /// Readable binding for `set_fixture_2abfd10aed`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_fixture<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_fixture_2abfd10aed::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::layout_engine::OutdoorPlotLayoutData {
  /// Readable binding for `set_fixture_stain_1e66039098`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_fixture_stain<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_fixture_stain_1e66039098::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::network::NetworkModuleProxy {
  /// Readable binding for `get_current_instance_043ae168ad`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_instance<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i16, crate::native::support::CallError> {
    unsafe { Self::get_current_instance_043ae168ad::<P>(receiver, context) }
  }
}
impl crate::native::client::network::NetworkModuleProxy {
  /// Readable binding for `is_in_cross_world_duty_e1e851b2b8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_in_cross_world_duty<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_in_cross_world_duty_e1e851b2b8::<P>(receiver, context) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_achievements_packet_2dc04b9517`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_achievements_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::network::AchievementsPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_achievements_packet_2dc04b9517::<P>(context, arg0) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_actor_cast_packet_69045ac4c3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_actor_cast_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::network::ActorCastPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_actor_cast_packet_69045ac4c3::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_contents_finder_notification_packet_f619f72999`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_contents_finder_notification_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::network::ContentsFinderNotificationPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_contents_finder_notification_packet_f619f72999::<P>(context, arg0) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_inventory_item_currency_packet_ab5c23b9f2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_inventory_item_currency_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::network::InventoryItemCurrencyPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_inventory_item_currency_packet_ab5c23b9f2::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_inventory_item_packet_435226e263`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_inventory_item_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::network::InventoryItemPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_inventory_item_packet_435226e263::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_inventory_item_symbolic_packet_0919ba96a4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_inventory_item_symbolic_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::network::InventoryItemSymbolicPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_inventory_item_symbolic_packet_0919ba96a4::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_inventory_item_update_packet_9465a31855`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_inventory_item_update_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::network::InventoryItemPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_inventory_item_update_packet_9465a31855::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_map_effect_packet_446705b523`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_map_effect_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::network::MapEffectPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_map_effect_packet_446705b523::<P>(context, arg0) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_market_board_item_request_start_packet_e5b7f8291c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_market_board_item_request_start_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: isize
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_market_board_item_request_start_packet_e5b7f8291c::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_market_board_purchase_packet_9c67d95179`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_market_board_purchase_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: isize
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_market_board_purchase_packet_9c67d95179::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_prepare_zoning_packet_bb92e98d17`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_prepare_zoning_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::network::PrepareZoningPacket,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_prepare_zoning_packet_bb92e98d17::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_queue_info_state_packet_42ae46725d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_queue_info_state_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::network::QueueInfoStatePacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_queue_info_state_packet_42ae46725d::<P>(context, arg0) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_queue_update_packet_a3c68f009d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_queue_update_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::network::QueueUpdatePacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_queue_update_packet_a3c68f009d::<P>(context, arg0) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_social_packet_da2f01171a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_social_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: isize
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_social_packet_da2f01171a::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_spawn_npc_packet_7e4134e761`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_spawn_npc_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::network::SpawnNpcPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_spawn_npc_packet_7e4134e761::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_spawn_object_packet_9ebd0b7b0d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_spawn_object_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::network::SpawnObjectPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_spawn_object_packet_9ebd0b7b0d::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_spawn_player_packet_8520a287d6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_spawn_player_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::network::SpawnPlayerPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_spawn_player_packet_8520a287d6::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_spawn_treasure_packet_0e301fe3b0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_spawn_treasure_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::network::SpawnTreasurePacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_spawn_treasure_packet_0e301fe3b0::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_spectator_list_packet_66d8f1bdab`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_spectator_list_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::network::SpectatorListPacket
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_spectator_list_packet_66d8f1bdab::<P>(context, arg0) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `handle_zone_init_packet_7e9045b45f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_zone_init_packet<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::network::ZoneInitPacket,
    arg2: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_zone_init_packet_7e9045b45f::<P>(context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::network::PacketDispatcher {
  /// Readable binding for `on_receive_packet_4848d835d1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_receive_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: isize
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_receive_packet_4848d835d1::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::sound::ISoundData {
  /// Readable binding for `get_elapsed_time_a7ad0b3b57`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_elapsed_time<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_elapsed_time_a7ad0b3b57::<P>(receiver, context) }
  }
}
impl crate::native::client::sound::ISoundData {
  /// Readable binding for `get_fade_in_duration_fd348c043d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_fade_in_duration<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_fade_in_duration_fd348c043d::<P>(receiver, context) }
  }
}
impl crate::native::client::sound::ISoundData {
  /// Readable binding for `get_fade_in_enabled_fdbba6a46d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_fade_in_enabled<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_fade_in_enabled_fdbba6a46d::<P>(receiver, context) }
  }
}
impl crate::native::client::sound::ISoundData {
  /// Readable binding for `get_is_auto_release_enabled_5f8ce0615a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_is_auto_release_enabled<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_is_auto_release_enabled_5f8ce0615a::<P>(receiver, context) }
  }
}
impl crate::native::client::sound::ISoundData {
  /// Readable binding for `get_is_fading_out_801d468030`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_is_fading_out<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_is_fading_out_801d468030::<P>(receiver, context) }
  }
}
impl crate::native::client::sound::ISoundData {
  /// Readable binding for `get_is_loading_sound_resource_3f03c4e299`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_is_loading_sound_resource<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_is_loading_sound_resource_3f03c4e299::<P>(receiver, context) }
  }
}
