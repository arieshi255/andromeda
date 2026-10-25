use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::telepo_members::SelectUseTicketInvoker>() == 40);
  assert!(align_of::<crate::native::client::game::ui::telepo_members::SelectUseTicketInvoker>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::telepo_members::SelectUseTicketInvoker,
      telepo
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::telepo_members::SelectUseTicketInvoker,
      addon_id
    ) == 28
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::telepo_members::TelepoVirtualTable>() == 16);
  assert!(align_of::<crate::native::client::game::ui::telepo_members::TelepoVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::telepo_members::TelepoVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::telepo_members::TelepoVirtualTable,
      receive_event_with_result
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::triple_triad_members::TripleTriadVirtualTable>() == 16);
  assert!(align_of::<crate::native::client::game::ui::triple_triad_members::TripleTriadVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::triple_triad_members::TripleTriadVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::triple_triad_members::TripleTriadVirtualTable,
      receive_event_with_result
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::weather_manager_members::ServerWeather>() == 24);
  assert!(align_of::<crate::native::client::game::weather_manager_members::ServerWeather>() == 8);
  assert!(crate::native::client::game::weather_manager_members::ServerWeather::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::weather_manager_members::ServerWeather::WEATHER_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::weather_manager_members::ServerWeather::NEXT_WEATHER_ID_OFFSET == 8);
  assert!(crate::native::client::game::weather_manager_members::ServerWeather::CURRENT_WEATHER_ID_OFFSET == 9);
  assert!(crate::native::client::game::weather_manager_members::ServerWeather::DAYTIME_FADE_TIME_LEFT_OFFSET == 12);
  assert!(crate::native::client::game::weather_manager_members::ServerWeather::DAYTIME_FADE_LENGTH_OFFSET == 16);
  assert!(crate::native::client::game::weather_manager_members::ServerWeather::IS_CURRENT_WEATHER_FORCED_OFFSET == 20);
  assert!(crate::native::client::game::weather_manager_members::ServerWeather::IS_NEXT_WEATHER_FORCED_OFFSET == 21);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::weather_manager_members::WeatherInterface>() == 8);
  assert!(align_of::<crate::native::client::game::weather_manager_members::WeatherInterface>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::WeatherInterface,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::game::weather_manager_members::server_weather_members::ServerWeatherVirtualTable>(
    ) == 72
  );
  assert!(
    align_of::<crate::native::client::game::weather_manager_members::server_weather_members::ServerWeatherVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::server_weather_members::ServerWeatherVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::server_weather_members::ServerWeatherVirtualTable,
      is_active
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::server_weather_members::ServerWeatherVirtualTable,
      get_current_weather_id
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::server_weather_members::ServerWeatherVirtualTable,
      set_next_weather
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::server_weather_members::ServerWeatherVirtualTable,
      get_next_weather_id
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::server_weather_members::ServerWeatherVirtualTable,
      update
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::server_weather_members::ServerWeatherVirtualTable,
      get_daytime_fade_length
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::server_weather_members::ServerWeatherVirtualTable,
      get_is_current_weather_forced
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::server_weather_members::ServerWeatherVirtualTable,
      get_is_next_weather_forced
    ) == 64
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::client::game::weather_manager_members::weather_interface_members::WeatherInterfaceVirtualTable
    >() ==
      72
  );
  assert!(
    align_of::<
      crate::native::client::game::weather_manager_members::weather_interface_members::WeatherInterfaceVirtualTable
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::weather_interface_members::WeatherInterfaceVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::weather_interface_members::WeatherInterfaceVirtualTable,
      is_active
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::weather_interface_members::WeatherInterfaceVirtualTable,
      get_current_weather_id
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::weather_interface_members::WeatherInterfaceVirtualTable,
      set_next_weather
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::weather_interface_members::WeatherInterfaceVirtualTable,
      get_next_weather_id
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::weather_interface_members::WeatherInterfaceVirtualTable,
      update
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::weather_interface_members::WeatherInterfaceVirtualTable,
      get_daytime_fade_length
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::weather_interface_members::WeatherInterfaceVirtualTable,
      get_is_current_weather_forced
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::weather_manager_members::weather_interface_members::WeatherInterfaceVirtualTable,
      get_is_next_weather_forced
    ) == 64
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::WKSContentInventoryContainer>() == 64);
  assert!(align_of::<crate::native::client::game::wks::WKSContentInventoryContainer>() == 8);
  assert!(crate::native::client::game::wks::WKSContentInventoryContainer::CONTENT_INVENTORY_CONTAINER_OFFSET == 0);
  assert!(crate::native::client::game::wks::WKSContentInventoryContainer::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::wks::WKSContentInventoryContainer::WKS_ITEMS_OFFSET == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::WKSContentInventoryItem>() == 96);
  assert!(align_of::<crate::native::client::game::wks::WKSContentInventoryItem>() == 8);
  assert!(crate::native::client::game::wks::WKSContentInventoryItem::CONTENT_INVENTORY_ITEM_OFFSET == 0);
  assert!(crate::native::client::game::wks::WKSContentInventoryItem::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::wks::WKSContentInventoryItem::WKS_INVENTORY_TYPE_OFFSET == 72);
  assert!(crate::native::client::game::wks::WKSContentInventoryItem::WKS_ITEM_SLOT_OFFSET == 76);
  assert!(crate::native::client::game::wks::WKSContentInventoryItem::WKS_ITEM_ID_OFFSET == 80);
  assert!(crate::native::client::game::wks::WKSContentInventoryItem::WKS_ITEM_QUANTITY_OFFSET == 84);
  assert!(crate::native::client::game::wks::WKSContentInventoryItem::WKS_ITEM_FLAGS_OFFSET == 86);
  assert!(crate::native::client::game::wks::WKSContentInventoryItem::WKS_ITEM_COLLECTABILITY_OFFSET == 88);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::WKSContentInventoryProvider>() == 168);
  assert!(align_of::<crate::native::client::game::wks::WKSContentInventoryProvider>() == 8);
  assert!(crate::native::client::game::wks::WKSContentInventoryProvider::CONTENT_INVENTORY_PROVIDER_OFFSET == 0);
  assert!(crate::native::client::game::wks::WKSContentInventoryProvider::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::wks::WKSContentInventoryProvider::COSMOPOUCH1_OFFSET == 40);
  assert!(crate::native::client::game::wks::WKSContentInventoryProvider::COSMOPOUCH2_OFFSET == 104);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::WKSManager>() == 4688);
  assert!(align_of::<crate::native::client::game::wks::WKSManager>() == 8);
  assert!(crate::native::client::game::wks::WKSManager::CHARACTER_MANAGER_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::wks::WKSManager::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::wks::WKSManager::TERRITORY_ID_OFFSET == 24);
  assert!(crate::native::client::game::wks::WKSManager::IS_LOADED_OFFSET == 26);
  assert!(crate::native::client::game::wks::WKSManager::STATE_OFFSET == 80);
  assert!(crate::native::client::game::wks::WKSManager::DEV_GRADE_OFFSET == 90);
  assert!(crate::native::client::game::wks::WKSManager::CURRENT_FATE_CONTROL_ROW_ID_OFFSET == 96);
  assert!(crate::native::client::game::wks::WKSManager::CURRENT_FATE_ID_OFFSET == 98);
  assert!(crate::native::client::game::wks::WKSManager::CURRENT_MISSION_UNIT_ROW_ID_OFFSET == 3712);
  assert!(crate::native::client::game::wks::WKSManager::CURRENT_SCORE_OFFSET == 3724);
  assert!(crate::native::client::game::wks::WKSManager::CURRENT_RANK_OFFSET == 3728);
  assert!(crate::native::client::game::wks::WKSManager::COLLECTED_TOTAL_OFFSET == 3734);
  assert!(crate::native::client::game::wks::WKSManager::COLLECTED_INDIVIDUAL_OFFSET == 3736);
  assert!(crate::native::client::game::wks::WKSManager::FISHING_BAIT_OFFSET == 3780);
  assert!(crate::native::client::game::wks::WKSManager::_MISSION_COMPLETION_FLAGS_OFFSET == 3793);
  assert!(crate::native::client::game::wks::WKSManager::_MISSION_GOLD_FLAGS_OFFSET == 4006);
  assert!(crate::native::client::game::wks::WKSManager::_SCORES_OFFSET == 4220);
  assert!(crate::native::client::game::wks::WKSManager::LIVELY_ACTOR_GROUP_TABLE_OFFSET == 4344);
  assert!(crate::native::client::game::wks::WKSManager::SHARED_GROUP_MODULE_OFFSET == 4352);
  assert!(crate::native::client::game::wks::WKSManager::MECHA_EVENT_MODULE_OFFSET == 4360);
  assert!(crate::native::client::game::wks::WKSManager::JOB_STATE_MODULE_OFFSET == 4368);
  assert!(crate::native::client::game::wks::WKSManager::ACHIEVEMENT_MODULE_OFFSET == 4376);
  assert!(crate::native::client::game::wks::WKSManager::EMERGENCY_MODULE_OFFSET == 4384);
  assert!(crate::native::client::game::wks::WKSManager::FORTUNE_MODULE_OFFSET == 4392);
  assert!(crate::native::client::game::wks::WKSManager::PRAISE_HOLOGRAM_MODULE_OFFSET == 4400);
  assert!(crate::native::client::game::wks::WKSManager::MISSION_MODULE_OFFSET == 4408);
  assert!(crate::native::client::game::wks::WKSManager::RESEARCH_MODULE_OFFSET == 4416);
  assert!(crate::native::client::game::wks::WKSManager::LOG_MODULE_OFFSET == 4424);
  assert!(crate::native::client::game::wks::WKSManager::TREASURE_MODULE_OFFSET == 4432);
  assert!(crate::native::client::game::wks::WKSManager::MODULES_OFFSET == 4440);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::WKSMechaEvent>() == 33472);
  assert!(align_of::<crate::native::client::game::wks::WKSMechaEvent>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, stage_handler1) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, stage_handler2) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, stage_handler3) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, stage_handler4) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, stage_handler5) == 64);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, stage_handler6) == 80);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, stage_handler7) == 96);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, map_marker_ptrs) == 25280);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, _map_markers) == 25304);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, yes_no_addon_id) == 33344);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, yes_no_shown) == 33348);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, current_state_handler) == 33352);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::WKSMechaEvent,
      wks_mecha_event_data_row_ptr
    ) == 33360
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::WKSMechaEvent,
      wks_mecha_event_data_row_id
    ) == 33368
  );
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, flags) == 33372);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, event_start_timestamp) == 33376);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, event_end_timestamp) == 33380);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::WKSMechaEvent,
      pilot_registration_start_timestamp
    ) == 33384
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::WKSMechaEvent,
      pilot_registration_end_timestamp
    ) == 33388
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::WKSMechaEvent,
      teleport_start_timestamp
    ) == 33392
  );
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, event_progress) == 33412);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, event_progress_max) == 33416);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, contribution) == 33420);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, personal_progress) == 33428);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, personal_progress_max) == 33432);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEvent, enabled_auto_targeting) == 33436);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::WKSMechaEventMapMarker>() == 200);
  assert!(align_of::<crate::native::client::game::wks::WKSMechaEventMapMarker>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEventMapMarker, name) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::WKSMechaEventMapMarker,
      map_marker_data
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::WKSMechaEventMapMarker,
      wks_mecha_event_data_row_id
    ) == 184
  );
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEventMapMarker, layout_id) == 188);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEventMapMarker, icon) == 192);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEventMapMarker, type_) == 196);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEventMapMarker, flags) == 197);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::WKSMechaEventMapMarker,
      map_marker_data_flags
    ) == 198
  );
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSMechaEventMapMarker, unk_c7) == 199);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::WKSMechaEventStageHandlerBase>() == 16);
  assert!(align_of::<crate::native::client::game::wks::WKSMechaEventStageHandlerBase>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::WKSMechaEventStageHandlerBase,
      virtual_table
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::WKSMechaEventStageHandlerBase,
      owner_event
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::WKSMissionModule>() == 24);
  assert!(align_of::<crate::native::client::game::wks::WKSMissionModule>() == 8);
  assert!(crate::native::client::game::wks::WKSMissionModule::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::wks::WKSMissionModule::WKS_MODULE_BASE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::WKSModuleBase>() == 8);
  assert!(align_of::<crate::native::client::game::wks::WKSModuleBase>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::WKSModuleBase, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::WKSResearchModule>() == 200);
  assert!(align_of::<crate::native::client::game::wks::WKSResearchModule>() == 8);
  assert!(crate::native::client::game::wks::WKSResearchModule::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::wks::WKSResearchModule::WKS_MODULE_BASE_OFFSET == 0);
  assert!(crate::native::client::game::wks::WKSResearchModule::_ANALYSIS_OFFSET == 8);
  assert!(crate::native::client::game::wks::WKSResearchModule::_CURRENT_STAGES_OFFSET == 162);
  assert!(crate::native::client::game::wks::WKSResearchModule::_UNLOCKED_STAGES_OFFSET == 173);
  assert!(crate::native::client::game::wks::WKSResearchModule::_RATE_PERCENTAGES_OFFSET == 184);
  assert!(crate::native::client::game::wks::WKSResearchModule::IS_LOADED_OFFSET == 192);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::wks_content_inventory_container_members::WKSContentInventoryContainerVirtualTable>() == 80);
  assert!(align_of::<crate::native::client::game::wks::wks_content_inventory_container_members::WKSContentInventoryContainerVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::wks_content_inventory_container_members::WKSContentInventoryContainerVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::wks_content_inventory_container_members::WKSContentInventoryContainerVirtualTable, set_inventory_type) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::wks_content_inventory_container_members::WKSContentInventoryContainerVirtualTable, clear) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::wks_content_inventory_container_members::WKSContentInventoryContainerVirtualTable, get_size) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::wks_content_inventory_container_members::WKSContentInventoryContainerVirtualTable, get_inventory_slot) == 40);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::wks_content_inventory_container_members::WKSContentInventoryContainerVirtualTable, get_inventory_type) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::wks_content_inventory_container_members::WKSContentInventoryContainerVirtualTable, clear_items) == 56);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::wks_content_inventory_container_members::WKSContentInventoryContainerVirtualTable, set_item) == 64);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::wks_content_inventory_container_members::WKSContentInventoryContainerVirtualTable, set_item_ex) == 72);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable>(
    ) == 200
  );
  assert!(
    align_of::<crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      copy
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      equal_to
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      is_empty
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      clear
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      get_base_item_id
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      get_item_id
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      set_item_id
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      get_inventory_type
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      set_inventory_type
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      get_slot
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      set_slot
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      get_quantity
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      set_quantity
    ) == 104
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      get_spiritbond_or_collectability
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      set_spiritbond_or_collectability
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      get_flags
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      set_flags
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      is_high_quality
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      set_is_high_quality
    ) == 152
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      is_collectable
    ) == 176
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      get_collectability
    ) == 184
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable,
      set_collectability
    ) == 192
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::client::game::wks::wks_content_inventory_provider_members::WKSContentInventoryProviderVirtualTable
    >() ==
      88
  );
  assert!(
    align_of::<
      crate::native::client::game::wks::wks_content_inventory_provider_members::WKSContentInventoryProviderVirtualTable
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_provider_members::WKSContentInventoryProviderVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_provider_members::WKSContentInventoryProviderVirtualTable,
      has_inventory_container
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_provider_members::WKSContentInventoryProviderVirtualTable,
      is_valid_territory_type
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_provider_members::WKSContentInventoryProviderVirtualTable,
      setup
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_provider_members::WKSContentInventoryProviderVirtualTable,
      update
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_provider_members::WKSContentInventoryProviderVirtualTable,
      get_inventory_slot
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_content_inventory_provider_members::WKSContentInventoryProviderVirtualTable,
      get_inventory_container
    ) == 80
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::wks_manager_members::WKSJobState>() == 328);
  assert!(align_of::<crate::native::client::game::wks::wks_manager_members::WKSJobState>() == 8);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSJobState::_MISSION_CLASSES_OFFSET == 0);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSJobState::EXTRA_BASIC_MISSION_OFFSET == 176);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSJobState::SEQUENTIAL_MISSIONS_OFFSET == 192);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSJobState::PROVISIONAL_MISSIONS_OFFSET == 216);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSJobState::CRITICAL_MISSIONS_OFFSET == 240);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSJobState::CRITICAL_MISSION_DATA_OFFSET == 264);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSJobState::CRITICAL_MISSION_TIMESTAMP_OFFSET == 264);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSJobState::_MASTER_MISSIONS_OFFSET == 272);
  assert!(
    crate::native::client::game::wks::wks_manager_members::WKSJobState::BONUS_MASTER_MISSION_UNIT_ID_OFFSET == 320
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::wks_manager_members::WKSManagerVirtualTable>() == 48);
  assert!(align_of::<crate::native::client::game::wks::wks_manager_members::WKSManagerVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_manager_members::WKSManagerVirtualTable,
      dtor
    ) == 40
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::wks_manager_members::WKSMasterMissionState>() == 16);
  assert!(align_of::<crate::native::client::game::wks::wks_manager_members::WKSMasterMissionState>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_manager_members::WKSMasterMissionState,
      wks_mission_state
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_manager_members::WKSMasterMissionState,
      unk_c
    ) == 12
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::wks_manager_members::WKSMissionClassState>() == 44);
  assert!(align_of::<crate::native::client::game::wks::wks_manager_members::WKSMissionClassState>() == 4);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSMissionClassState::_MISSIONS_OFFSET == 0);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSMissionClassState::UNK24_OFFSET == 36);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSMissionClassState::UNK26_OFFSET == 38);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::wks_manager_members::WKSMissionState>() == 12);
  assert!(align_of::<crate::native::client::game::wks::wks_manager_members::WKSMissionState>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_manager_members::WKSMissionState,
      mission_unit_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_manager_members::WKSMissionState,
      mission_flag
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_manager_members::WKSMissionState,
      unk8
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_manager_members::WKSMissionState,
      unk9
    ) == 9
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_manager_members::WKSMissionState,
      condition
    ) == 10
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::wks_manager_members::WKSState>() == 4232);
  assert!(align_of::<crate::native::client::game::wks::wks_manager_members::WKSState>() == 4);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::UNK00_OFFSET == 0);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::UNK01_OFFSET == 1);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::PROJECT_STATE_OFFSET == 4);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::UNK08_OFFSET == 8);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::DEV_GRADE_OFFSET == 10);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::PROJECT_TIMESTAMP_OFFSET == 12);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::CURRENT_FATE_CONTROL_ROW_ID_OFFSET == 16);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::CURRENT_FATE_ID_OFFSET == 18);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::UNK14_OFFSET == 20);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::CURRENT_PLANET_INDEX_OFFSET == 21);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::LATEST_PLANET_INDEX_OFFSET == 22);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::_JOB_STATES_OFFSET == 24);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::CURRENT_MISSION_OFFSET == 3632);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::CURRENT_MISSION_UNIT_ROW_ID_OFFSET == 3632);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::CURRENT_SCORE_OFFSET == 3644);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::CURRENT_RANK_OFFSET == 3648);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::COLLECTED_TOTAL_OFFSET == 3654);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::COLLECTED_INDIVIDUAL_OFFSET == 3656);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::CONSECUTIVE_GOLD_COUNT_OFFSET == 3696);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::FISHING_BAIT_OFFSET == 3700);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::_MISSION_COMPLETION_FLAGS_OFFSET == 3713);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::_MISSION_GOLD_FLAGS_OFFSET == 3926);
  assert!(crate::native::client::game::wks::wks_manager_members::WKSState::_SCORES_OFFSET == 4140);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::game::wks::wks_mecha_event_module_members::WKSMechaEventModuleVirtualTable>() ==
      24
  );
  assert!(
    align_of::<crate::native::client::game::wks::wks_mecha_event_module_members::WKSMechaEventModuleVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_mecha_event_module_members::WKSMechaEventModuleVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_mecha_event_module_members::WKSMechaEventModuleVirtualTable,
      set_int_data
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_mecha_event_module_members::WKSMechaEventModuleVirtualTable,
      process_packet
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::wks_mecha_event_stage_handler_base_members::WKSMechaEventStageHandlerBaseVirtualTable>() == 40);
  assert!(align_of::<crate::native::client::game::wks::wks_mecha_event_stage_handler_base_members::WKSMechaEventStageHandlerBaseVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::wks::wks_mecha_event_stage_handler_base_members::WKSMechaEventStageHandlerBaseVirtualTable, get_stage_index) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::wks_mission_module_members::MissionState>() == 64);
  assert!(align_of::<crate::native::client::game::wks::wks_mission_module_members::MissionState>() == 4);
  assert!(crate::native::client::game::wks::wks_mission_module_members::MissionState::MISSION_UNIT_ROW_ID_OFFSET == 0);
  assert!(crate::native::client::game::wks::wks_mission_module_members::MissionState::SCORE_OFFSET == 12);
  assert!(crate::native::client::game::wks::wks_mission_module_members::MissionState::SCORE_U_INT_OFFSET == 12);
  assert!(crate::native::client::game::wks::wks_mission_module_members::MissionState::RANK_OFFSET == 16);
  assert!(crate::native::client::game::wks::wks_mission_module_members::MissionState::UNK14_OFFSET == 20);
  assert!(crate::native::client::game::wks::wks_mission_module_members::MissionState::COLLECTED_TOTAL_OFFSET == 22);
  assert!(
    crate::native::client::game::wks::wks_mission_module_members::MissionState::COLLECTED_INDIVIDUAL_OFFSET == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::game::wks::wks_mission_module_members::WKSMissionModuleVirtualTable>() == 24
  );
  assert!(
    align_of::<crate::native::client::game::wks::wks_mission_module_members::WKSMissionModuleVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_mission_module_members::WKSMissionModuleVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_mission_module_members::WKSMissionModuleVirtualTable,
      set_int_data
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_mission_module_members::WKSMissionModuleVirtualTable,
      process_packet
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::wks::wks_module_base_members::WKSModuleBaseVirtualTable>() == 24);
  assert!(align_of::<crate::native::client::game::wks::wks_module_base_members::WKSModuleBaseVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_module_base_members::WKSModuleBaseVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_module_base_members::WKSModuleBaseVirtualTable,
      set_int_data
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_module_base_members::WKSModuleBaseVirtualTable,
      process_packet
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::game::wks::wks_research_module_members::WKSResearchModuleVirtualTable>() == 24
  );
  assert!(
    align_of::<crate::native::client::game::wks::wks_research_module_members::WKSResearchModuleVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_research_module_members::WKSResearchModuleVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_research_module_members::WKSResearchModuleVirtualTable,
      set_int_data
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::wks::wks_research_module_members::WKSResearchModuleVirtualTable,
      process_packet
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::workshop_territory_members::WorkshopTerritoryVirtualTable>() == 56);
  assert!(align_of::<crate::native::client::game::workshop_territory_members::WorkshopTerritoryVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::workshop_territory_members::WorkshopTerritoryVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::workshop_territory_members::WorkshopTerritoryVirtualTable,
      update
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::workshop_territory_members::WorkshopTerritoryVirtualTable,
      is_loaded
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::workshop_territory_members::WorkshopTerritoryVirtualTable,
      get_territory_type
    ) == 48
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::game::zone_shared_group_manager_members::ZoneSharedGroupManagerVirtualTable>() ==
      8
  );
  assert!(
    align_of::<crate::native::client::game::zone_shared_group_manager_members::ZoneSharedGroupManagerVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::zone_shared_group_manager_members::ZoneSharedGroupManagerVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::AllocatorLowLevel>() == 24);
  assert!(align_of::<crate::native::client::graphics::AllocatorLowLevel>() == 8);
  assert!(crate::native::client::graphics::AllocatorLowLevel::I_ALLOCATOR_OFFSET == 0);
  assert!(crate::native::client::graphics::AllocatorLowLevel::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::AllocatorLowLevel::MEMORY_SPACE_OFFSET == 8);
  assert!(crate::native::client::graphics::AllocatorLowLevel::NAME_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::AllocatorManager>() == 440);
  assert!(align_of::<crate::native::client::graphics::AllocatorManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::AllocatorManager, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::AllocatorManager, _allocators) == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::AllocatorManager, _low_level_allocators) == 112);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::AllocatorPool>() == 384);
  assert!(align_of::<crate::native::client::graphics::AllocatorPool>() == 8);
  assert!(crate::native::client::graphics::AllocatorPool::I_ALLOCATOR_OFFSET == 0);
  assert!(crate::native::client::graphics::AllocatorPool::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::AllocatorPool::BACKING_OFFSET == 264);
  assert!(crate::native::client::graphics::AllocatorPool::CHUNKS_OFFSET == 272);
  assert!(crate::native::client::graphics::AllocatorPool::CHUNK_COUNT_OFFSET == 304);
  assert!(crate::native::client::graphics::AllocatorPool::RESERVED_BYTES_OFFSET == 312);
  assert!(crate::native::client::graphics::AllocatorPool::USED_BYTES_OFFSET == 320);
  assert!(crate::native::client::graphics::AllocatorPool::LOCK_OFFSET == 344);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::ByteColor>() == 4);
  assert!(align_of::<crate::native::client::graphics::ByteColor>() == 4);
  assert!(crate::native::client::graphics::ByteColor::R_OFFSET == 0);
  assert!(crate::native::client::graphics::ByteColor::RGBA_OFFSET == 0);
  assert!(crate::native::client::graphics::ByteColor::G_OFFSET == 1);
  assert!(crate::native::client::graphics::ByteColor::B_OFFSET == 2);
  assert!(crate::native::client::graphics::ByteColor::A_OFFSET == 3);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::IAllocator>() == 8);
  assert!(align_of::<crate::native::client::graphics::IAllocator>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::IAllocator, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::JobSystem>() == 192);
  assert!(align_of::<crate::native::client::graphics::JobSystem>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::JobSystem, writers) == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::JobSystem, writer_count) == 16);
  assert!(core::mem::offset_of!(crate::native::client::graphics::JobSystem, next_writer) == 20);
  assert!(core::mem::offset_of!(crate::native::client::graphics::JobSystem, job_list) == 24);
  assert!(core::mem::offset_of!(crate::native::client::graphics::JobSystem, callback_this_arg) == 32);
  assert!(core::mem::offset_of!(crate::native::client::graphics::JobSystem, callback_function) == 40);
  assert!(core::mem::offset_of!(crate::native::client::graphics::JobSystem, _block_chunks) == 48);
  assert!(core::mem::offset_of!(crate::native::client::graphics::JobSystem, block_count) == 176);
  assert!(core::mem::offset_of!(crate::native::client::graphics::JobSystem, next_block) == 180);
  assert!(core::mem::offset_of!(crate::native::client::graphics::JobSystem, next_item) == 184);
  assert!(core::mem::offset_of!(crate::native::client::graphics::JobSystem, claim_per_item) == 188);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::Ray>() == 32);
  assert!(align_of::<crate::native::client::graphics::Ray>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::graphics::Ray, origin) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::Ray, direction) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::ReferencedClassBase>() == 16);
  assert!(align_of::<crate::native::client::graphics::ReferencedClassBase>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::ReferencedClassBase, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::ReferencedClassBase, ref_count) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::Singleton>() == 8);
  assert!(align_of::<crate::native::client::graphics::Singleton>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::Singleton, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::Transform>() == 48);
  assert!(align_of::<crate::native::client::graphics::Transform>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::graphics::Transform, position) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::Transform, rotation) == 16);
  assert!(core::mem::offset_of!(crate::native::client::graphics::Transform, scale) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::allocator_low_level_members::AllocatorLowLevelVirtualTable>() == 80
  );
  assert!(
    align_of::<crate::native::client::graphics::allocator_low_level_members::AllocatorLowLevelVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::allocator_low_level_members::AllocatorLowLevelVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::allocator_low_level_members::AllocatorLowLevelVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::allocator_low_level_members::AllocatorLowLevelVirtualTable,
      allocate
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::allocator_low_level_members::AllocatorLowLevelVirtualTable,
      reallocate
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::allocator_low_level_members::AllocatorLowLevelVirtualTable,
      free
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::allocator_low_level_members::AllocatorLowLevelVirtualTable,
      get_size
    ) == 72
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::allocator_manager_members::AllocatorManagerVirtualTable>() == 16);
  assert!(align_of::<crate::native::client::graphics::allocator_manager_members::AllocatorManagerVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::allocator_manager_members::AllocatorManagerVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::allocator_manager_members::AllocatorManagerVirtualTable,
      cleanup
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::allocator_pool_members::AllocatorPoolVirtualTable>() == 80);
  assert!(align_of::<crate::native::client::graphics::allocator_pool_members::AllocatorPoolVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::allocator_pool_members::AllocatorPoolVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::allocator_pool_members::AllocatorPoolVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::allocator_pool_members::AllocatorPoolVirtualTable,
      allocate
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::allocator_pool_members::AllocatorPoolVirtualTable,
      reallocate
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::allocator_pool_members::AllocatorPoolVirtualTable,
      free
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::allocator_pool_members::AllocatorPoolVirtualTable,
      get_size
    ) == 72
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::animation::AnimationController>() == 88);
  assert!(align_of::<crate::native::client::graphics::animation::AnimationController>() == 8);
  assert!(crate::native::client::graphics::animation::AnimationController::REFERENCED_CLASS_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::animation::AnimationController::VIRTUAL_TABLE_OFFSET == 0);
  assert!(
    crate::native::client::graphics::animation::AnimationController::HKA_DEFAULT_ANIMATION_CONTROL_LISTENER_OFFSET ==
      16
  );
  assert!(crate::native::client::graphics::animation::AnimationController::_LISTENERS_OFFSET == 24);
  assert!(crate::native::client::graphics::animation::AnimationController::HAVOK_ANIMATION_CONTROL_OFFSET == 56);
  assert!(crate::native::client::graphics::animation::AnimationController::PAP_RESOURCE_HANDLE_OFFSET == 64);
  assert!(crate::native::client::graphics::animation::AnimationController::UNK48_OFFSET == 72);
  assert!(crate::native::client::graphics::animation::AnimationController::INTRO_DURATION_FRAMES_OFFSET == 80);
  assert!(crate::native::client::graphics::animation::AnimationController::IS_IN_INTRO_OFFSET == 82);
  assert!(crate::native::client::graphics::animation::AnimationController::HAVOK_ANIMATED_SKELETON_INDEX_OFFSET == 83);
  assert!(crate::native::client::graphics::animation::AnimationController::CURRENT_WEIGHT_OFFSET == 84);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::animation::AnimationControllerHandle>() == 40);
  assert!(align_of::<crate::native::client::graphics::animation::AnimationControllerHandle>() == 8);
  assert!(crate::native::client::graphics::animation::AnimationControllerHandle::REFERENCED_CLASS_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::animation::AnimationControllerHandle::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::animation::AnimationControllerHandle::PRE_PAUSE_PLAY_SPEED_OFFSET == 16);
  assert!(crate::native::client::graphics::animation::AnimationControllerHandle::IS_PAUSED_OFFSET == 20);
  assert!(crate::native::client::graphics::animation::AnimationControllerHandle::CONTROLLERS_OFFSET == 24);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::animation::AnimationResourceHandle>() == 248);
  assert!(align_of::<crate::native::client::graphics::animation::AnimationResourceHandle>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::animation::AnimationResourceHandle,
      skeleton_resource_handle
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::animation::AnimationResourceHandle,
      _pap_vectors
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::animation::IAnimationControllerListener>() == 8);
  assert!(align_of::<crate::native::client::graphics::animation::IAnimationControllerListener>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::animation::IAnimationControllerListener,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::animation::PlayAnimationParams>() == 24);
  assert!(align_of::<crate::native::client::graphics::animation::PlayAnimationParams>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::animation::PlayAnimationParams, unk0) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::animation::PlayAnimationParams,
      ease_time
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::animation::PlayAnimationParams,
      control_listener
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::animation::PlayAnimationParams,
      max_cycles
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::animation::PlayAnimationParams,
      start_time_frames
    ) == 18
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::animation::PlayAnimationParams,
      end_time_frames
    ) == 20
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::animation::PlayAnimationParams, unk16) == 22);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::animation::StopControllerParams>() == 8);
  assert!(align_of::<crate::native::client::graphics::animation::StopControllerParams>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::graphics::animation::StopControllerParams, unk0) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::animation::StopControllerParams,
      ease_time
    ) == 4
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::animation::animation_controller_handle_members::AnimationControllerHandleVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::animation::animation_controller_handle_members::AnimationControllerHandleVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::animation::animation_controller_handle_members::AnimationControllerHandleVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::animation::animation_controller_handle_members::AnimationControllerHandleVirtualTable, cleanup) == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::animation::animation_controller_handle_members::AnimationControllerHandleVirtualTable, inc_ref) == 16);
  assert!(core::mem::offset_of!(crate::native::client::graphics::animation::animation_controller_handle_members::AnimationControllerHandleVirtualTable, dec_ref) == 24);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::animation::animation_controller_members::AnimationControllerVirtualTable>(
    ) == 32
  );
  assert!(
    align_of::<crate::native::client::graphics::animation::animation_controller_members::AnimationControllerVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::animation::animation_controller_members::AnimationControllerVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::animation::animation_controller_members::AnimationControllerVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::animation::animation_controller_members::AnimationControllerVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::animation::animation_controller_members::AnimationControllerVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::animation::i_animation_controller_listener_members::IAnimationControllerListenerVirtualTable>() == 72);
  assert!(align_of::<crate::native::client::graphics::animation::i_animation_controller_listener_members::IAnimationControllerListenerVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::animation::i_animation_controller_listener_members::IAnimationControllerListenerVirtualTable, controller_ease_in_finished) == 16);
  assert!(core::mem::offset_of!(crate::native::client::graphics::animation::i_animation_controller_listener_members::IAnimationControllerListenerVirtualTable, controller_ease_out_finished) == 24);
  assert!(core::mem::offset_of!(crate::native::client::graphics::animation::i_animation_controller_listener_members::IAnimationControllerListenerVirtualTable, controller_loop_overflow) == 32);
  assert!(core::mem::offset_of!(crate::native::client::graphics::animation::i_animation_controller_listener_members::IAnimationControllerListenerVirtualTable, controller_loop_underflow) == 40);
  assert!(core::mem::offset_of!(crate::native::client::graphics::animation::i_animation_controller_listener_members::IAnimationControllerListenerVirtualTable, controller_stop) == 56);
  assert!(core::mem::offset_of!(crate::native::client::graphics::animation::i_animation_controller_listener_members::IAnimationControllerListenerVirtualTable, controller_created) == 64);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::culling::CullingManager>() == 9824);
  assert!(align_of::<crate::native::client::graphics::culling::CullingManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::culling::CullingManager, objects) == 16);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::culling::CullingManager,
      object_slot_mask
    ) == 24
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::culling::CullingManager, visibility) == 32);
  assert!(core::mem::offset_of!(crate::native::client::graphics::culling::CullingManager, culling_jobs) == 8360);
  assert!(core::mem::offset_of!(crate::native::client::graphics::culling::CullingManager, callback_jobs) == 8552);
  assert!(core::mem::offset_of!(crate::native::client::graphics::culling::CullingManager, occluder_jobs) == 8744);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::culling::CullingManager,
      occlusion_test_jobs
    ) == 8936
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::culling::CullingManager,
      render_callback_jobs
    ) == 9128
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::culling::CullingManager, culling_grid) == 9336);
  assert!(core::mem::offset_of!(crate::native::client::graphics::culling::CullingManager, occluders) == 9344);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::culling::CullingManager,
      occlusion_depth
    ) == 9360
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::culling::CullingManager,
      occlusion_min_depth
    ) == 9368
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::culling::CullingManager,
      occlusion_width
    ) == 9372
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::culling::CullingManager,
      occlusion_height
    ) == 9376
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::culling::CullingManager,
      occlusion_test_count
    ) == 9800
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::culling::CullingManager, occluded_count) == 9804);
  assert!(core::mem::offset_of!(crate::native::client::graphics::culling::CullingManager, occluder_count) == 9808);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::culling::culling_manager_members::RenderCallbackJobItem>() == 64);
  assert!(align_of::<crate::native::client::graphics::culling::culling_manager_members::RenderCallbackJobItem>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::culling::culling_manager_members::RenderCallbackJobItem,
      type_
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::culling::culling_manager_members::RenderCallbackJobItem,
      object_slots
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::culling::culling_manager_members::RenderCallbackJobItem,
      view_slot
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::culling::culling_manager_members::RenderCallbackJobItem,
      view_index
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::culling::culling_manager_members::RenderCallbackJobItem,
      start
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::culling::culling_manager_members::RenderCallbackJobItem,
      count
    ) == 52
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::environment::EnvColorFilterParameters>() == 92);
  assert!(align_of::<crate::native::client::graphics::environment::EnvColorFilterParameters>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvColorFilterParameters,
      curve
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvColorFilterParameters,
      hue
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvColorFilterParameters,
      saturation
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvColorFilterParameters,
      brightness
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvColorFilterParameters,
      contrast
    ) == 28
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvColorFilterParameters,
      tint_color
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvColorFilterParameters,
      tint_strength
    ) == 44
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvColorFilterParameters,
      sepia
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvColorFilterParameters,
      monochrome
    ) == 52
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvColorFilterParameters,
      invert
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvColorFilterParameters,
      dark_saturation
    ) == 60
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvColorFilterParameters,
      dark_tint_color
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvColorFilterParameters,
      dark_threshold
    ) == 76
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvColorFilterParameters,
      dark_range
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvColorFilterParameters,
      dark_tint_strength
    ) == 84
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvColorFilterParameters,
      strength
    ) == 88
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::environment::EnvManager>() == 3056);
  assert!(align_of::<crate::native::client::graphics::environment::EnvManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::environment::EnvManager, env_scene) == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvManager,
      day_time_seconds
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvManager,
      active_transition_time
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvManager,
      current_transition_time
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvManager,
      transition_progress
    ) == 28
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::environment::EnvManager, active_weather) == 39);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvManager,
      transition_time
    ) == 40
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::environment::EnvManager, env_space) == 56);
  assert!(core::mem::offset_of!(crate::native::client::graphics::environment::EnvManager, env_state) == 88);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvManager,
      color_filter_override
    ) == 976
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::environment::EnvManager,
      env_sound_state
    ) == 1128
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::environment::EnvManager, env_simulator) == 1248);
  assert!(core::mem::offset_of!(crate::native::client::graphics::environment::EnvManager, shadow_camera) == 2272);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::environment::EnvSimulator>() == 960);
  assert!(align_of::<crate::native::client::graphics::environment::EnvSimulator>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::environment::EnvSoundState>() == 104);
  assert!(align_of::<crate::native::client::graphics::environment::EnvSoundState>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::environment::EnvSoundState, sound_data) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::environment::EnvState>() == 760);
  assert!(align_of::<crate::native::client::graphics::environment::EnvState>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::graphics::environment::EnvState, rain) == 300);
  assert!(core::mem::offset_of!(crate::native::client::graphics::environment::EnvState, color_filter) == 548);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::i_allocator_members::IAllocatorVirtualTable>() == 80);
  assert!(align_of::<crate::native::client::graphics::i_allocator_members::IAllocatorVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::i_allocator_members::IAllocatorVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::i_allocator_members::IAllocatorVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::i_allocator_members::IAllocatorVirtualTable,
      allocate
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::i_allocator_members::IAllocatorVirtualTable,
      reallocate
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::i_allocator_members::IAllocatorVirtualTable,
      free
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::i_allocator_members::IAllocatorVirtualTable,
      get_size
    ) == 72
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::job_system_members::Writer>() == 40);
  assert!(align_of::<crate::native::client::graphics::job_system_members::Writer>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::job_system_members::Writer, items) == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::job_system_members::Writer, item_count) == 16);
  assert!(core::mem::offset_of!(crate::native::client::graphics::job_system_members::Writer, owner) == 24);
  assert!(core::mem::offset_of!(crate::native::client::graphics::job_system_members::Writer, block) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_domainshader>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_domainshader>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_domainshader, _vtable) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_domainshader, vector) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_geometryshader>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_geometryshader>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_geometryshader, _vtable) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_geometryshader, vector) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_hullshader>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_hullshader>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_hullshader, _vtable) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_hullshader, vector) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_pixelshader>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_pixelshader>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_pixelshader, _vtable) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_pixelshader, vector) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_shadernode>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_shadernode>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_shadernode, _vtable) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_shadernode, vector) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_vertexshader>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_vertexshader>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_vertexshader, _vtable) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::CVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_vertexshader, vector) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::ComputeShader>() == 104);
  assert!(align_of::<crate::native::client::graphics::kernel::ComputeShader>() == 8);
  assert!(crate::native::client::graphics::kernel::ComputeShader::PV_SHADER_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::ComputeShader::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::ComputeShader::DIRECT_X_OBJECT_OFFSET == 96);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::ConstantBuffer>() == 112);
  assert!(align_of::<crate::native::client::graphics::kernel::ConstantBuffer>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::ConstantBuffer, byte_size) == 32);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::ConstantBuffer, flags) == 36);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::ConstantBuffer,
      unsafe_source_pointer
    ) == 40
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::ConstantBufferPointer__ffxivclientstructs_ffxiv_client_graphics_render_verticalfogplateconstants>() == 8);
  assert!(align_of::<crate::native::client::graphics::kernel::ConstantBufferPointer__ffxivclientstructs_ffxiv_client_graphics_render_verticalfogplateconstants>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::ConstantBufferPointer__ffxivclientstructs_ffxiv_client_graphics_render_verticalfogplateconstants, c_buffer) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::ConstantBufferPointer__ffxivclientstructs_ffxiv_client_graphics_render_waterplateconstants>() == 8);
  assert!(align_of::<crate::native::client::graphics::kernel::ConstantBufferPointer__ffxivclientstructs_ffxiv_client_graphics_render_waterplateconstants>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::ConstantBufferPointer__ffxivclientstructs_ffxiv_client_graphics_render_waterplateconstants, c_buffer) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::Context>() == 12152);
  assert!(align_of::<crate::native::client::graphics::kernel::Context>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Context, sort_key) == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Context, view_index) == 12);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::Context,
      command_allocation_base
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::Context,
      command_allocation_used_size
    ) == 2112
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Context, allocation_base) == 2120);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::Context, allocation_used_size) == 2128);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::DomainShader>() == 104);
  assert!(align_of::<crate::native::client::graphics::kernel::DomainShader>() == 8);
  assert!(crate::native::client::graphics::kernel::DomainShader::PV_SHADER_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::DomainShader::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::DomainShader::DIRECT_X_OBJECT_OFFSET == 96);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::GeometryShader>() == 104);
  assert!(align_of::<crate::native::client::graphics::kernel::GeometryShader>() == 8);
  assert!(crate::native::client::graphics::kernel::GeometryShader::PV_SHADER_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::GeometryShader::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::GeometryShader::DIRECT_X_OBJECT_OFFSET == 96);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::HullShader>() == 104);
  assert!(align_of::<crate::native::client::graphics::kernel::HullShader>() == 8);
  assert!(crate::native::client::graphics::kernel::HullShader::PV_SHADER_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::HullShader::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::HullShader::DIRECT_X_OBJECT_OFFSET == 96);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::ImmediateContext>() == 6232);
  assert!(align_of::<crate::native::client::graphics::kernel::ImmediateContext>() == 8);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::CURRENT_SCISSOR_RECT_OFFSET == 8);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::BACK_BUFFER_REFERENCE_OFFSET == 40);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::_CURRENT_RENDER_TARGETS_OFFSET == 40);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::CURRENT_DEPTH_STENCIL_BUFFER_OFFSET == 80);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::CURRENT_DEPTH_STATE_OFFSET == 172);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::CURRENT_STENCIL_STATE_OFFSET == 176);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::CURRENT_VERTEX_SHADER_OFFSET == 208);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::CURRENT_PIXEL_SHADER_OFFSET == 440);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::MANUAL_CLEAR_QUAD_VERTEX_SHADER_OFFSET == 1792);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::MANUAL_CLEAR_QUAD_PIXEL_SHADER_OFFSET == 1800);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::CURRENT_GEOMETRY_SHADER_OFFSET == 1840);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::CURRENT_HULL_SHADER_OFFSET == 2848);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::D3D11_DEVICE_CONTEXT_OFFSET == 3048);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::CURRENT_DOMAIN_SHADER_OFFSET == 3856);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::BLEND_STATE_FLAG_OFFSET == 6067);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::CURRENT_BLEND_STATE_OFFSET == 6068);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::D3D11_DEVICE_CONTEXT_2_OFFSET == 6072);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::CURRENT_PRIMITIVE_TOPOLOGY_OFFSET == 6104);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::COPY_VERTEX_SHADER_OFFSET == 6152);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::COPY_PIXEL_SHADER_OFFSET == 6160);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::COPY_VALID_COLOR_PIXEL_SHADER_OFFSET == 6168);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::DEPTH_COPY_VERTEX_SHADER_OFFSET == 6176);
  assert!(crate::native::client::graphics::kernel::ImmediateContext::DEPTH_COPY_PIXEL_SHADER_OFFSET == 6184);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::Notifier>() == 24);
  assert!(align_of::<crate::native::client::graphics::kernel::Notifier>() == 8);
  assert!(crate::native::client::graphics::kernel::Notifier::NOTIFIER_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::Notifier::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::Notifier::NEXT_OFFSET == 8);
  assert!(crate::native::client::graphics::kernel::Notifier::PREV_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::NotifierBase>() == 8);
  assert!(align_of::<crate::native::client::graphics::kernel::NotifierBase>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::NotifierBase, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::PVShader>() == 96);
  assert!(align_of::<crate::native::client::graphics::kernel::PVShader>() == 8);
  assert!(crate::native::client::graphics::kernel::PVShader::SHADER_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::PVShader::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::PVShader::CONSTANT_BUFFERS_OFFSET == 40);
  assert!(crate::native::client::graphics::kernel::PVShader::SAMPLERS_OFFSET == 48);
  assert!(crate::native::client::graphics::kernel::PVShader::UNKNOWNS_OFFSET == 56);
  assert!(crate::native::client::graphics::kernel::PVShader::CONSTANT_BUFFER_COUNT_OFFSET == 64);
  assert!(crate::native::client::graphics::kernel::PVShader::SAMPLER_COUNT_OFFSET == 68);
  assert!(crate::native::client::graphics::kernel::PVShader::UNK_COUNT_OFFSET == 72);
  assert!(crate::native::client::graphics::kernel::PVShader::UNK2_COUNT_OFFSET == 76);
  assert!(crate::native::client::graphics::kernel::PVShader::DXBC_BLOB_SIZE_OFFSET == 88);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::PackedBlendStateDesc>() == 4);
  assert!(align_of::<crate::native::client::graphics::kernel::PackedBlendStateDesc>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::PackedBlendStateDesc, _value) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::PackedDepthStencilDesc>() == 8);
  assert!(align_of::<crate::native::client::graphics::kernel::PackedDepthStencilDesc>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::PackedDepthStencilDesc,
      _first_part
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::PackedDepthStencilDesc,
      _second_part
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::PackedDepthStencilDesc,
      stencil_ref
    ) == 5
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::PackedDepthStencilDesc,
      stencil_read_mask
    ) == 6
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::PackedDepthStencilDesc,
      stencil_write_mask
    ) == 7
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::PackedRasterizerStateDesc>() == 4);
  assert!(align_of::<crate::native::client::graphics::kernel::PackedRasterizerStateDesc>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::PackedRasterizerStateDesc,
      _value
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::PixelShader>() == 104);
  assert!(align_of::<crate::native::client::graphics::kernel::PixelShader>() == 8);
  assert!(crate::native::client::graphics::kernel::PixelShader::PV_SHADER_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::PixelShader::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::PixelShader::DIRECT_X_OBJECT_OFFSET == 96);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::RenderCommand>() == 4);
  assert!(align_of::<crate::native::client::graphics::kernel::RenderCommand>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommand, type_) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::RenderCommandBufferGroup>() == 16);
  assert!(align_of::<crate::native::client::graphics::kernel::RenderCommandBufferGroup>() == 8);
  assert!(crate::native::client::graphics::kernel::RenderCommandBufferGroup::UNK0_OFFSET == 0);
  assert!(crate::native::client::graphics::kernel::RenderCommandBufferGroup::UNK1_OFFSET == 4);
  assert!(crate::native::client::graphics::kernel::RenderCommandBufferGroup::CLEAR_COMMAND_OFFSET == 8);
  assert!(crate::native::client::graphics::kernel::RenderCommandBufferGroup::CLEAR_DEPTH_COMMAND_OFFSET == 8);
  assert!(crate::native::client::graphics::kernel::RenderCommandBufferGroup::COMMAND_OFFSET == 8);
  assert!(crate::native::client::graphics::kernel::RenderCommandBufferGroup::SCISSORS_RECT_COMMAND_OFFSET == 8);
  assert!(
    crate::native::client::graphics::kernel::RenderCommandBufferGroup::SET_SAVE_TEXTURE_FILE_PATH_COMMAND_OFFSET == 8
  );
  assert!(crate::native::client::graphics::kernel::RenderCommandBufferGroup::SET_TARGET_COMMAND_OFFSET == 8);
  assert!(crate::native::client::graphics::kernel::RenderCommandBufferGroup::VIEWPORT_COMMAND_OFFSET == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::kernel::RenderCommandCallback>() == 32);
  assert!(align_of::<crate::native::client::graphics::kernel::RenderCommandCallback>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::kernel::RenderCommandCallback,
      render_command
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandCallback, function) == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandCallback, argument) == 16);
  assert!(core::mem::offset_of!(crate::native::client::graphics::kernel::RenderCommandCallback, flags) == 24);
};
