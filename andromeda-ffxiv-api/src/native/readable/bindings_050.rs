// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::ui::agent::AgentRecipeNote {
  /// Readable binding for `open_recipe_by_recipe_id_internal_546dcf6084`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_recipe_by_recipe_id_internal<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_recipe_by_recipe_id_internal_546dcf6084::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentRecipeNote {
  /// Readable binding for `search_recipe_c461092ff5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn search_recipe<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: u8,
    arg2: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::search_recipe_c461092ff5::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::agent::AgentRecipeNote {
  /// Readable binding for `search_recipe_by_item_id_ae317ac8c1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn search_recipe_by_item_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::search_recipe_by_item_id_ae317ac8c1::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentRecipeProductList {
  /// Readable binding for `search_for_recipes_using_item_43b8724eb0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn search_for_recipes_using_item<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::search_for_recipes_using_item_43b8724eb0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentRepair {
  /// Readable binding for `change_repair_inventory_4aa24f5b22`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn change_repair_inventory<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::ui::agent::agent_repair_members::ItemEntry,
    crate::native::support::CallError
  > {
    unsafe { Self::change_repair_inventory_4aa24f5b22::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentRetainerTask {
  /// Readable binding for `open_retainer_task_result_4af68388c2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_retainer_task_result<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface,
    arg1: *mut crate::native::client::ui::agent::agent_retainer_task_members::Data
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_retainer_task_result_4af68388c2::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentReturn {
  /// Readable binding for `return_5af77d0d0b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn return_<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::return_5af77d0d0b::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentSalvage {
  /// Readable binding for `item_list_refresh_6cf11644b0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn item_list_refresh<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::item_list_refresh_6cf11644b0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentSalvage {
  /// Readable binding for `salvage_item_fb6c8b6ba7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn salvage_item<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::InventoryItem,
    arg1: i32,
    arg2: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::salvage_item_fb6c8b6ba7::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::agent::AgentTelepotTown {
  /// Readable binding for `teleport_to_aetheryte_177f77bd1d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn teleport_to_aetheryte<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::teleport_to_aetheryte_177f77bd1d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentTofuList {
  /// Readable binding for `context_menu_options_54c5a9f29f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn context_menu_options<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::gui::AtkValue,
    arg1: u32,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::context_menu_options_54c5a9f29f::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::agent::AgentTradeMultiple {
  /// Readable binding for `add_item_quantity_9809b2d8af`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_item_quantity<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::InventoryItem,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::add_item_quantity_9809b2d8af::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentTradeMultiple {
  /// Readable binding for `confirm_32607ca43d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn confirm<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::confirm_32607ca43d::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentTradeMultiple {
  /// Readable binding for `get_slots_remaining_90a7b73d06`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_slots_remaining<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_slots_remaining_90a7b73d06::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentTradeMultiple {
  /// Readable binding for `open_cb64d6ae59`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u32,
    arg2: *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_cb64d6ae59::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::ui::agent::AgentTradeMultiple {
  /// Readable binding for `refresh_addon_9e0130a14d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn refresh_addon<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::refresh_addon_9e0130a14d::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentTradeMultiple {
  /// Readable binding for `remove_slot_6f4c9f5f20`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn remove_slot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::remove_slot_6f4c9f5f20::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentTryon {
  /// Readable binding for `try_on_b486360a64`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn try_on<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u8,
    arg3: u8,
    arg4: u32,
    arg5: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::try_on_b486360a64::<P>(context, arg0, arg1, arg2, arg3, arg4, arg5) }
  }
}
impl crate::native::client::ui::agent::AgentWKSMission {
  /// Readable binding for `get_basic_missions_5757dbb78e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_basic_missions<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentwksmission_missionentry
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_basic_missions_5757dbb78e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentWKSMission {
  /// Readable binding for `get_critical_missions_0516f71b35`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_critical_missions<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentwksmission_missionentry
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_critical_missions_0516f71b35::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentWKSMission {
  /// Readable binding for `get_master_missions_c1713defbc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_master_missions<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentwksmission_missionentry
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_master_missions_c1713defbc::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentWKSMission {
  /// Readable binding for `get_mission_log_fd0a95b827`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_mission_log<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentwksmission_missionentry
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_mission_log_fd0a95b827::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentWKSMission {
  /// Readable binding for `get_provisional_missions_98a2eeaeb6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_provisional_missions<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentwksmission_missionentry
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_provisional_missions_98a2eeaeb6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentWKSMission {
  /// Readable binding for `job_index_to_class_job_id_084c3497fc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn job_index_to_class_job_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::job_index_to_class_job_id_084c3497fc::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentWKSMission {
  /// Readable binding for `start_mission_8658a36fb6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn start_mission<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::start_mission_8658a36fb6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentWorldTravel {
  /// Readable binding for `setup_world_travel_info_3af3190291`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_world_travel_info<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::setup_world_travel_info_3af3190291::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::ui::agent::AgentXBMMonsterNotebook {
  /// Readable binding for `handle_pet_list_packet_9bd3e20bbb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn handle_pet_list_packet<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: isize
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::handle_pet_list_packet_9bd3e20bbb::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentXBMMonsterNotebook {
  /// Readable binding for `is_pet_mirage_unlocked_ac6d509ce9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_pet_mirage_unlocked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_pet_mirage_unlocked_ac6d509ce9::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentXBMMonsterNotebook {
  /// Readable binding for `is_pet_unlocked_98f647298e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_pet_unlocked<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_pet_unlocked_98f647298e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentXBMMonsterNotebook {
  /// Readable binding for `open_addon_fca734921c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_addon<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_addon_fca734921c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::ui::agent::AgentXBMMonsterNotebook {
  /// Readable binding for `rebuild_pet_list_b55cae8ceb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn rebuild_pet_list<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::rebuild_pet_list_b55cae8ceb::<P>(receiver, context) }
  }
}
impl crate::native::client::ui::agent::AgentXBMMonsterNotebook {
  /// Readable binding for `toggle_active_pet_addon_4fe644dcdb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn toggle_active_pet_addon<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::toggle_active_pet_addon_4fe644dcdb::<P>(receiver, context) }
  }
}
