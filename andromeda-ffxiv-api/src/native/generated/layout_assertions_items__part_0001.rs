use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::QuestCustomTodoManager>() == 104);
  assert!(align_of::<crate::native::client::game::QuestCustomTodoManager>() == 8);
  assert!(crate::native::client::game::QuestCustomTodoManager::SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::QuestCustomTodoManager::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::QuestCustomTodoManager::_DATA8_OFFSET == 8);
  assert!(crate::native::client::game::QuestCustomTodoManager::_DATA16_OFFSET == 18);
  assert!(crate::native::client::game::QuestCustomTodoManager::FLAGS_OFFSET == 40);
  assert!(crate::native::client::game::QuestCustomTodoManager::QUEST_COUNT_OFFSET == 41);
  assert!(crate::native::client::game::QuestCustomTodoManager::_QUEST_IDS_OFFSET == 42);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::QuestCustomTodoProgressBytes>() == 5);
  assert!(align_of::<crate::native::client::game::QuestCustomTodoProgressBytes>() == 1);
  assert!(crate::native::client::game::QuestCustomTodoProgressBytes::CUR_VALUE_OFFSET == 0);
  assert!(crate::native::client::game::QuestCustomTodoProgressBytes::MAX_VALUE_OFFSET == 2);
  assert!(crate::native::client::game::QuestCustomTodoProgressBytes::DATA_TYPE_OFFSET == 4);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::QuestEffectBase>() == 16);
  assert!(align_of::<crate::native::client::game::QuestEffectBase>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::QuestEffectBase, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::QuestEffectManager>() == 424);
  assert!(align_of::<crate::native::client::game::QuestEffectManager>() == 2);
  assert!(crate::native::client::game::QuestEffectManager::_EFFECT_HANDLERS_OFFSET == 0);
  assert!(crate::native::client::game::QuestEffectManager::UNK_QUEST_ID_OFFSET == 392);
  assert!(crate::native::client::game::QuestEffectManager::UNK_QUEST_EFFECT_ID_OFFSET == 394);
  assert!(crate::native::client::game::QuestEffectManager::UNK_COLLIDER_INSTANCE_ID_OFFSET == 396);
  assert!(crate::native::client::game::QuestEffectManager::FLAGS_OFFSET == 400);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::QuestManagerBytes>() == 4242);
  assert!(align_of::<crate::native::client::game::QuestManagerBytes>() == 1);
  assert!(crate::native::client::game::QuestManagerBytes::UNK0_OFFSET == 0);
  assert!(crate::native::client::game::QuestManagerBytes::UNK2_OFFSET == 2);
  assert!(crate::native::client::game::QuestManagerBytes::UNK4_OFFSET == 4);
  assert!(crate::native::client::game::QuestManagerBytes::UNK6_OFFSET == 6);
  assert!(crate::native::client::game::QuestManagerBytes::UNK8_OFFSET == 8);
  assert!(crate::native::client::game::QuestManagerBytes::_NORMAL_QUESTS_OFFSET == 16);
  assert!(crate::native::client::game::QuestManagerBytes::_COMPLETED_QUESTS_OFFSET == 736);
  assert!(crate::native::client::game::QuestManagerBytes::_UNLOCKED_MAP_MARKERS_OFFSET == 1487);
  assert!(crate::native::client::game::QuestManagerBytes::_QUEST_REPEAT_FLAGS_OFFSET == 1551);
  assert!(crate::native::client::game::QuestManagerBytes::_DAILY_QUESTS_OFFSET == 1560);
  assert!(crate::native::client::game::QuestManagerBytes::DAILY_QUEST_SEED_OFFSET == 1752);
  assert!(crate::native::client::game::QuestManagerBytes::_COMPLETED_LEGACY_QUESTS_OFFSET == 1756);
  assert!(crate::native::client::game::QuestManagerBytes::_TRACKED_QUESTS_OFFSET == 1800);
  assert!(crate::native::client::game::QuestManagerBytes::UNK_JOURNAL_BYTE_OFFSET == 1960);
  assert!(crate::native::client::game::QuestManagerBytes::UNK_JOURNAL_WORD_OFFSET == 1961);
  assert!(crate::native::client::game::QuestManagerBytes::_UNK_ARRAY2_OFFSET == 1964);
  assert!(crate::native::client::game::QuestManagerBytes::_UNK_ARRAY3_OFFSET == 2124);
  assert!(
    crate::native::client::game::QuestManagerBytes::_SEEN_GATHERING_NOTEBOOK_DIVISION_LEVEL_RANGES_OFFSET == 2220
  );
  assert!(crate::native::client::game::QuestManagerBytes::_GATHERED_GATHERING_ITEMS_OFFSET == 2260);
  assert!(crate::native::client::game::QuestManagerBytes::SUCCESSFUL_GATHERING_CHAIN_COUNT_OFFSET == 2362);
  assert!(crate::native::client::game::QuestManagerBytes::_SEEN_CRAFTING_NOTEBOOK_DIVISION_LEVEL_RANGES_OFFSET == 2364);
  assert!(crate::native::client::game::QuestManagerBytes::_COMPLETED_RECIPES_OFFSET == 2444);
  assert!(crate::native::client::game::QuestManagerBytes::UNK_WARP_EVENT_ID_OFFSET == 3248);
  assert!(crate::native::client::game::QuestManagerBytes::UNK_STATUS_ID_OFFSET == 3252);
  assert!(crate::native::client::game::QuestManagerBytes::UNK_CB8_OFFSET == 3256);
  assert!(crate::native::client::game::QuestManagerBytes::_BEAST_REPUTATION_OFFSET == 3304);
  assert!(crate::native::client::game::QuestManagerBytes::_LEVE_QUESTS_OFFSET == 3624);
  assert!(crate::native::client::game::QuestManagerBytes::NUM_LEVE_ALLOWANCES_OFFSET == 4008);
  assert!(crate::native::client::game::QuestManagerBytes::UNK_FA9_OFFSET == 4009);
  assert!(crate::native::client::game::QuestManagerBytes::UNK_FAB_OFFSET == 4011);
  assert!(crate::native::client::game::QuestManagerBytes::_COMPLETED_LEVE_QUESTS_OFFSET == 4016);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::RaceChocoboAttributeValues>() == 20);
  assert!(align_of::<crate::native::client::game::RaceChocoboAttributeValues>() == 4);
  assert!(crate::native::client::game::RaceChocoboAttributeValues::MAXIMUM_SPEED_OFFSET == 0);
  assert!(crate::native::client::game::RaceChocoboAttributeValues::_VALUES_OFFSET == 0);
  assert!(crate::native::client::game::RaceChocoboAttributeValues::ACCELERATION_OFFSET == 4);
  assert!(crate::native::client::game::RaceChocoboAttributeValues::ENDURANCE_OFFSET == 8);
  assert!(crate::native::client::game::RaceChocoboAttributeValues::STAMINA_OFFSET == 12);
  assert!(crate::native::client::game::RaceChocoboAttributeValues::CUNNING_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::RaceChocoboManagerBytes>() == 38);
  assert!(align_of::<crate::native::client::game::RaceChocoboManagerBytes>() == 1);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::EVENT_ID_OFFSET == 0);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::STATE_OFFSET == 4);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::MAXIMUM_SPEED_OFFSET == 8);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::ACCELERATION_OFFSET == 9);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::ENDURANCE_OFFSET == 10);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::STAMINA_OFFSET == 11);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::CUNNING_OFFSET == 12);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::PARAMETERS_OFFSET == 13);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::FATHER_PARAMETERS_OFFSET == 14);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::MOTHER_PARAMETERS_OFFSET == 16);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::ABILITY_HEREDITARY_OFFSET == 18);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::ABILITY_LEARNED_OFFSET == 19);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::UNK14_OFFSET == 20);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::NAME_FIRST_OFFSET == 22);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::NAME_LAST_OFFSET == 24);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::RANK_OFFSET == 26);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::EXPERIENCE_CURRENT_OFFSET == 28);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::EXPERIENCE_MAX_OFFSET == 30);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::COLOR_OFFSET == 32);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::GEAR_HEAD_OFFSET == 33);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::GEAR_BODY_OFFSET == 34);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::GEAR_LEGS_OFFSET == 35);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::SESSIONS_AVAILABLE_OFFSET == 36);
  assert!(crate::native::client::game::RaceChocoboManagerBytes::UNK25_OFFSET == 37);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::RankData>() == 4);
  assert!(align_of::<crate::native::client::game::RankData>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::game::RankData, _counts) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::RecastDetail>() == 20);
  assert!(align_of::<crate::native::client::game::RecastDetail>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::RecastDetail, is_active) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::RecastDetail, action_id) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::RecastDetail, elapsed) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::RecastDetail, total) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::RepairManager>() == 120);
  assert!(align_of::<crate::native::client::game::RepairManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::RepairManager, item_sheet) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::RepairManager, sheet_waiter) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::RetainerManager>() == 784);
  assert!(align_of::<crate::native::client::game::RetainerManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::RetainerManager, _retainers) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::RetainerManager, _display_order) == 720);
  assert!(core::mem::offset_of!(crate::native::client::game::RetainerManager, is_ready) == 730);
  assert!(core::mem::offset_of!(crate::native::client::game::RetainerManager, max_retainer_entitlement) == 731);
  assert!(core::mem::offset_of!(crate::native::client::game::RetainerManager, last_selected_retainer_id) == 736);
  assert!(core::mem::offset_of!(crate::native::client::game::RetainerManager, retainer_object_id) == 744);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::SatisfactionSupplyManagerBytes>() == 807);
  assert!(align_of::<crate::native::client::game::SatisfactionSupplyManagerBytes>() == 1);
  assert!(crate::native::client::game::SatisfactionSupplyManagerBytes::SUPPLY_SEED_OFFSET == 0);
  assert!(crate::native::client::game::SatisfactionSupplyManagerBytes::BONUS_GUARANTEE_ROW_ID_OFFSET == 1);
  assert!(crate::native::client::game::SatisfactionSupplyManagerBytes::_SATISFACTION_OFFSET == 2);
  assert!(crate::native::client::game::SatisfactionSupplyManagerBytes::_SATISFACTION_RANKS_OFFSET == 26);
  assert!(crate::native::client::game::SatisfactionSupplyManagerBytes::_USED_ALLOWANCES_OFFSET == 38);
  assert!(crate::native::client::game::SatisfactionSupplyManagerBytes::CURRENT_NPC_OFFSET == 50);
  assert!(crate::native::client::game::SatisfactionSupplyManagerBytes::CURRENT_SUPPLY_ROW_ID_OFFSET == 52);
  assert!(crate::native::client::game::SatisfactionSupplyManagerBytes::_CURRENT_SUPPLY_SUB_ROW_IDS_OFFSET == 54);
  assert!(crate::native::client::game::SatisfactionSupplyManagerBytes::_CURRENT_SUPPLY_REWARD_ROW_IDS_OFFSET == 62);
  assert!(crate::native::client::game::SatisfactionSupplyManagerBytes::CURRENT_NPC_INIT_IN_PROGRESS_OFFSET == 70);
  assert!(crate::native::client::game::SatisfactionSupplyManagerBytes::CURRENT_NPC_INIT_DONE_OFFSET == 71);
  assert!(crate::native::client::game::SatisfactionSupplyManagerBytes::FIXED_RANDOM_OFFSET == 112);
  assert!(
    crate::native::client::game::SatisfactionSupplyManagerBytes::TIME_ADJUSTMENT_FOR_BONUS_GUARANTEE_OFFSET == 116
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::SavedAppearanceManager>() == 40632);
  assert!(align_of::<crate::native::client::game::SavedAppearanceManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::SavedAppearanceManager, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::SavedAppearanceManager, _slot) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::SavedAppearanceSlot>() == 320);
  assert!(align_of::<crate::native::client::game::SavedAppearanceSlot>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::SavedAppearanceSlot, magic) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::SavedAppearanceSlot, version) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::SavedAppearanceSlot, customize_data) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::SavedAppearanceSlot, _label) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::SavedAppearanceSlot, is_created) == 308);
  assert!(core::mem::offset_of!(crate::native::client::game::SavedAppearanceSlot, slot_index) == 316);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ServerRequestCallbackInterface>() == 8);
  assert!(align_of::<crate::native::client::game::ServerRequestCallbackInterface>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ServerRequestCallbackInterface,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ServerRequestCallbackManager>() == 24);
  assert!(align_of::<crate::native::client::game::ServerRequestCallbackManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ServerRequestCallbackManager, callbacks) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::SpectatorCamera>() == 784);
  assert!(align_of::<crate::native::client::game::SpectatorCamera>() == 8);
  assert!(crate::native::client::game::SpectatorCamera::CAMERA_OFFSET == 0);
  assert!(crate::native::client::game::SpectatorCamera::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::SpectatorManager>() == 1248);
  assert!(align_of::<crate::native::client::game::SpectatorManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::SpectatorManager, sheet) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::SpectatorManager, waiter) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::SpectatorManager, spectator_row_id) == 140);
  assert!(core::mem::offset_of!(crate::native::client::game::SpectatorManager, unk90) == 144);
  assert!(core::mem::offset_of!(crate::native::client::game::SpectatorManager, unk94) == 148);
  assert!(core::mem::offset_of!(crate::native::client::game::SpectatorManager, unk98) == 152);
  assert!(core::mem::offset_of!(crate::native::client::game::SpectatorManager, unknown40) == 161);
  assert!(core::mem::offset_of!(crate::native::client::game::SpectatorManager, sheet_status) == 162);
  assert!(core::mem::offset_of!(crate::native::client::game::SpectatorManager, unk_da) == 218);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::Status>() == 16);
  assert!(align_of::<crate::native::client::game::Status>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::Status, status_id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::Status, param) == 2);
  assert!(core::mem::offset_of!(crate::native::client::game::Status, remaining_time) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::Status, source_object) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::StatusManager>() == 992);
  assert!(align_of::<crate::native::client::game::StatusManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::StatusManager, owner) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::StatusManager, _status) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::StatusManager, _flags) == 968);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::StatusManager,
      special_status_timer_or_direction
    ) == 976
  );
  assert!(core::mem::offset_of!(crate::native::client::game::StatusManager, num_valid_statuses) == 984);
  assert!(core::mem::offset_of!(crate::native::client::game::StatusManager, extra_flags) == 985);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::TitleController>() == 8);
  assert!(align_of::<crate::native::client::game::TitleController>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::TitleList>() == 128);
  assert!(align_of::<crate::native::client::game::TitleList>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::game::TitleList, _unlocked_titles) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::TitleList, data_pending) == 124);
  assert!(core::mem::offset_of!(crate::native::client::game::TitleList, data_received) == 125);
  assert!(core::mem::offset_of!(crate::native::client::game::TitleList, data_requested) == 126);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::WeatherManager>() == 112);
  assert!(align_of::<crate::native::client::game::WeatherManager>() == 1);
  assert!(crate::native::client::game::WeatherManager::_WEATHER_PTRS_OFFSET == 0);
  assert!(crate::native::client::game::WeatherManager::_WEATHERS_OFFSET == 24);
  assert!(crate::native::client::game::WeatherManager::WEATHER_INDEX_OFFSET == 96);
  assert!(crate::native::client::game::WeatherManager::WEATHER_ID_OFFSET == 100);
  assert!(crate::native::client::game::WeatherManager::WEATHER_OVERRIDE_OFFSET == 101);
  assert!(crate::native::client::game::WeatherManager::CURRENT_DAYTIME_OFFSET_OFFSET == 102);
  assert!(crate::native::client::game::WeatherManager::INDIVIDUAL_WEATHER_ID_OFFSET == 103);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::WorkshopTerritory>() == 47312);
  assert!(align_of::<crate::native::client::game::WorkshopTerritory>() == 8);
  assert!(crate::native::client::game::WorkshopTerritory::HOUSING_TERRITORY_OFFSET == 0);
  assert!(crate::native::client::game::WorkshopTerritory::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::WorkshopTerritory::AIRSHIP_OFFSET == 104);
  assert!(crate::native::client::game::WorkshopTerritory::SUBMERSIBLE_OFFSET == 10592);
  assert!(crate::native::client::game::WorkshopTerritory::HOUSE_ID_OFFSET == 47280);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::XBMManager>() == 32);
  assert!(align_of::<crate::native::client::game::XBMManager>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::XBMManager, _unlocked_pets) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::XBMManager, num_unlocked_pets) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::XBMManager, state) == 20);
  assert!(core::mem::offset_of!(crate::native::client::game::XBMManager, has_new_unlocked_pets) == 24);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ZoneSharedGroupManager>() == 1848);
  assert!(align_of::<crate::native::client::game::ZoneSharedGroupManager>() == 8);
  assert!(crate::native::client::game::ZoneSharedGroupManager::EXCEL_SHEET_WAITER_OFFSET == 0);
  assert!(crate::native::client::game::ZoneSharedGroupManager::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::aiming_camera_members::AimingCameraVirtualTable>() == 80);
  assert!(align_of::<crate::native::client::game::aiming_camera_members::AimingCameraVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::aiming_camera_members::AimingCameraVirtualTable,
      update_state
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::aiming_camera_members::AimingCameraVirtualTable,
      update
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::aiming_camera_members::AimingCameraVirtualTable,
      reset_angles
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::aiming_camera_members::AimingCameraVirtualTable,
      calculate_scene_camera_pitch
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::aiming_camera_members::AimingCameraVirtualTable,
      calculate_scene_camera_yaw
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::aiming_camera_members::AimingCameraVirtualTable,
      reset_angles2
    ) == 72
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::bgm_system_members::Scene>() == 96);
  assert!(align_of::<crate::native::client::game::bgm_system_members::Scene>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::bgm_system_members::Scene, scene_id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::bgm_system_members::Scene, situation_kind) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::bgm_system_members::Scene, bgm_id) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::bgm_system_members::Scene, playing_bgm_id) == 14);
  assert!(core::mem::offset_of!(crate::native::client::game::bgm_system_members::Scene, previous_bgm_id) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::bgm_system_members::Scene, unk12) == 18);
  assert!(core::mem::offset_of!(crate::native::client::game::bgm_system_members::Scene, unk14) == 20);
  assert!(core::mem::offset_of!(crate::native::client::game::bgm_system_members::Scene, intermissions) == 24);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::bgm_system_members::Scene,
      enable_custom_fade
    ) == 48
  );
  assert!(core::mem::offset_of!(crate::native::client::game::bgm_system_members::Scene, fade_out_time) == 56);
  assert!(core::mem::offset_of!(crate::native::client::game::bgm_system_members::Scene, fade_in_time) == 60);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::bgm_system_members::Scene,
      fade_in_start_time
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::bgm_system_members::Scene,
      resume_fade_in_time
    ) == 68
  );
  assert!(core::mem::offset_of!(crate::native::client::game::bgm_system_members::Scene, play_state) == 80);
  assert!(core::mem::offset_of!(crate::native::client::game::bgm_system_members::Scene, unk55) == 85);
  assert!(core::mem::offset_of!(crate::native::client::game::bgm_system_members::Scene, initial_volume) == 88);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::bgm_system_members::SceneIntermission>() == 16);
  assert!(align_of::<crate::native::client::game::bgm_system_members::SceneIntermission>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::bgm_system_members::SceneIntermission,
      bgm_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::bgm_system_members::SceneIntermission,
      is_timed_out
    ) == 2
  );
  assert!(core::mem::offset_of!(crate::native::client::game::bgm_system_members::SceneIntermission, unk3) == 3);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::bgm_system_members::SceneIntermission,
      reset_wait_time
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::bgm_system_members::SceneIntermission,
      elapsed_time
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::bgm_system_members::SceneIntermission,
      is_enabled
    ) == 12
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::camera_base_members::CameraBaseVirtualTable>() == 80);
  assert!(align_of::<crate::native::client::game::camera_base_members::CameraBaseVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_base_members::CameraBaseVirtualTable,
      update_state
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_base_members::CameraBaseVirtualTable,
      update
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_base_members::CameraBaseVirtualTable,
      reset_angles
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_base_members::CameraBaseVirtualTable,
      calculate_scene_camera_pitch
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_base_members::CameraBaseVirtualTable,
      calculate_scene_camera_yaw
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_base_members::CameraBaseVirtualTable,
      reset_angles2
    ) == 72
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::camera_members::CameraVirtualTable>() == 256);
  assert!(align_of::<crate::native::client::game::camera_members::CameraVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      update_state
    ) == 16
  );
  assert!(core::mem::offset_of!(crate::native::client::game::camera_members::CameraVirtualTable, update) == 24);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      reset_angles
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      calculate_scene_camera_pitch
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      calculate_scene_camera_yaw
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      reset_angles2
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      update_tilt_offset
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      determine_control_mode
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      get_camera_target_object
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      get_tilt_offset
    ) == 152
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      get_target_object
    ) == 168
  );
  assert!(core::mem::offset_of!(crate::native::client::game::camera_members::CameraVirtualTable, load) == 176);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      save_config_options
    ) == 192
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      load_config_options
    ) == 200
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      reset_config_options
    ) == 208
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      set_tilt_offset
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      get_zoom_speed
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      get_zoom_mode_toggle_speed_multiplier
    ) == 232
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      get_input_delta_h_multiplier
    ) == 240
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::camera_members::CameraVirtualTable,
      get_input_delta_v_multiplier
    ) == 248
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::ActionEffectHandler>() == 3840);
  assert!(align_of::<crate::native::client::game::character::ActionEffectHandler>() == 1);
  assert!(crate::native::client::game::character::ActionEffectHandler::_INCOMING_EFFECTS_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::BattleChara>() == 14352);
  assert!(align_of::<crate::native::client::game::character::BattleChara>() == 8);
  assert!(crate::native::client::game::character::BattleChara::CHARACTER_OFFSET == 0);
  assert!(crate::native::client::game::character::BattleChara::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::character::BattleChara::SCREEN_LOG_MANAGER_OFFSET == 9072);
  assert!(crate::native::client::game::character::BattleChara::STATUS_MANAGER_OFFSET == 9136);
  assert!(crate::native::client::game::character::BattleChara::CAST_INFO_OFFSET == 10128);
  assert!(crate::native::client::game::character::BattleChara::ACTION_EFFECT_HANDLER_OFFSET == 10496);
  assert!(crate::native::client::game::character::BattleChara::FORAY_INFO_OFFSET == 14336);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::CastInfo>() == 368);
  assert!(align_of::<crate::native::client::game::character::CastInfo>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CastInfo, flags) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CastInfo, action_type) == 1);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CastInfo, action_id) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CastInfo, source_sequence) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CastInfo, target_id) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CastInfo, target_location) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CastInfo, rotation) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CastInfo, current_cast_time) == 52);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CastInfo, base_cast_time) == 56);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CastInfo, total_cast_time) == 60);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CastInfo, response_spell_id) == 64);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CastInfo, response_action_type) == 68);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CastInfo, response_action_id) == 72);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::CastInfo,
      response_global_sequence
    ) == 76
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::CastInfo,
      response_source_sequence
    ) == 80
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::CastInfo, _response_target_ids) == 88);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CastInfo, response_target_count) == 344);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CastInfo, response_flags) == 345);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::Character>() == 9072);
  assert!(align_of::<crate::native::client::game::character::Character>() == 8);
  assert!(crate::native::client::game::character::Character::GAME_OBJECT_OFFSET == 0);
  assert!(crate::native::client::game::character::Character::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::character::Character::CHARACTER_DATA_OFFSET == 416);
  assert!(crate::native::client::game::character::Character::MOVE_CONTROLLER_OFFSET == 496);
  assert!(crate::native::client::game::character::Character::MOVEMENT_STATE_OFFSET == 1536);
  assert!(crate::native::client::game::character::Character::FLAGS628_OFFSET == 1576);
  assert!(crate::native::client::game::character::Character::EMOTE_CONTROLLER_OFFSET == 1584);
  assert!(crate::native::client::game::character::Character::MOUNT_OFFSET == 1648);
  assert!(crate::native::client::game::character::Character::COMPANION_DATA_OFFSET == 1752);
  assert!(crate::native::client::game::character::Character::DRAW_DATA_OFFSET == 1784);
  assert!(crate::native::client::game::character::Character::ORNAMENT_DATA_OFFSET == 2400);
  assert!(crate::native::client::game::character::Character::REAPER_SHROUD_OFFSET == 2520);
  assert!(crate::native::client::game::character::Character::TRANSFORMATION_OFFSET == 2520);
  assert!(crate::native::client::game::character::Character::TIMELINE_OFFSET == 2608);
  assert!(crate::native::client::game::character::Character::LOOK_AT_OFFSET == 3456);
  assert!(crate::native::client::game::character::Character::LIFE_SKILL_CONTAINER_OFFSET == 6496);
  assert!(crate::native::client::game::character::Character::WEAPON_FLAGS_OFFSET == 6528);
  assert!(crate::native::client::game::character::Character::VFX_OFFSET == 6536);
  assert!(crate::native::client::game::character::Character::TARGET_STATUS_CONTAINER_OFFSET == 6776);
  assert!(crate::native::client::game::character::Character::EFFECTS_OFFSET == 6800);
  assert!(crate::native::client::game::character::Character::CHARACTER_SETUP_OFFSET == 6928);
  assert!(crate::native::client::game::character::Character::MODEL_CONTAINER_OFFSET == 6952);
  assert!(crate::native::client::game::character::Character::REPRESENTATION_CONTAINER_OFFSET == 7040);
  assert!(crate::native::client::game::character::Character::EVENT_NPC_INSTANCE_ID_OFFSET == 7104);
  assert!(crate::native::client::game::character::Character::RELATION_FLAGS_OFFSET == 7394);
  assert!(crate::native::client::game::character::Character::ACTOR_CONTROL_FLAGS_OFFSET == 7400);
  assert!(crate::native::client::game::character::Character::BALLOON_OFFSET == 8672);
  assert!(crate::native::client::game::character::Character::YELL_BALLOON_OFFSET == 8800);
  assert!(crate::native::client::game::character::Character::ALPHA_OFFSET == 8936);
  assert!(crate::native::client::game::character::Character::CHILD_OBJECT_OFFSET == 8952);
  assert!(crate::native::client::game::character::Character::COMPANION_OBJECT_OFFSET == 8952);
  assert!(crate::native::client::game::character::Character::_FREE_COMPANY_TAG_OFFSET == 8960);
  assert!(crate::native::client::game::character::Character::TARGET_ID_OFFSET == 8968);
  assert!(crate::native::client::game::character::Character::SOFT_TARGET_ID_OFFSET == 8976);
  assert!(crate::native::client::game::character::Character::CAST_ROTATION_OFFSET == 8988);
  assert!(crate::native::client::game::character::Character::NAME_ID_OFFSET == 9016);
  assert!(crate::native::client::game::character::Character::EVENT_HANDLER_NAME_ID_OFFSET == 9020);
  assert!(crate::native::client::game::character::Character::TRANSFORMATION_NAME_ID_OFFSET == 9024);
  assert!(crate::native::client::game::character::Character::COMPANION_OWNER_ID_OFFSET == 9028);
  assert!(crate::native::client::game::character::Character::OBJECT_TYPE_OFFSET == 9032);
  assert!(crate::native::client::game::character::Character::ACCOUNT_ID_OFFSET == 9040);
  assert!(crate::native::client::game::character::Character::CONTENT_ID_OFFSET == 9048);
  assert!(crate::native::client::game::character::Character::CURRENT_WORLD_OFFSET == 9056);
  assert!(crate::native::client::game::character::Character::HOME_WORLD_OFFSET == 9058);
  assert!(crate::native::client::game::character::Character::MODE_OFFSET == 9060);
  assert!(crate::native::client::game::character::Character::MODE_PARAM_OFFSET == 9061);
  assert!(crate::native::client::game::character::Character::GM_RANK_OFFSET == 9062);
  assert!(crate::native::client::game::character::Character::SOUND_VOLUME_CATEGORY_OFFSET == 9065);
  assert!(crate::native::client::game::character::Character::SOUND_VOLUME_CATEGORY_OVERRIDE_OFFSET == 9066);
  assert!(crate::native::client::game::character::Character::SOUND_FLAGS_OFFSET == 9067);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::CharacterData>() == 80);
  assert!(align_of::<crate::native::client::game::character::CharacterData>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, model_scale) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, health) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, max_health) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, mana) == 20);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, max_mana) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, gathering_points) == 28);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::CharacterData,
      max_gathering_points
    ) == 30
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, crafting_points) == 32);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::CharacterData,
      max_crafting_points
    ) == 34
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, transformation_id) == 36);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, title_id) == 38);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::CharacterData,
      status_loop_vfx_id
    ) == 40
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, class_job) == 42);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, level) == 43);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, icon) == 44);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, se_pack) == 45);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, shield_value) == 46);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, map) == 47);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, online_status) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, battalion) == 49);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, unk32) == 50);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, unk33) == 51);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, flags) == 52);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, combat_tag_type) == 53);
  assert!(core::mem::offset_of!(crate::native::client::game::character::CharacterData, combat_tagger_id) == 56);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::CharacterManager>() == 936);
  assert!(align_of::<crate::native::client::game::character::CharacterManager>() == 8);
  assert!(crate::native::client::game::character::CharacterManager::CHARACTER_MANAGER_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::character::CharacterManager::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::character::CharacterManager::_BATTLE_CHARAS_OFFSET == 80);
  assert!(crate::native::client::game::character::CharacterManager::BATTLE_CHARA_MEMORY_OFFSET == 880);
  assert!(crate::native::client::game::character::CharacterManager::COMPANION_MEMORY_OFFSET == 888);
  assert!(crate::native::client::game::character::CharacterManager::COMPANION_CLASS_SIZE_OFFSET == 896);
  assert!(crate::native::client::game::character::CharacterManager::UPDATE_INDEX_OFFSET == 900);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::CharacterManagerInterface>() == 24);
  assert!(align_of::<crate::native::client::game::character::CharacterManagerInterface>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::CharacterManagerInterface,
      virtual_table
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::CharacterSetupContainer>() == 24);
  assert!(align_of::<crate::native::client::game::character::CharacterSetupContainer>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::CharacterSetupContainer,
      container_interface
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::Companion>() == 9328);
  assert!(align_of::<crate::native::client::game::character::Companion>() == 8);
  assert!(crate::native::client::game::character::Companion::CHARACTER_OFFSET == 0);
  assert!(crate::native::client::game::character::Companion::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::character::Companion::COMPANION_TYPE_OFFSET == 9072);
  assert!(crate::native::client::game::character::Companion::COMPANION_MODEL_OFFSET == 9076);
  assert!(crate::native::client::game::character::Companion::FOLLOW_MOUNT_ID_OFFSET == 9078);
  assert!(crate::native::client::game::character::Companion::COMPANION_SCALE_OFFSET == 9080);
  assert!(crate::native::client::game::character::Companion::_INACTIVE_IDLE_OFFSET == 9081);
  assert!(crate::native::client::game::character::Companion::FOLLOW_MOUNT_UNKNOWN12_OFFSET == 9083);
  assert!(crate::native::client::game::character::Companion::FOLLOW_MOUNT_UNKNOWN13_OFFSET == 9084);
  assert!(crate::native::client::game::character::Companion::FOLLOW_MOUNT_UNKNOWN14_OFFSET == 9085);
  assert!(crate::native::client::game::character::Companion::INACTIVE_BATTLE_OFFSET == 9086);
  assert!(crate::native::client::game::character::Companion::INACTIVE_WANDERING_OFFSET == 9087);
  assert!(crate::native::client::game::character::Companion::FOLLOW_MOUNT_UNKNOWN0_OFFSET == 9088);
  assert!(crate::native::client::game::character::Companion::FOLLOW_MOUNT_UNKNOWN1_OFFSET == 9092);
  assert!(crate::native::client::game::character::Companion::FOLLOW_MOUNT_UNKNOWN2_OFFSET == 9096);
  assert!(crate::native::client::game::character::Companion::FOLLOW_MOUNT_UNKNOWN3_OFFSET == 9100);
  assert!(crate::native::client::game::character::Companion::FOLLOW_MOUNT_UNKNOWN4_OFFSET == 9104);
  assert!(crate::native::client::game::character::Companion::BEHAVIOR_OFFSET == 9108);
  assert!(crate::native::client::game::character::Companion::SPECIAL_OFFSET == 9109);
  assert!(crate::native::client::game::character::Companion::COMPANION_UNKNOWN10_OFFSET == 9110);
  assert!(crate::native::client::game::character::Companion::COMPANION_UNKNOWN11_OFFSET == 9111);
  assert!(crate::native::client::game::character::Companion::WANDERING_WAIT_OFFSET == 9112);
  assert!(crate::native::client::game::character::Companion::PRIORITY_OFFSET == 9114);
  assert!(crate::native::client::game::character::Companion::IS_COMPANION_UNKNOWN5_OFFSET == 9116);
  assert!(crate::native::client::game::character::Companion::IS_COMPANION_UNKNOWN6_OFFSET == 9117);
  assert!(crate::native::client::game::character::Companion::IS_COMPANION_UNKNOWN7_OFFSET == 9118);
  assert!(crate::native::client::game::character::Companion::IS_COMPANION_UNKNOWN8_OFFSET == 9119);
  assert!(crate::native::client::game::character::Companion::IS_COMPANION_UNKNOWN9_OFFSET == 9120);
  assert!(crate::native::client::game::character::Companion::ENEMY_OFFSET == 9122);
  assert!(crate::native::client::game::character::Companion::IS_BATTLE_OFFSET == 9124);
  assert!(crate::native::client::game::character::Companion::VFX_LIST_LISTENNER_OFFSET == 9128);
  assert!(crate::native::client::game::character::Companion::MOVE_DESTINATION_OFFSET == 9168);
  assert!(crate::native::client::game::character::Companion::UNK23E0_OFFSET == 9184);
  assert!(crate::native::client::game::character::Companion::PLACE_POSITION_OFFSET == 9200);
  assert!(crate::native::client::game::character::Companion::OWNER_OFFSET == 9216);
  assert!(crate::native::client::game::character::Companion::UNK2418_OFFSET == 9240);
  assert!(crate::native::client::game::character::Companion::UNK241C_OFFSET == 9244);
  assert!(crate::native::client::game::character::Companion::UNK2420_OFFSET == 9248);
  assert!(crate::native::client::game::character::Companion::UNK2424_OFFSET == 9252);
  assert!(crate::native::client::game::character::Companion::UNK2428_OFFSET == 9256);
  assert!(crate::native::client::game::character::Companion::UNK242C_OFFSET == 9260);
  assert!(crate::native::client::game::character::Companion::UNK2430_OFFSET == 9264);
  assert!(crate::native::client::game::character::Companion::UNK2434_OFFSET == 9268);
  assert!(crate::native::client::game::character::Companion::UNK2438_OFFSET == 9272);
  assert!(crate::native::client::game::character::Companion::UNK2440_OFFSET == 9280);
  assert!(crate::native::client::game::character::Companion::MOVE_COOLDOWN_OFFSET == 9284);
  assert!(crate::native::client::game::character::Companion::UNK2448_OFFSET == 9288);
  assert!(crate::native::client::game::character::Companion::UNK244C_OFFSET == 9292);
  assert!(crate::native::client::game::character::Companion::UNK2450_OFFSET == 9296);
  assert!(crate::native::client::game::character::Companion::UNK2452_OFFSET == 9298);
  assert!(crate::native::client::game::character::Companion::EMOTE_OWNER_OBJECT_INDEX_OFFSET == 9300);
  assert!(crate::native::client::game::character::Companion::UNK2456_OFFSET == 9302);
  assert!(crate::native::client::game::character::Companion::SPAWN_STATE_OFFSET == 9303);
  assert!(crate::native::client::game::character::Companion::BEHAVIOR_STATE_OFFSET == 9304);
  assert!(crate::native::client::game::character::Companion::UNK2459_OFFSET == 9305);
  assert!(crate::native::client::game::character::Companion::BEHAVIOR_SPECIAL_OFFSET == 9306);
  assert!(crate::native::client::game::character::Companion::UNK245B_OFFSET == 9307);
  assert!(crate::native::client::game::character::Companion::UNK245C_OFFSET == 9308);
  assert!(crate::native::client::game::character::Companion::UNK245D_OFFSET == 9309);
  assert!(crate::native::client::game::character::Companion::IS_EMOTE_FROM_OWNER_OFFSET == 9310);
  assert!(crate::native::client::game::character::Companion::UNK245F_OFFSET == 9311);
  assert!(crate::native::client::game::character::Companion::UNK2460_OFFSET == 9312);
  assert!(crate::native::client::game::character::Companion::UNK2461_OFFSET == 9313);
  assert!(crate::native::client::game::character::Companion::UNK2462_OFFSET == 9314);
  assert!(crate::native::client::game::character::Companion::UNK2463_OFFSET == 9315);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::CompanionContainer>() == 32);
  assert!(align_of::<crate::native::client::game::character::CompanionContainer>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::CompanionContainer,
      container_interface
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::CompanionContainer,
      companion_object
    ) == 16
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::CompanionContainer, companion_id) == 24);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::CompanionContainer,
      follow_mount_id
    ) == 26
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::CompanionContainer,
      unk_follow_mount_id2
    ) == 28
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::CompanionContainer, unk1e) == 30);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::ContainerInterface>() == 16);
  assert!(align_of::<crate::native::client::game::character::ContainerInterface>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::character::ContainerInterface, owner_object) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::CustomizeData>() == 26);
  assert!(align_of::<crate::native::client::game::character::CustomizeData>() == 1);
  assert!(crate::native::client::game::character::CustomizeData::RACE_OFFSET == 0);
  assert!(crate::native::client::game::character::CustomizeData::_DATA_OFFSET == 0);
  assert!(crate::native::client::game::character::CustomizeData::SEX_OFFSET == 1);
  assert!(crate::native::client::game::character::CustomizeData::BODY_TYPE_OFFSET == 2);
  assert!(crate::native::client::game::character::CustomizeData::HEIGHT_OFFSET == 3);
  assert!(crate::native::client::game::character::CustomizeData::TRIBE_OFFSET == 4);
  assert!(crate::native::client::game::character::CustomizeData::FACE_OFFSET == 5);
  assert!(crate::native::client::game::character::CustomizeData::HAIRSTYLE_OFFSET == 6);
  assert!(crate::native::client::game::character::CustomizeData::DATA7_OFFSET == 7);
  assert!(crate::native::client::game::character::CustomizeData::SKIN_COLOR_OFFSET == 8);
  assert!(crate::native::client::game::character::CustomizeData::EYE_COLOR_RIGHT_OFFSET == 9);
  assert!(crate::native::client::game::character::CustomizeData::HAIR_COLOR_OFFSET == 10);
  assert!(crate::native::client::game::character::CustomizeData::HIGHLIGHTS_COLOR_OFFSET == 11);
  assert!(crate::native::client::game::character::CustomizeData::DATA_C_OFFSET == 12);
  assert!(crate::native::client::game::character::CustomizeData::TATTOO_COLOR_OFFSET == 13);
  assert!(crate::native::client::game::character::CustomizeData::EYEBROWS_OFFSET == 14);
  assert!(crate::native::client::game::character::CustomizeData::EYE_COLOR_LEFT_OFFSET == 15);
  assert!(crate::native::client::game::character::CustomizeData::DATA10_OFFSET == 16);
  assert!(crate::native::client::game::character::CustomizeData::NOSE_OFFSET == 17);
  assert!(crate::native::client::game::character::CustomizeData::JAW_OFFSET == 18);
  assert!(crate::native::client::game::character::CustomizeData::DATA13_OFFSET == 19);
  assert!(crate::native::client::game::character::CustomizeData::LIP_COLOR_FUR_PATTERN_OFFSET == 20);
  assert!(crate::native::client::game::character::CustomizeData::MUSCLE_MASS_OFFSET == 21);
  assert!(crate::native::client::game::character::CustomizeData::TAIL_SHAPE_OFFSET == 22);
  assert!(crate::native::client::game::character::CustomizeData::BUST_SIZE_OFFSET == 23);
  assert!(crate::native::client::game::character::CustomizeData::DATA18_OFFSET == 24);
  assert!(crate::native::client::game::character::CustomizeData::FACE_PAINT_COLOR_OFFSET == 25);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::DrawData>() == 72);
  assert!(align_of::<crate::native::client::game::character::DrawData>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::character::DrawData, draw_object) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::character::DrawData, character_base) == 16);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::DrawData,
      attach_offset_resource_handle
    ) == 24
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::DrawData, slot) == 44);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::DrawDataContainer>() == 616);
  assert!(align_of::<crate::native::client::game::character::DrawDataContainer>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::DrawDataContainer,
      container_interface
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::DrawDataContainer, _weapon_data) == 16);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::DrawDataContainer,
      _unk_weapon_data
    ) == 352
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::DrawDataContainer,
      _equipment_model_ids
    ) == 464
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::DrawDataContainer,
      customize_data
    ) == 544
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::DrawDataContainer,
      arrow_attribute_id
    ) == 570
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::DrawDataContainer,
      attach_attribute_id
    ) == 572
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::DrawDataContainer, flags1) == 574);
  assert!(core::mem::offset_of!(crate::native::client::game::character::DrawDataContainer, flags2) == 575);
  assert!(core::mem::offset_of!(crate::native::client::game::character::DrawDataContainer, _glasses_ids) == 576);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::DrawDataContainer,
      free_company_crest_data
    ) == 600
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::DrawDataContainer,
      free_company_crest_bitfield
    ) == 608
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::DrawObjectData>() == 112);
  assert!(align_of::<crate::native::client::game::character::DrawObjectData>() == 8);
  assert!(crate::native::client::game::character::DrawObjectData::MODEL_ID_OFFSET == 0);
  assert!(crate::native::client::game::character::DrawObjectData::WEAPON_OFFSET == 8);
  assert!(crate::native::client::game::character::DrawObjectData::DRAW_DATA_OFFSET == 16);
  assert!(crate::native::client::game::character::DrawObjectData::DRAW_OBJECT_OFFSET == 24);
  assert!(crate::native::client::game::character::DrawObjectData::STATE_OFFSET == 96);
  assert!(crate::native::client::game::character::DrawObjectData::FLAGS1_OFFSET == 98);
  assert!(crate::native::client::game::character::DrawObjectData::FLAGS2_OFFSET == 100);
  assert!(crate::native::client::game::character::DrawObjectData::UNK_WEAPON_TIMELINE_ID_OFFSET == 102);
  assert!(crate::native::client::game::character::DrawObjectData::UNK_TIMELINE_ID_OFFSET == 104);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::EffectContainer>() == 128);
  assert!(align_of::<crate::native::client::game::character::EffectContainer>() == 8);
  assert!(crate::native::client::game::character::EffectContainer::CONTAINER_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::character::EffectContainer::CURRENT_FLOAT_HEIGHT_OFFSET == 16);
  assert!(crate::native::client::game::character::EffectContainer::TARGET_FLOAT_HEIGHT_OFFSET == 20);
  assert!(crate::native::client::game::character::EffectContainer::FLOAT_HEIGHT_CHANGE_SPEED_OFFSET == 24);
  assert!(crate::native::client::game::character::EffectContainer::STATUS_EFFECTS_OFFSET == 48);
  assert!(crate::native::client::game::character::EffectContainer::UNK_TILT1_OFFSET == 49);
  assert!(crate::native::client::game::character::EffectContainer::UNKTILT2_OFFSET == 50);
  assert!(crate::native::client::game::character::EffectContainer::UNKTILT3_OFFSET == 51);
  assert!(crate::native::client::game::character::EffectContainer::MOUNT_TILT_SETUP_STATE1_OFFSET == 52);
  assert!(crate::native::client::game::character::EffectContainer::MOUNT_TILT_SETUP_STATE2_OFFSET == 56);
  assert!(crate::native::client::game::character::EffectContainer::MOUNT_GROUND_TILT_ORIGIN_OFFSET == 60);
  assert!(crate::native::client::game::character::EffectContainer::MOUNT_GROUND_UNK1_OFFSET == 61);
  assert!(crate::native::client::game::character::EffectContainer::MOUNT_GROUND_UNK2_OFFSET == 62);
  assert!(crate::native::client::game::character::EffectContainer::GROUND_TILT_ANGLE_OFFSET == 64);
  assert!(crate::native::client::game::character::EffectContainer::MOUNT_GROUND_TILT_ANGLE_OFFSET == 64);
  assert!(crate::native::client::game::character::EffectContainer::TILT_PARAM1_TYPE_OFFSET == 64);
  assert!(crate::native::client::game::character::EffectContainer::GROUND_TILT_SPEED_OFFSET == 68);
  assert!(crate::native::client::game::character::EffectContainer::MOUNT_GROUND_TILT_SPEED_OFFSET == 68);
  assert!(crate::native::client::game::character::EffectContainer::TILT_PARAM1_VALUE_OFFSET == 68);
  assert!(crate::native::client::game::character::EffectContainer::MOUNT_GROUND_TILT_FLAGS_OFFSET == 72);
  assert!(crate::native::client::game::character::EffectContainer::TILT_PARAM2_TYPE_OFFSET == 72);
  assert!(crate::native::client::game::character::EffectContainer::MOUNT_FLIGHT_SWIM_TILT_ORIGIN_OFFSET == 76);
  assert!(crate::native::client::game::character::EffectContainer::TILT_PARAM2_VALUE_OFFSET == 76);
  assert!(crate::native::client::game::character::EffectContainer::MOUNT_FLIGHT_SWIM_UNK1_OFFSET == 77);
  assert!(crate::native::client::game::character::EffectContainer::MOUNT_FLIGHT_SWIM_UNK2_OFFSET == 78);
  assert!(crate::native::client::game::character::EffectContainer::FLIGHT_TILT_ANGLE_OFFSET == 80);
  assert!(crate::native::client::game::character::EffectContainer::MOUNT_FLIGHT_SWIM_TILT_ANGLE_OFFSET == 80);
  assert!(crate::native::client::game::character::EffectContainer::FLIGHT_TILT_SPEED_OFFSET == 84);
  assert!(crate::native::client::game::character::EffectContainer::MOUNT_FLIGHT_SWIM_TILT_SPEED_OFFSET == 84);
  assert!(crate::native::client::game::character::EffectContainer::MOUNT_FLIGHT_SWIM_TILT_FLAGS_OFFSET == 88);
  assert!(crate::native::client::game::character::EffectContainer::RIDER_GROUND_TILT_ORIGIN_OFFSET == 92);
  assert!(crate::native::client::game::character::EffectContainer::RIDER_GROUND_UNK1_OFFSET == 93);
  assert!(crate::native::client::game::character::EffectContainer::RIDER_GROUND_UNK2_OFFSET == 94);
  assert!(crate::native::client::game::character::EffectContainer::RIDER_GROUND_TILT_ANGLE_OFFSET == 96);
  assert!(crate::native::client::game::character::EffectContainer::RIDER_GROUND_TILT_SPEED_OFFSET == 100);
  assert!(crate::native::client::game::character::EffectContainer::RIDER_GROUND_TILT_FLAGS_OFFSET == 104);
  assert!(crate::native::client::game::character::EffectContainer::RIDER_FLIGHT_SWIM_TILT_ORIGIN_OFFSET == 108);
  assert!(crate::native::client::game::character::EffectContainer::RIDER_FLIGHT_SWIM_UNK1_OFFSET == 109);
  assert!(crate::native::client::game::character::EffectContainer::RIDER_FLIGHT_SWIM_UNK2_OFFSET == 110);
  assert!(crate::native::client::game::character::EffectContainer::RIDER_FLIGHT_SWIM_TILT_ANGLE_OFFSET == 112);
  assert!(crate::native::client::game::character::EffectContainer::RIDER_FLIGHT_SWIM_TILT_SPEED_OFFSET == 116);
  assert!(crate::native::client::game::character::EffectContainer::RIDER_FLIGHT_SWIM_REVERSE_TILT_OFFSET == 120);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::EquipmentModelId>() == 8);
  assert!(align_of::<crate::native::client::game::character::EquipmentModelId>() == 8);
  assert!(crate::native::client::game::character::EquipmentModelId::ID_OFFSET == 0);
  assert!(crate::native::client::game::character::EquipmentModelId::VALUE_OFFSET == 0);
  assert!(crate::native::client::game::character::EquipmentModelId::VARIANT_OFFSET == 2);
  assert!(crate::native::client::game::character::EquipmentModelId::STAIN0_OFFSET == 3);
  assert!(crate::native::client::game::character::EquipmentModelId::STAIN1_OFFSET == 4);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::ForayInfo>() == 2);
  assert!(align_of::<crate::native::client::game::character::ForayInfo>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::game::character::ForayInfo, level) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::character::ForayInfo, element) == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::LegacyEquipmentModelId>() == 4);
  assert!(align_of::<crate::native::client::game::character::LegacyEquipmentModelId>() == 2);
  assert!(core::mem::offset_of!(crate::native::client::game::character::LegacyEquipmentModelId, id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::character::LegacyEquipmentModelId, variant) == 2);
  assert!(core::mem::offset_of!(crate::native::client::game::character::LegacyEquipmentModelId, stain) == 3);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::LifeSkillContainer>() == 40);
  assert!(align_of::<crate::native::client::game::character::LifeSkillContainer>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::LifeSkillContainer,
      container_interface
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::LifeSkillContainer,
      unk_action_timeline_id1
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::LifeSkillContainer,
      unk_action_timeline_id2
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::LifeSkillContainer,
      unk_action_timeline_id3
    ) == 24
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::LifeSkillContainer, vfx_type1) == 28);
  assert!(core::mem::offset_of!(crate::native::client::game::character::LifeSkillContainer, vfx_type2) == 29);
  assert!(core::mem::offset_of!(crate::native::client::game::character::LifeSkillContainer, vfx_type3) == 30);
  assert!(core::mem::offset_of!(crate::native::client::game::character::LifeSkillContainer, unk1f) == 31);
  assert!(core::mem::offset_of!(crate::native::client::game::character::LifeSkillContainer, weapon_flags) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::LookAtContainer>() == 3040);
  assert!(align_of::<crate::native::client::game::character::LookAtContainer>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::LookAtContainer,
      container_interface
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::LookAtContainer, controller) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::character::LookAtContainer, camera_vector) == 2976);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::LookAtContainer,
      face_camera_flag
    ) == 2992
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::LookAtContainer,
      banner_head_direction
    ) == 2996
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::LookAtContainer,
      banner_eye_direction
    ) == 3004
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::LookAtContainer,
      banner_camera_follow_flag
    ) == 3012
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::MJILivelyActor>() == 9072);
  assert!(align_of::<crate::native::client::game::character::MJILivelyActor>() == 8);
  assert!(crate::native::client::game::character::MJILivelyActor::CHARACTER_OFFSET == 0);
  assert!(crate::native::client::game::character::MJILivelyActor::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::ModelContainer>() == 88);
  assert!(align_of::<crate::native::client::game::character::ModelContainer>() == 8);
  assert!(crate::native::client::game::character::ModelContainer::CONTAINER_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::character::ModelContainer::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::character::ModelContainer::MODEL_CHARA_ID_OFFSET == 16);
  assert!(crate::native::client::game::character::ModelContainer::MODEL_SKELETON_ID_OFFSET == 20);
  assert!(crate::native::client::game::character::ModelContainer::MODEL_CHARA_ID_2_OFFSET == 24);
  assert!(crate::native::client::game::character::ModelContainer::MODEL_SKELETON_ID_2_OFFSET == 28);
  assert!(crate::native::client::game::character::ModelContainer::MODEL_SCALE_ID_OFFSET == 33);
  assert!(crate::native::client::game::character::ModelContainer::MODE_ATTRIBUTE_FLAGS_OFFSET == 34);
  assert!(crate::native::client::game::character::ModelContainer::UNSCALED_RADIUS_OFFSET == 36);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::MountContainer>() == 104);
  assert!(align_of::<crate::native::client::game::character::MountContainer>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::MountContainer,
      container_interface
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::MountContainer, mount_object) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::character::MountContainer, mount_id) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::character::MountContainer, dismount_timer) == 28);
  assert!(core::mem::offset_of!(crate::native::client::game::character::MountContainer, flags) == 32);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::MountContainer,
      _mounted_entity_ids
    ) == 36
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::Ornament>() == 9104);
  assert!(align_of::<crate::native::client::game::character::Ornament>() == 8);
  assert!(crate::native::client::game::character::Ornament::CHARACTER_OFFSET == 0);
  assert!(crate::native::client::game::character::Ornament::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::character::Ornament::ORNAMENT_ID_OFFSET == 9072);
  assert!(crate::native::client::game::character::Ornament::ATTACHMENT_POINT_OFFSET == 9076);
  assert!(crate::native::client::game::character::Ornament::CUSTOMIZE_GROUP_ID_OFFSET == 9076);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::OrnamentContainer>() == 120);
  assert!(align_of::<crate::native::client::game::character::OrnamentContainer>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::OrnamentContainer,
      container_interface
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::OrnamentContainer,
      ornament_object
    ) == 16
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::OrnamentContainer, ornament_id) == 24);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::OrnamentContainer,
      auto_umbrella_ornament_id
    ) == 52
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::OrnamentContainer,
      auto_umbrella_cooldown
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::OrnamentContainer,
      unk_weather_check_result
    ) == 60
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::OrnamentContainer,
      unk_auto_umbrella_speed
    ) == 64
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::OrnamentContainer, unk44) == 68);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::OrnamentContainer,
      current_weather_check_index
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::OrnamentContainer,
      _unk_weather_check_classes
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::OrnamentContainer,
      weather_cover_flags
    ) == 96
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::OrnamentContainer,
      raycast_cover_flags
    ) == 97
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::OrnamentContainer, _unk64) == 100);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::ReaperShroudContainer>() == 88);
  assert!(align_of::<crate::native::client::game::character::ReaperShroudContainer>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::ReaperShroudContainer,
      container_interface
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::ReaperShroudContainer,
      stance_change_id
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::ReaperShroudContainer,
      stance_change_state
    ) == 28
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::ReaperShroudContainer, timer) == 32);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::ReaperShroudContainer,
      copy_object
    ) == 40
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::ReaperShroudContainer, flags) == 48);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::ReaperShroudContainer,
      npc_equip_id
    ) == 60
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::ReaperShroudContainer, vfx) == 64);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::RepresentationContainer>() == 48);
  assert!(align_of::<crate::native::client::game::character::RepresentationContainer>() == 8);
  assert!(crate::native::client::game::character::RepresentationContainer::CONTAINER_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::character::RepresentationContainer::NAME_TYPE_OFFSET == 16);
  assert!(crate::native::client::game::character::RepresentationContainer::NAME_OVERRIDE_OFFSET == 24);
  assert!(crate::native::client::game::character::RepresentationContainer::UPDATE_TIMER_OFFSET == 32);
  assert!(crate::native::client::game::character::RepresentationContainer::UNK24_OFFSET == 36);
  assert!(crate::native::client::game::character::RepresentationContainer::UNK25_OFFSET == 37);
  assert!(crate::native::client::game::character::RepresentationContainer::UNK28_OFFSET == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::TargetStatusContainer>() == 24);
  assert!(align_of::<crate::native::client::game::character::TargetStatusContainer>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TargetStatusContainer,
      container_interface
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TargetStatusContainer,
      unk10_flags
    ) == 16
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::TargetStatusContainer, unk11) == 17);
  assert!(core::mem::offset_of!(crate::native::client::game::character::TargetStatusContainer, unk12) == 18);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::TimelineContainer>() == 848);
  assert!(align_of::<crate::native::client::game::character::TimelineContainer>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      container_interface
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      timeline_sequencer
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      timeline_transit
    ) == 512
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::TimelineContainer, model_state) == 704);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      _animation_state
    ) == 705
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::TimelineContainer, overall_speed) == 712);
  assert!(core::mem::offset_of!(crate::native::client::game::character::TimelineContainer, base_override) == 742);
  assert!(core::mem::offset_of!(crate::native::client::game::character::TimelineContainer, lips_override) == 744);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      banner_timeline_sheet
    ) == 776
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      banner_timeline_row_descriptor
    ) == 784
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      banner_timeline_row_id
    ) == 792
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      banner_facial_row_id
    ) == 794
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      banner_request_start_timestamp
    ) == 800
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      banner_timeline_name_offset
    ) == 816
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      banner_timeline_additional_data
    ) == 820
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      banner_timeline_icon
    ) == 824
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      banner_timeline_unlock_condition
    ) == 828
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      banner_timeline_unknown_70_1
    ) == 830
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      banner_timeline_unknown_70_2
    ) == 832
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      banner_timeline_unknown0
    ) == 834
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      banner_timeline_sort_key
    ) == 836
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      banner_timeline_type
    ) == 838
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      banner_timeline_accept_class_job_category
    ) == 839
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TimelineContainer,
      banner_timeline_category
    ) == 840
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::TimelineContainer, flags3) == 846);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::TransformationContainer>() == 88);
  assert!(align_of::<crate::native::client::game::character::TransformationContainer>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TransformationContainer,
      container_interface
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TransformationContainer,
      vfx_data_listenner
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TransformationContainer,
      stance_change_id
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TransformationContainer,
      stance_change_state
    ) == 28
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::TransformationContainer, timer) == 32);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TransformationContainer,
      copy_object
    ) == 40
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::TransformationContainer, flags) == 48);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TransformationContainer,
      effect_index
    ) == 52
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::TransformationContainer, flags2) == 56);
  assert!(core::mem::offset_of!(crate::native::client::game::character::TransformationContainer, vfx) == 64);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TransformationContainer,
      is_effect_pending
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TransformationContainer,
      is_character_not_ready
    ) == 73
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TransformationContainer,
      npc_equip_id
    ) == 76
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TransformationContainer,
      are_weapon_loaded
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::TransformationContainer,
      unk_action_timeline_id
    ) == 82
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::VfxContainer>() == 240);
  assert!(align_of::<crate::native::client::game::character::VfxContainer>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::VfxContainer,
      container_interface
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::client::game::character::VfxContainer, _vfx_data) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::character::VfxContainer, _tethers) == 160);
  assert!(core::mem::offset_of!(crate::native::client::game::character::VfxContainer, voice_id) == 208);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::WeaponModelId>() == 8);
  assert!(align_of::<crate::native::client::game::character::WeaponModelId>() == 8);
  assert!(crate::native::client::game::character::WeaponModelId::ID_OFFSET == 0);
  assert!(crate::native::client::game::character::WeaponModelId::VALUE_OFFSET == 0);
  assert!(crate::native::client::game::character::WeaponModelId::TYPE__OFFSET == 2);
  assert!(crate::native::client::game::character::WeaponModelId::VARIANT_OFFSET == 4);
  assert!(crate::native::client::game::character::WeaponModelId::STAIN0_OFFSET == 6);
  assert!(crate::native::client::game::character::WeaponModelId::STAIN1_OFFSET == 7);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::action_effect_handler_members::Effect>() == 8);
  assert!(align_of::<crate::native::client::game::character::action_effect_handler_members::Effect>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Effect,
      type_
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Effect,
      param0
    ) == 1
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Effect,
      param1
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Effect,
      param2
    ) == 3
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Effect,
      param3
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Effect,
      param4
    ) == 5
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Effect,
      value
    ) == 6
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::action_effect_handler_members::EffectEntry>() == 120);
  assert!(align_of::<crate::native::client::game::character::action_effect_handler_members::EffectEntry>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::EffectEntry,
      global_sequence
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::EffectEntry,
      target_index
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::EffectEntry,
      action_type
    ) == 9
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::EffectEntry,
      action_id
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::EffectEntry,
      spell_id
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::EffectEntry,
      source
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::EffectEntry,
      source_confirmed
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::EffectEntry,
      target
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::EffectEntry,
      target_confirmed
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::EffectEntry,
      effects
    ) == 56
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::action_effect_handler_members::Header>() == 40);
  assert!(align_of::<crate::native::client::game::character::action_effect_handler_members::Header>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Header,
      animation_target_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Header,
      action_id
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Header,
      global_sequence
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Header,
      animation_lock
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Header,
      ballista_entity_id
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Header,
      source_sequence
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Header,
      rotation_int
    ) == 26
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Header,
      spell_id
    ) == 28
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Header,
      animation_variation
    ) == 30
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Header,
      action_type
    ) == 31
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Header,
      flags
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::character::action_effect_handler_members::Header,
      num_targets
    ) == 33
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::character::action_effect_handler_members::TargetEffects>() == 64);
  assert!(align_of::<crate::native::client::game::character::action_effect_handler_members::TargetEffects>() == 1);
  assert!(crate::native::client::game::character::action_effect_handler_members::TargetEffects::_EFFECTS_OFFSET == 0);
};
