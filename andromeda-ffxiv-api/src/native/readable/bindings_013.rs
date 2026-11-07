// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::mji::MJIGranariesState {
  /// Readable binding for `select_expedition_commit_471a76821a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn select_expedition_commit<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8,
    arg2: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::select_expedition_commit_471a76821a::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::mji::MJIManager {
  /// Readable binding for `get_farm_slot_count_6291ff9354`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_farm_slot_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_farm_slot_count_6291ff9354::<P>(receiver, context) }
  }
}
impl crate::native::client::game::mji::MJIManager {
  /// Readable binding for `get_pasture_slot_count_ae77c42a27`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_pasture_slot_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_pasture_slot_count_ae77c42a27::<P>(receiver, context) }
  }
}
impl crate::native::client::game::mji::MJIManager {
  /// Readable binding for `instance_d1e76b3af4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_d1e76b3af4::<P>(context) }
  }
}
impl crate::native::client::game::mji::MJIManager {
  /// Readable binding for `is_function_unlocked_667ac921e1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_function_unlocked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_function_unlocked_667ac921e1::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::mji::MJIManager {
  /// Readable binding for `is_item_locked_e72267cb03`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_item_locked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_item_locked_e72267cb03::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::mji::MJIManager {
  /// Readable binding for `is_pouch_item_locked_7b355f4416`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_pouch_item_locked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_pouch_item_locked_7b355f4416::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::mji::MJIManager {
  /// Readable binding for `is_recipe_unlocked_196aae04ee`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_recipe_unlocked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_recipe_unlocked_196aae04ee::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::mji::MJIManager {
  /// Readable binding for `request_demand_full_49663a3138`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_demand_full<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::request_demand_full_49663a3138::<P>(receiver, context) }
  }
}
impl crate::native::client::game::mji::MJIManager {
  /// Readable binding for `request_favor_data_368ab60c94`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn request_favor_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::request_favor_data_368ab60c94::<P>(receiver, context) }
  }
}
impl crate::native::client::game::mji::MJIManager {
  /// Readable binding for `schedule_craft_47f5777405`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn schedule_craft<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: u8,
    arg2: u8,
    arg3: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::schedule_craft_47f5777405::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::game::mji::MJIPastureHandler {
  /// Readable binding for `collect_leavings_all_289f6d4bb4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn collect_leavings_all<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::collect_leavings_all_289f6d4bb4::<P>(receiver, context) }
  }
}
impl crate::native::client::game::mji::MJIPastureHandler {
  /// Readable binding for `get_current_roaming_minion_count_5d6b050b5f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_current_roaming_minion_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_current_roaming_minion_count_5d6b050b5f::<P>(receiver, context) }
  }
}
impl crate::native::client::game::MapDiscoveryManager {
  /// Readable binding for `instance_30d6e2767c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_30d6e2767c::<P>(context) }
  }
}
impl crate::native::client::game::MapDiscoveryManager {
  /// Readable binding for `is_discovery_enabled_for_map_7ef3518c43`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_discovery_enabled_for_map<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_discovery_enabled_for_map_7ef3518c43::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::MapDiscoveryManager {
  /// Readable binding for `is_map_region_discovered_7da08fa96d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_map_region_discovered<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_map_region_discovered_7da08fa96d::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::MapDiscoveryManager {
  /// Readable binding for `is_region_discovered_5745e80fba`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_region_discovered<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: u8,
    arg2: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_region_discovered_5745e80fba::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::massive_pc_content::MassivePcContentDirector {
  /// Readable binding for `process_common_director_update_feae6de53c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_common_director_update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u32,
    arg3: u32,
    arg4: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_common_director_update_feae6de53c::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::client::game::massive_pc_content::MassivePcContentDirector {
  /// Readable binding for `process_director_specific_director_update_5f02b1ef8f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_director_specific_director_update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_director_specific_director_update_5f02b1ef8f::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::MirageManager {
  /// Readable binding for `instance_4da708f30b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_4da708f30b::<P>(context) }
  }
}
impl crate::native::client::game::MirageManager {
  /// Readable binding for `is_set_slot_unlocked_27e684e44e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_set_slot_unlocked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_set_slot_unlocked_27e684e44e::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::MirageManager {
  /// Readable binding for `restore_prism_box_item_54c108165b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn restore_prism_box_item<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::restore_prism_box_item_54c108165b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::MirageManager {
  /// Readable binding for `restore_prism_box_set_item_772ce70b00`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn restore_prism_box_set_item<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::restore_prism_box_set_item_772ce70b00::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::MirageManager {
  /// Readable binding for `store_existing_outfit_14cd3a5c93`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn store_existing_outfit<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::InventoryType,
    arg2: *mut u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::store_existing_outfit_14cd3a5c93::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::MirageManager {
  /// Readable binding for `store_new_outfit_3868eab44e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn store_new_outfit<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::InventoryType,
    arg2: *mut u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::store_new_outfit_3868eab44e::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::MonsterNoteManager {
  /// Readable binding for `instance_0602010faf`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_0602010faf::<P>(context) }
  }
}
impl crate::native::client::game::NameCache {
  /// Readable binding for `instance_967c274dd4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_967c274dd4::<P>(context) }
  }
}
impl crate::native::client::game::NameCache {
  /// Readable binding for `save_character_info_for_entity_id_105a38a1ae`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn save_character_info_for_entity_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::name_cache_members::CharacterInfo
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::save_character_info_for_entity_id_105a38a1ae::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::NameCache {
  /// Readable binding for `try_get_character_info_by_entity_id_48762be823`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn try_get_character_info_by_entity_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::name_cache_members::CharacterInfo
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::try_get_character_info_by_entity_id_48762be823::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::NpcYellBalloon {
  /// Readable binding for `close_balloon_80ca2d8152`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn close_balloon<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::close_balloon_80ca2d8152::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::ClientObjectManager {
  /// Readable binding for `calculate_next_available_index_df4bad1544`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn calculate_next_available_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::calculate_next_available_index_df4bad1544::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::object::ClientObjectManager {
  /// Readable binding for `create_battle_character_2221bdd9ee`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_battle_character<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u8
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::create_battle_character_2221bdd9ee::<P>(receiver, context, arg0, arg1) }
  }
}
