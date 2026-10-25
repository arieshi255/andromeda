use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::satisfaction_supply_manager_members::NpcInfo>() == 28);
  assert!(align_of::<crate::native::client::game::satisfaction_supply_manager_members::NpcInfo>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::satisfaction_supply_manager_members::NpcInfo,
      npc_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::satisfaction_supply_manager_members::NpcInfo,
      image_id
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::satisfaction_supply_manager_members::NpcInfo,
      satisfaction_cur
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::satisfaction_supply_manager_members::NpcInfo,
      satisfaction_max
    ) == 14
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::satisfaction_supply_manager_members::NpcInfo,
      rank_cur
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::satisfaction_supply_manager_members::NpcInfo,
      rank_max
    ) == 17
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::satisfaction_supply_manager_members::NpcInfo,
      used_allowances
    ) == 18
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::satisfaction_supply_manager_members::NpcInfo,
      max_allowances
    ) == 19
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::satisfaction_supply_manager_members::NpcInfo,
      remaining_allowances
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::satisfaction_supply_manager_members::NpcInfo,
      level_unlocked
    ) == 22
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::satisfaction_supply_manager_members::NpcInfo,
      can_glamour
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::satisfaction_supply_manager_members::NpcInfo,
      rank_quest_complete
    ) == 25
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::game::saved_appearance_manager_members::SavedAppearanceManagerVirtualTable>() ==
      56
  );
  assert!(
    align_of::<crate::native::client::game::saved_appearance_manager_members::SavedAppearanceManagerVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::saved_appearance_manager_members::SavedAppearanceManagerVirtualTable,
      is_slot_created
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::saved_appearance_manager_members::SavedAppearanceManagerVirtualTable,
      get_slot
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::saved_appearance_manager_members::SavedAppearanceManagerVirtualTable,
      get_slot_count
    ) == 48
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::server_request_callback_interface_members::ServerRequestCallbackInterfaceVirtualTable>() == 16);
  assert!(align_of::<crate::native::client::game::server_request_callback_interface_members::ServerRequestCallbackInterfaceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::server_request_callback_interface_members::ServerRequestCallbackInterfaceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::server_request_callback_interface_members::ServerRequestCallbackInterfaceVirtualTable, on_receive_packet) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable>() == 256);
  assert!(align_of::<crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      update_state
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      update
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      reset_angles
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      calculate_scene_camera_pitch
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      calculate_scene_camera_yaw
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      reset_angles2
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      update_tilt_offset
    ) == 112
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      determine_control_mode
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      get_camera_target_object
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      get_tilt_offset
    ) == 152
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      get_target_object
    ) == 168
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      load
    ) == 176
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      save_config_options
    ) == 192
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      load_config_options
    ) == 200
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      reset_config_options
    ) == 208
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      set_tilt_offset
    ) == 216
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      get_zoom_speed
    ) == 224
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      get_zoom_mode_toggle_speed_multiplier
    ) == 232
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      get_input_delta_h_multiplier
    ) == 240
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::spectator_camera_members::SpectatorCameraVirtualTable,
      get_input_delta_v_multiplier
    ) == 248
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::spectator_manager_members::SpectatorManagerWaiter>() == 80);
  assert!(align_of::<crate::native::client::game::spectator_manager_members::SpectatorManagerWaiter>() == 8);
  assert!(
    crate::native::client::game::spectator_manager_members::SpectatorManagerWaiter::EXCEL_SHEET_WAITER_OFFSET == 0
  );
  assert!(crate::native::client::game::spectator_manager_members::SpectatorManagerWaiter::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::spectator_manager_members::SpectatorManagerWaiter::UNK30_OFFSET == 48);
  assert!(crate::native::client::game::spectator_manager_members::SpectatorManagerWaiter::ARG_OFFSET == 56);
  assert!(crate::native::client::game::spectator_manager_members::SpectatorManagerWaiter::CALLBACK_OFFSET == 64);
  assert!(crate::native::client::game::spectator_manager_members::SpectatorManagerWaiter::UNK48_OFFSET == 72);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::spectator_manager_members::spectator_manager_waiter_members::SpectatorManagerWaiterVirtualTable>() == 8);
  assert!(align_of::<crate::native::client::game::spectator_manager_members::spectator_manager_waiter_members::SpectatorManagerWaiterVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::spectator_manager_members::spectator_manager_waiter_members::SpectatorManagerWaiterVirtualTable, dtor) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::Achievement>() == 2120);
  assert!(align_of::<crate::native::client::game::ui::Achievement>() == 8);
  assert!(crate::native::client::game::ui::Achievement::SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::ui::Achievement::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::ui::Achievement::STATE_OFFSET == 8);
  assert!(crate::native::client::game::ui::Achievement::_COMPLETED_ACHIEVEMENTS_OFFSET == 12);
  assert!(crate::native::client::game::ui::Achievement::_HISTORY_OFFSET == 522);
  assert!(crate::native::client::game::ui::Achievement::PROGRESS_REQUEST_STATE_OFFSET == 560);
  assert!(crate::native::client::game::ui::Achievement::PROGRESS_ACHIEVEMENT_ID_OFFSET == 564);
  assert!(crate::native::client::game::ui::Achievement::PROGRESS_CURRENT_OFFSET == 568);
  assert!(crate::native::client::game::ui::Achievement::PROGRESS_MAX_OFFSET == 572);
  assert!(crate::native::client::game::ui::Achievement::_NEAR_COMPLETION_ACHIEVEMENT_REQUESTS_OFFSET == 576);
  assert!(crate::native::client::game::ui::Achievement::_NEAR_COMPLETION_ACHIEVEMENT_RECEIVED_OFFSET == 578);
  assert!(crate::native::client::game::ui::Achievement::_NEAR_COMPLETION_ACHIEVEMENT_STATES_OFFSET == 580);
  assert!(crate::native::client::game::ui::Achievement::_NEAR_COMPLETION_ACHIEVEMENTS_OFFSET == 588);
  assert!(crate::native::client::game::ui::Achievement::_ITEM_BARTER_WARNING_COMPLETED_ACHIEVEMENTS_OFFSET == 1608);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::AutoAttackState>() == 1);
  assert!(align_of::<crate::native::client::game::ui::AutoAttackState>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::AutoAttackState, is_auto_attacking) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::BannerData>() == 52);
  assert!(align_of::<crate::native::client::game::ui::BannerData>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, has_data) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, expression) == 1);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, camera_zoom) == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::BannerData,
      directional_lighting_color_red
    ) == 3
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::BannerData,
      directional_lighting_color_green
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::BannerData,
      directional_lighting_color_blue
    ) == 5
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::BannerData,
      directional_lighting_brightness
    ) == 6
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, ambient_lighting_color_red) == 7);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::BannerData,
      ambient_lighting_color_green
    ) == 8
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, ambient_lighting_color_blue) == 9);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, ambient_lighting_brightness) == 10);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, flags) == 11);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, banner_timeline) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, animation_progress) == 14);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, head_direction_y) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, head_direction_x) == 18);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, eye_direction_y) == 20);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, eye_direction_x) == 22);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, camera_position_x) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, camera_position_y) == 26);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, camera_position_z) == 28);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, camera_target_x) == 30);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, camera_target_y) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, camera_target_z) == 34);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, image_rotation) == 36);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::BannerData,
      directional_lighting_vertical_angle
    ) == 38
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::BannerData,
      directional_lighting_horizontal_angle
    ) == 40
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, banner_decoration) == 42);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, banner_bg) == 44);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, banner_frame) == 46);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::BannerData, checksum) == 48);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::BuddyBytes>() == 9212);
  assert!(align_of::<crate::native::client::game::ui::BuddyBytes>() == 1);
  assert!(crate::native::client::game::ui::BuddyBytes::_BATTLE_BUDDIES_OFFSET == 0);
  assert!(crate::native::client::game::ui::BuddyBytes::COMPANION_INFO_OFFSET == 9072);
  assert!(crate::native::client::game::ui::BuddyBytes::PET_INFO_OFFSET == 9152);
  assert!(crate::native::client::game::ui::BuddyBytes::DUTY_HELPER_INFO_OFFSET == 9168);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::Cabinet>() == 32);
  assert!(align_of::<crate::native::client::game::ui::Cabinet>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Cabinet, state) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Cabinet, unlocked_items) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::Chain>() == 8);
  assert!(align_of::<crate::native::client::game::ui::Chain>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Chain, remaining_time) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Chain, max_time) == 4);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::CharaCard>() == 496);
  assert!(align_of::<crate::native::client::game::ui::CharaCard>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CharaCard, temp_banner_data) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CharaCard, current_banner_data) == 52);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CharaCard, temp_chara_card_data) == 108);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CharaCard, current_chara_card_data) == 296);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CharaCard, timestamp) == 484);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CharaCard, flags) == 488);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::CharaCardData>() == 188);
  assert!(align_of::<crate::native::client::game::ui::CharaCardData>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CharaCardData, data8) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CharaCardData, data16) == 82);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CharaCardData, data32) == 136);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::CollectablesShop>() == 728);
  assert!(align_of::<crate::native::client::game::ui::CollectablesShop>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::CompanionInfo>() == 80);
  assert!(align_of::<crate::native::client::game::ui::CompanionInfo>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CompanionInfo, companion) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CompanionInfo, time_left) == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::CompanionInfo,
      _buddy_equip_unlock_bitmask
    ) == 12
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CompanionInfo, _buddy_equip_row_ids) == 26);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CompanionInfo, _name) == 29);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CompanionInfo, current_xp) == 52);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CompanionInfo, rank) == 56);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CompanionInfo, stars) == 57);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CompanionInfo, skill_points) == 58);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CompanionInfo, _levels) == 59);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CompanionInfo, active_command) == 62);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CompanionInfo, favorite_feed) == 63);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CompanionInfo, current_color_stain_id) == 64);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::CompanionInfo, mounted) == 65);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::ContentFinderConditionInterface>() == 16);
  assert!(align_of::<crate::native::client::game::ui::ContentFinderConditionInterface>() == 8);
  assert!(crate::native::client::game::ui::ContentFinderConditionInterface::CONTENT_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::ui::ContentFinderConditionInterface::VIRTUAL_TABLE_OFFSET == 0);
  assert!(
    crate::native::client::game::ui::ContentFinderConditionInterface::CONTENT_FINDER_CONDITION_ROW_ID_OFFSET == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::ContentInterface>() == 8);
  assert!(align_of::<crate::native::client::game::ui::ContentInterface>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::ContentInterface, virtual_table) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::ContentRoulette>() == 16);
  assert!(align_of::<crate::native::client::game::ui::ContentRoulette>() == 8);
  assert!(crate::native::client::game::ui::ContentRoulette::CONTENT_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::ui::ContentRoulette::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::ui::ContentRoulette::CONTENT_ROULETTE_ROW_ID_OFFSET == 8);
  assert!(crate::native::client::game::ui::ContentRoulette::CONTENT_ROULETTE_OPEN_RULE_TYPE_OFFSET == 9);
  assert!(crate::native::client::game::ui::ContentRoulette::UNLOCKED_OFFSET == 10);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::ContentsFinder>() == 176);
  assert!(align_of::<crate::native::client::game::ui::ContentsFinder>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::ContentsFinder, loot_rules) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::ContentsFinder, is_unrestricted_party) == 25);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::ContentsFinder, is_minimal_il) == 26);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::ContentsFinder, is_silence_echo) == 27);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::ContentsFinder, is_explorer_mode) == 28);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::ContentsFinder, is_level_sync) == 29);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinder,
      is_limited_leveling_roulette
    ) == 30
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::ContentsFinder, queue_info) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::ContentsFinderQueueInfo>() == 144);
  assert!(align_of::<crate::native::client::game::ui::ContentsFinderQueueInfo>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      _queued_entries
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      queued_class_job_id
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      popped_content_in_progress_start_timestamp
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      entered_queue_timestamp
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      queue_ready_timestamp
    ) == 68
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      next_queue_update_timestamp
    ) == 76
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::ContentsFinderQueueInfo, queue_state) == 85);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      queued_content_roulette_id
    ) == 90
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      clamped_position_in_queue
    ) == 91
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      position_in_queue
    ) == 92
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      popped_content_loot_rule
    ) == 93
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      popped_content_is_in_progress
    ) == 96
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::ContentsFinderQueueInfo, info_state) == 98);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      popped_queue_entry
    ) == 124
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      popped_content_is_unrestricted_party
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      popped_content_is_minimal_il
    ) == 137
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      popped_content_is_level_sync
    ) == 138
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      popped_content_is_silence_echo
    ) == 139
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      popped_content_is_explorer_mode
    ) == 140
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::ContentsFinderQueueInfo,
      popped_content_is_limited_leveling
    ) == 141
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::ContentsNote>() == 184);
  assert!(align_of::<crate::native::client::game::ui::ContentsNote>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::ContentsNote, _completion_flags) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::ContentsNote, state) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::ContentsNote, selected_tab) == 28);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::ContentsNote, display_count) == 29);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::ContentsNote, _display_ids) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::ContentsNote, _display_statuses) == 108);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::DailyQuestSupply>() == 1000);
  assert!(align_of::<crate::native::client::game::ui::DailyQuestSupply>() == 8);
  assert!(crate::native::client::game::ui::DailyQuestSupply::ATK_EVENT_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::ui::DailyQuestSupply::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::DirectorTodo>() == 328);
  assert!(align_of::<crate::native::client::game::ui::DirectorTodo>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::DirectorTodo, director) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::DirectorTodo, title) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::DirectorTodo, objective) == 112);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::DirectorTodo, relief_text) == 216);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::DirectorTodo, is_full_update_pending) == 320);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::DirectorTodo, is_shown) == 321);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::DutyHelperInfo>() == 40);
  assert!(align_of::<crate::native::client::game::ui::DutyHelperInfo>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::DutyHelperInfo, duty_helpers) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::DutyHelperInfo, has_helpers) == 9);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::DutyHelperInfo, _e_npc_ids) == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::Emj>() == 56);
  assert!(align_of::<crate::native::client::game::ui::Emj>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::EurekaElementalEdit>() == 24);
  assert!(align_of::<crate::native::client::game::ui::EurekaElementalEdit>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::FieldMarker>() == 32);
  assert!(align_of::<crate::native::client::game::ui::FieldMarker>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::FieldMarker, position) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::FieldMarker, x) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::FieldMarker, y) == 20);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::FieldMarker, z) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::FieldMarker, active) == 28);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::FishRecord>() == 824);
  assert!(align_of::<crate::native::client::game::ui::FishRecord>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::FishingNote>() == 224);
  assert!(align_of::<crate::native::client::game::ui::FishingNote>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::FishingNote, game_event_callback) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::FishingNote, _load_states) == 72);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::FishingNote, mode) == 80);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::FishingNote, fishing_spot_sheet_waiter) == 112);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::FishingNote,
      fish_parameter_sheet_waiter
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::FishingNote,
      spearfishing_notebook_sheet_waiter
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::FishingNote,
      spearfishing_item_sheet_waiter
    ) == 136
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::FishingNote, fishing_note_sheet_waiter) == 144);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::GCSupply>() == 11304);
  assert!(align_of::<crate::native::client::game::ui::GCSupply>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::GameEventCallback>() == 8);
  assert!(align_of::<crate::native::client::game::ui::GameEventCallback>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::GatheringNote>() == 1832);
  assert!(align_of::<crate::native::client::game::ui::GatheringNote>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::GoldSaucerContent>() == 24);
  assert!(align_of::<crate::native::client::game::ui::GoldSaucerContent>() == 8);
  assert!(crate::native::client::game::ui::GoldSaucerContent::CONTENT_FINDER_CONDITION_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::ui::GoldSaucerContent::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::ui::GoldSaucerContent::GOLD_SAUCER_CONTENT_ID_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::GuildOrderReward>() == 96);
  assert!(align_of::<crate::native::client::game::ui::GuildOrderReward>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::GuildOrderReward, guild_order_sheet) == 80);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::GuildOrderReward,
      guild_order_sheet_waiter
    ) == 88
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::Hate>() == 264);
  assert!(align_of::<crate::native::client::game::ui::Hate>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Hate, _hate_info) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Hate, hate_array_length) == 256);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Hate, hate_target_id) == 260);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::HateInfo>() == 8);
  assert!(align_of::<crate::native::client::game::ui::HateInfo>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::HateInfo, entity_id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::HateInfo, enmity) == 4);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::Hater>() == 2312);
  assert!(align_of::<crate::native::client::game::ui::Hater>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Hater, _haters) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Hater, hater_count) == 2304);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::HaterInfo>() == 72);
  assert!(align_of::<crate::native::client::game::ui::HaterInfo>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::HaterInfo, _name) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::HaterInfo, entity_id) == 64);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::HaterInfo, enmity) == 68);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::Hotbar>() == 8);
  assert!(align_of::<crate::native::client::game::ui::Hotbar>() == 8);
  assert!(crate::native::client::game::ui::Hotbar::CLEAR_CALLBACK_OFFSET == 0);
  assert!(crate::native::client::game::ui::Hotbar::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::Inspect>() == 672);
  assert!(align_of::<crate::native::client::game::ui::Inspect>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, is_inspect_requested) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, request_cooldown) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, entity_id) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, type_) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, world_id) == 18);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, _name) == 20);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, _online_id) == 84);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, sex) == 116);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, class_job_id) == 117);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, level) == 118);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, synced_level) == 119);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, average_item_level) == 120);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, title_id) == 122);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, grand_company_index) == 124);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, grand_company_rank) == 125);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, customize_data) == 126);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, buddy_equip_top) == 152);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, buddy_equip_body) == 153);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, buddy_equip_legs) == 154);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, _weapon_model_ids) == 160);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, _equipment_model_ids) == 176);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, _glasses_ids) == 256);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, _base_params) == 260);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, unk_word22c) == 556);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, gear_visibility_flag) == 558);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, free_company_crest_data) == 560);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, free_company_crest_bitfield) == 568);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, _buddy_owner_name) == 569);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, buddy_rank) == 633);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, buddy_stain) == 634);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, buddy_defender_level) == 635);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, buddy_attacker_level) == 636);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, buddy_healer_level) == 637);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Inspect, _content_key_value_data) == 644);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::InstanceContent>() == 120);
  assert!(align_of::<crate::native::client::game::ui::InstanceContent>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::InstanceContent, _spectator_ids) == 56);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::InstanceContent,
      ranked_crystalline_conflict_hosting_data_center_id
    ) == 108
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::InstanceContent,
      is_limited_time_bonus_active
    ) == 112
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::InstanceContentExcelWrapper>() == 24);
  assert!(align_of::<crate::native::client::game::ui::InstanceContentExcelWrapper>() == 8);
  assert!(crate::native::client::game::ui::InstanceContentExcelWrapper::CONTENT_FINDER_CONDITION_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::ui::InstanceContentExcelWrapper::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::ui::InstanceContentExcelWrapper::INSTANCE_CONTENT_ID_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::Journal>() == 18280);
  assert!(align_of::<crate::native::client::game::ui::Journal>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::LimitBreakController>() == 16);
  assert!(align_of::<crate::native::client::game::ui::LimitBreakController>() == 2);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LimitBreakController, bar_count) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LimitBreakController, current_units) == 10);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LimitBreakController, bar_units) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LimitBreakController, is_pv_p) == 15);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::Loot>() == 1760);
  assert!(align_of::<crate::native::client::game::ui::Loot>() == 8);
  assert!(crate::native::client::game::ui::Loot::ATK_EVENT_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::ui::Loot::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::ui::Loot::_ITEMS_OFFSET == 16);
  assert!(crate::native::client::game::ui::Loot::SELECTED_INDEX_OFFSET == 1104);
  assert!(crate::native::client::game::ui::Loot::UNK_OBJECT_ID_OFFSET == 1112);
  assert!(crate::native::client::game::ui::Loot::UNK_OBJECT_ID2_OFFSET == 1720);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::LootItem>() == 68);
  assert!(align_of::<crate::native::client::game::ui::LootItem>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LootItem, chest_object_id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LootItem, chest_item_index) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LootItem, item_id) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LootItem, item_count) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LootItem, _materia) == 14);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LootItem, _glamour_stain_ids) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LootItem, glamour_item_id) == 28);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LootItem, roll_state) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LootItem, roll_result) == 36);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LootItem, roll_value) == 40);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LootItem, time) == 44);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LootItem, max_time) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LootItem, weekly_loot_item) == 52);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LootItem, loot_mode) == 56);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::LootItemMateria>() == 2);
  assert!(align_of::<crate::native::client::game::ui::LootItemMateria>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LootItemMateria, materia_id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::LootItemMateria, materia_grade) == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::LovmRanking>() == 7228);
  assert!(align_of::<crate::native::client::game::ui::LovmRanking>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::Map>() == 16416);
  assert!(align_of::<crate::native::client::game::ui::Map>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Map, _quest_markers) == 192);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Map, _levequest_markers) == 4512);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Map, active_levequest_marker) == 6824);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Map, unaccepted_quest_markers) == 6976);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Map, guild_leve_assignment_markers) == 7048);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Map, guild_order_guide_markers) == 7120);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Map, _housing_markers) == 7136);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Map, triple_triad_markers) == 16064);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Map, custom_talk_markers) == 16080);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::Map, gemstone_trader_markers) == 16248);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::MapMarkerData>() == 80);
  assert!(align_of::<crate::native::client::game::ui::MapMarkerData>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MapMarkerData, level_id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MapMarkerData, objective_id) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MapMarkerData, tooltip_string) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MapMarkerData, icon_id) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MapMarkerData, position) == 28);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MapMarkerData, radius) == 40);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MapMarkerData, map_id) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MapMarkerData, place_name_zone_id) == 52);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MapMarkerData, place_name_id) == 56);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MapMarkerData, end_timestamp) == 60);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MapMarkerData, recommended_level) == 64);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MapMarkerData, territory_type_id) == 66);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MapMarkerData, data_id) == 68);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MapMarkerData, marker_type) == 70);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MapMarkerData, event_state) == 71);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MapMarkerData, flags) == 72);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::MarkerInfo>() == 144);
  assert!(align_of::<crate::native::client::game::ui::MarkerInfo>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MarkerInfo, objective_id) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MarkerInfo, label) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MarkerInfo, marker_data) == 112);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MarkerInfo, recommended_level) == 136);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MarkerInfo, should_render) == 139);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::MarkerPresetPlacement>() == 104);
  assert!(align_of::<crate::native::client::game::ui::MarkerPresetPlacement>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MarkerPresetPlacement, _active) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MarkerPresetPlacement, _x) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MarkerPresetPlacement, _y) == 40);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MarkerPresetPlacement, _z) == 72);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::MarkingController>() == 736);
  assert!(align_of::<crate::native::client::game::ui::MarkingController>() == 1);
  assert!(crate::native::client::game::ui::MarkingController::_MARKERS_OFFSET == 16);
  assert!(crate::native::client::game::ui::MarkingController::_LETTER_MARKERS_OFFSET == 152);
  assert!(crate::native::client::game::ui::MarkingController::_MARKER_TIMES_OFFSET == 256);
  assert!(crate::native::client::game::ui::MarkingController::_FIELD_MARKERS_OFFSET == 480);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::MassivePcContentTodo>() == 336);
  assert!(align_of::<crate::native::client::game::ui::MassivePcContentTodo>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::MassivePcContentTodo,
      excel_sheet_waiter
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MassivePcContentTodo, director) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MassivePcContentTodo, title) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MassivePcContentTodo, objective) == 120);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MassivePcContentTodo, relief_text) == 224);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::MassivePcContentTodo,
      full_update_pending
    ) == 328
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MassivePcContentTodo, shown) == 329);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::MateriaTrade>() == 72);
  assert!(align_of::<crate::native::client::game::ui::MateriaTrade>() == 8);
  assert!(crate::native::client::game::ui::MateriaTrade::ATK_EVENT_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::ui::MateriaTrade::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::ui::MateriaTrade::CONTAINER1_OFFSET == 16);
  assert!(crate::native::client::game::ui::MateriaTrade::_CONTAINERS_OFFSET == 16);
  assert!(crate::native::client::game::ui::MateriaTrade::CONTAINER2_OFFSET == 20);
  assert!(crate::native::client::game::ui::MateriaTrade::CONTAINER3_OFFSET == 24);
  assert!(crate::native::client::game::ui::MateriaTrade::CONTAINER4_OFFSET == 28);
  assert!(crate::native::client::game::ui::MateriaTrade::CONTAINER5_OFFSET == 32);
  assert!(crate::native::client::game::ui::MateriaTrade::MATERIA_ID1_OFFSET == 36);
  assert!(crate::native::client::game::ui::MateriaTrade::_SLOTS_OFFSET == 36);
  assert!(crate::native::client::game::ui::MateriaTrade::MATERIA_ID2_OFFSET == 38);
  assert!(crate::native::client::game::ui::MateriaTrade::MATERIA_ID3_OFFSET == 40);
  assert!(crate::native::client::game::ui::MateriaTrade::MATERIA_ID4_OFFSET == 42);
  assert!(crate::native::client::game::ui::MateriaTrade::MATERIA_ID5_OFFSET == 44);
  assert!(crate::native::client::game::ui::MateriaTrade::QUANTITY1_OFFSET == 48);
  assert!(crate::native::client::game::ui::MateriaTrade::_QUANTITIES_OFFSET == 48);
  assert!(crate::native::client::game::ui::MateriaTrade::QUANTITY2_OFFSET == 52);
  assert!(crate::native::client::game::ui::MateriaTrade::QUANTITY3_OFFSET == 56);
  assert!(crate::native::client::game::ui::MateriaTrade::QUANTITY4_OFFSET == 60);
  assert!(crate::native::client::game::ui::MateriaTrade::QUANTITY5_OFFSET == 64);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::MobHunt>() == 496);
  assert!(align_of::<crate::native::client::game::ui::MobHunt>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MobHunt, _available_mark_id) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MobHunt, _obtained_mark_id) == 30);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MobHunt, _current_kills) == 52);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::MobHunt, obtained_flags) == 492);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::NpcTrade>() == 808);
  assert!(align_of::<crate::native::client::game::ui::NpcTrade>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::NpcTrade, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::NpcTrade, requests) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::NpcYell>() == 10320);
  assert!(align_of::<crate::native::client::game::ui::NpcYell>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::NpcYell, npc_yell_sheet) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::NpcYell, _yell_slots) == 72);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::NpcYell, _yell_info) == 1352);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::NpcYell, unhandled_yell_count) == 10312);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::NpcYell, unhandled_battle_talk_count) == 10313);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::NpcYell, unk284a) == 10314);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::PartyContent>() == 24);
  assert!(align_of::<crate::native::client::game::ui::PartyContent>() == 8);
  assert!(crate::native::client::game::ui::PartyContent::CONTENT_FINDER_CONDITION_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::ui::PartyContent::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::ui::PartyContent::PARTY_CONTENT_ID_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::PetInfo>() == 16);
  assert!(align_of::<crate::native::client::game::ui::PetInfo>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PetInfo, pet) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PetInfo, order) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PetInfo, stance) == 9);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::PlayerState>() == 2344);
  assert!(align_of::<crate::native::client::game::ui::PlayerState>() == 8);
  assert!(crate::native::client::game::ui::PlayerState::IS_LOADED_OFFSET == 0);
  assert!(crate::native::client::game::ui::PlayerState::_CHARACTER_NAME_OFFSET == 1);
  assert!(crate::native::client::game::ui::PlayerState::_ONLINE_ID_OFFSET == 65);
  assert!(crate::native::client::game::ui::PlayerState::ENTITY_ID_OFFSET == 100);
  assert!(crate::native::client::game::ui::PlayerState::CONTENT_ID_OFFSET == 104);
  assert!(crate::native::client::game::ui::PlayerState::_PENALTY_TIMESTAMPS_OFFSET == 112);
  assert!(crate::native::client::game::ui::PlayerState::HAS_ADDICTION_RESTRICTIONS_OFFSET == 120);
  assert!(crate::native::client::game::ui::PlayerState::MAX_LEVEL_OFFSET == 121);
  assert!(crate::native::client::game::ui::PlayerState::MAX_EXPANSION_OFFSET == 122);
  assert!(crate::native::client::game::ui::PlayerState::SEX_OFFSET == 123);
  assert!(crate::native::client::game::ui::PlayerState::RACE_OFFSET == 124);
  assert!(crate::native::client::game::ui::PlayerState::TRIBE_OFFSET == 125);
  assert!(crate::native::client::game::ui::PlayerState::CURRENT_CLASS_JOB_ID_OFFSET == 126);
  assert!(crate::native::client::game::ui::PlayerState::CURRENT_CLASS_JOB_ROW_OFFSET == 128);
  assert!(crate::native::client::game::ui::PlayerState::CURRENT_LEVEL_OFFSET == 136);
  assert!(crate::native::client::game::ui::PlayerState::_CLASS_JOB_LEVELS_OFFSET == 138);
  assert!(crate::native::client::game::ui::PlayerState::_CLASS_JOB_EXPERIENCE_OFFSET == 208);
  assert!(crate::native::client::game::ui::PlayerState::SYNCED_LEVEL_OFFSET == 348);
  assert!(crate::native::client::game::ui::PlayerState::IS_LEVEL_SYNCED_OFFSET == 350);
  assert!(crate::native::client::game::ui::PlayerState::HAS_PREMIUM_SADDLEBAG_OFFSET == 351);
  assert!(crate::native::client::game::ui::PlayerState::GUARDIAN_DEITY_OFFSET == 354);
  assert!(crate::native::client::game::ui::PlayerState::BIRTH_MONTH_OFFSET == 355);
  assert!(crate::native::client::game::ui::PlayerState::BIRTH_DAY_OFFSET == 356);
  assert!(crate::native::client::game::ui::PlayerState::FIRST_CLASS_OFFSET == 357);
  assert!(crate::native::client::game::ui::PlayerState::START_TOWN_OFFSET == 358);
  assert!(crate::native::client::game::ui::PlayerState::QUEST_SPECIAL_FLAGS_OFFSET == 359);
  assert!(crate::native::client::game::ui::PlayerState::_ACTIVE_FESTIVAL_IDS_OFFSET == 360);
  assert!(crate::native::client::game::ui::PlayerState::_ACTIVE_FESTIVAL_PHASES_OFFSET == 376);
  assert!(crate::native::client::game::ui::PlayerState::BASE_STRENGTH_OFFSET == 400);
  assert!(crate::native::client::game::ui::PlayerState::BASE_DEXTERITY_OFFSET == 404);
  assert!(crate::native::client::game::ui::PlayerState::BASE_VITALITY_OFFSET == 408);
  assert!(crate::native::client::game::ui::PlayerState::BASE_INTELLIGENCE_OFFSET == 412);
  assert!(crate::native::client::game::ui::PlayerState::BASE_MIND_OFFSET == 416);
  assert!(crate::native::client::game::ui::PlayerState::BASE_PIETY_OFFSET == 420);
  assert!(crate::native::client::game::ui::PlayerState::_ATTRIBUTES_OFFSET == 424);
  assert!(crate::native::client::game::ui::PlayerState::GRAND_COMPANY_OFFSET == 720);
  assert!(crate::native::client::game::ui::PlayerState::_GC_RANKS_OFFSET == 721);
  assert!(crate::native::client::game::ui::PlayerState::HOME_AETHERYTE_ID_OFFSET == 724);
  assert!(crate::native::client::game::ui::PlayerState::FAVOURITE_AETHERYTE_COUNT_OFFSET == 726);
  assert!(crate::native::client::game::ui::PlayerState::_FAVOURITE_AETHERYTES_OFFSET == 728);
  assert!(crate::native::client::game::ui::PlayerState::FREE_AETHERYTE_ID_OFFSET == 736);
  assert!(crate::native::client::game::ui::PlayerState::_FREE_AETHERYTE_IDS_OFFSET == 736);
  assert!(crate::native::client::game::ui::PlayerState::FREE_AETHERYTE_PS_PLUS_OFFSET == 738);
  assert!(crate::native::client::game::ui::PlayerState::FREE_AETHERYTE_NSO_OFFSET == 740);
  assert!(crate::native::client::game::ui::PlayerState::BASE_RESTED_EXPERIENCE_OFFSET == 744);
  assert!(crate::native::client::game::ui::PlayerState::UNK2DC_OFFSET == 768);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_MOUNTS_OFFSET == 769);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_ORNAMENTS_OFFSET == 814);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_GLASSES_STYLES_OFFSET == 822);
  assert!(crate::native::client::game::ui::PlayerState::NUM_OWNED_MOUNTS_OFFSET == 832);
  assert!(crate::native::client::game::ui::PlayerState::NUM_OWNED_MOUNTS_MINUS1_OFFSET == 834);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_FISHING_SPOTS_OFFSET == 1012);
  assert!(crate::native::client::game::ui::PlayerState::_CAUGHT_FISH_OFFSET == 1055);
  assert!(crate::native::client::game::ui::PlayerState::NUM_FISH_CAUGHT_OFFSET == 1248);
  assert!(crate::native::client::game::ui::PlayerState::FISHING_BAIT_OFFSET == 1252);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_SPEARFISHING_NOTEBOOKS_OFFSET == 1256);
  assert!(crate::native::client::game::ui::PlayerState::_CAUGHT_SPEARFISH_OFFSET == 1265);
  assert!(crate::native::client::game::ui::PlayerState::NUM_SPEARFISH_CAUGHT_OFFSET == 1304);
  assert!(crate::native::client::game::ui::PlayerState::UNKNOWN_UNIX_TIMESTAMP_OFFSET == 1308);
  assert!(crate::native::client::game::ui::PlayerState::_CONTENT_ROULETTE_COMPLETION_OFFSET == 1312);
  assert!(crate::native::client::game::ui::PlayerState::PLAYER_COMMENDATIONS_OFFSET == 1324);
  assert!(crate::native::client::game::ui::PlayerState::_SELECTED_POSES_OFFSET == 1326);
  assert!(crate::native::client::game::ui::PlayerState::_PLAYER_STATE_FLAGS_OFFSET == 1334);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_SECRET_RECIPE_BOOKS_OFFSET == 1337);
  assert!(crate::native::client::game::ui::PlayerState::SIGHTSEEING_LOG_UNLOCK_STATE_OFFSET == 1379);
  assert!(crate::native::client::game::ui::PlayerState::SIGHTSEEING_LOG_UNLOCK_STATE_EX_OFFSET == 1380);
  assert!(crate::native::client::game::ui::PlayerState::_COMPLETED_ADVENTURES_OFFSET == 1381);
  assert!(crate::native::client::game::ui::PlayerState::_UNK_ADVENTURE_BITMASK_OFFSET == 1425);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_AETHER_CURRENTS_OFFSET == 1473);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_AETHER_CURRENT_COMP_FLG_SETS_OFFSET == 1529);
  assert!(crate::native::client::game::ui::PlayerState::DELIVERY_LEVEL_OFFSET == 1533);
  assert!(crate::native::client::game::ui::PlayerState::MEISTER_FLAG_OFFSET == 1535);
  assert!(crate::native::client::game::ui::PlayerState::WEEKLY_LOCKOUT_INFO_OFFSET == 1536);
  assert!(crate::native::client::game::ui::PlayerState::SQUADRON_MISSION_COMPLETION_TIMESTAMP_OFFSET == 1540);
  assert!(crate::native::client::game::ui::PlayerState::SQUADRON_TRAINING_COMPLETION_TIMESTAMP_OFFSET == 1544);
  assert!(crate::native::client::game::ui::PlayerState::ACTIVE_GC_ARMY_EXPEDITION_OFFSET == 1548);
  assert!(crate::native::client::game::ui::PlayerState::ACTIVE_GC_ARMY_TRAINING_OFFSET == 1550);
  assert!(crate::native::client::game::ui::PlayerState::HAS_NEW_GC_ARMY_CANDIDATE_OFFSET == 1552);
  assert!(crate::native::client::game::ui::PlayerState::CAN_FLY_OFFSET == 1553);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_MINER_FOLKLORE_TOMES_OFFSET == 1554);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_BOTANIST_FOLKLORE_TOMES_OFFSET == 1556);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_FISHING_FOLKLORE_TOMES_OFFSET == 1558);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_ORCHESTRION_ROLLS_OFFSET == 1560);
  assert!(crate::native::client::game::ui::PlayerState::_COMPLETED_BEGINNER_TRAINING_OFFSET == 1672);
  assert!(crate::native::client::game::ui::PlayerState::_COMPLETED_MASKED_CARNIVALE_OFFSET == 1676);
  assert!(crate::native::client::game::ui::PlayerState::_COMPLETED_VVD_NOTEBOOK_CONTENTS_OFFSET == 1680);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_SPECIAL_CONTENT_OFFSET == 1687);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_RAIDS_OFFSET == 1688);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_DUNGEONS_OFFSET == 1716);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_GUILD_ORDERS_OFFSET == 1734);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_TRIALS_OFFSET == 1744);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_CRYSTALLINE_CONFLICTS_OFFSET == 1758);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_FRONTLINES_OFFSET == 1761);
  assert!(crate::native::client::game::ui::PlayerState::_COMPLETED_RAIDS_OFFSET == 1763);
  assert!(crate::native::client::game::ui::PlayerState::_COMPLETED_DUNGEONS_OFFSET == 1791);
  assert!(crate::native::client::game::ui::PlayerState::_COMPLETED_GUILD_ORDERS_OFFSET == 1809);
  assert!(crate::native::client::game::ui::PlayerState::_COMPLETED_TRIALS_OFFSET == 1819);
  assert!(crate::native::client::game::ui::PlayerState::_COMPLETED_CRYSTALLINE_CONFLICTS_OFFSET == 1833);
  assert!(crate::native::client::game::ui::PlayerState::_COMPLETED_FRONTLINES_OFFSET == 1836);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_MISC_CONTENT_OFFSET == 1838);
  assert!(crate::native::client::game::ui::PlayerState::_COMPLETED_MISC_CONTENT_OFFSET == 1843);
  assert!(crate::native::client::game::ui::PlayerState::GOLD_SAUCER_CONTENT_STATUS_OFFSET == 1848);
  assert!(crate::native::client::game::ui::PlayerState::COMPLETED_LO_VM_STAGES_OFFSET == 1849);
  assert!(crate::native::client::game::ui::PlayerState::_WEEKLY_BINGO_ORDER_DATA_OFFSET == 1860);
  assert!(crate::native::client::game::ui::PlayerState::_WEEKLY_BINGO_REWARD_DATA_OFFSET == 1876);
  assert!(crate::native::client::game::ui::PlayerState::WEEKLY_BINGO_STICKERS_OFFSET == 1880);
  assert!(crate::native::client::game::ui::PlayerState::WEEKLY_BINGO_FLAGS_OFFSET == 1884);
  assert!(crate::native::client::game::ui::PlayerState::_WEEKLY_BINGO_TASK_STATUS_OFFSET == 1888);
  assert!(crate::native::client::game::ui::PlayerState::WEEKLY_BINGO_REQUEST_OPEN_BINGO_NO_OFFSET == 1892);
  assert!(crate::native::client::game::ui::PlayerState::WEEKLY_BINGO_EXP_MULTIPLIER_OFFSET == 1952);
  assert!(crate::native::client::game::ui::PlayerState::WEEKLY_BINGO_UNK63_OFFSET == 1953);
  assert!(crate::native::client::game::ui::PlayerState::_CONTENT_KEY_VALUE_DATA_OFFSET == 1960);
  assert!(crate::native::client::game::ui::PlayerState::MENTOR_VERSION_OFFSET == 2104);
  assert!(crate::native::client::game::ui::PlayerState::_DESYNTHESIS_LEVELS_OFFSET == 2108);
  assert!(crate::native::client::game::ui::PlayerState::FAUX_HOLLOWS_TIMESTAMP_OFFSET == 2140);
  assert!(crate::native::client::game::ui::PlayerState::FAUX_HOLLOWS_STATE_OFFSET == 2144);
  assert!(crate::native::client::game::ui::PlayerState::COMPLETED_CRYSTARIUM_DELIVERY_QUESTS_OFFSET == 2152);
  assert!(crate::native::client::game::ui::PlayerState::UNLOCKED_MC_GUFFINS_OFFSET == 2176);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_FRAMERS_KITS_OFFSET == 2192);
  assert!(crate::native::client::game::ui::PlayerState::_UNLOCKED_FRAMERS_KITS_BITMASK_OFFSET == 2192);
  assert!(crate::native::client::game::ui::PlayerState::UNK_TOFU_TIMESTAMP_OFFSET == 2264);
  assert!(crate::native::client::game::ui::PlayerState::TRACKED_STATUSES_OFFSET == 2272);
  assert!(crate::native::client::game::ui::PlayerState::TRACKED_ACTION_UNLOCKS_OFFSET == 2288);
  assert!(crate::native::client::game::ui::PlayerState::TRACKED_TRAIT_UNLOCKS_OFFSET == 2304);
  assert!(crate::native::client::game::ui::PlayerState::TRACKED_TRAIT_UNLOCKS_DIRTY_OFFSET == 2320);
  assert!(crate::native::client::game::ui::PlayerState::TRACKED_ACTION_UNLOCKS_DIRTY_OFFSET == 2321);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::PublicContent>() == 24);
  assert!(align_of::<crate::native::client::game::ui::PublicContent>() == 8);
  assert!(crate::native::client::game::ui::PublicContent::CONTENT_FINDER_CONDITION_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::ui::PublicContent::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::ui::PublicContent::PUBLIC_CONTENT_ID_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::PublicInstance>() == 40);
  assert!(align_of::<crate::native::client::game::ui::PublicInstance>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PublicInstance, addon_id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PublicInstance, close_countdown) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PublicInstance, territory_type_id) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PublicInstance, event_listener) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PublicInstance, instance_id) == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::PvPProfile>() == 140);
  assert!(align_of::<crate::native::client::game::ui::PvPProfile>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, is_loaded) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, experience_maelstrom) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, experience_twin_adder) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, experience_immortal_flames) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, rank_maelstrom) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, rank_twin_adder) == 17);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, rank_immortal_flames) == 18);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, series) == 36);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, series_current_rank) == 37);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, series_claimed_rank) == 38);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, series_experience) == 40);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      previous_series_claimed_rank
    ) == 42
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, previous_series_rank) == 43);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, frontline_total_matches) == 52);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, frontline_total_first_place) == 56);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      frontline_total_second_place
    ) == 60
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, frontline_total_third_place) == 64);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, frontline_weekly_matches) == 68);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      frontline_weekly_first_place
    ) == 70
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      frontline_weekly_second_place
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      frontline_weekly_third_place
    ) == 74
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, crystalline_conflict_season) == 77);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      crystalline_conflict_casual_matches
    ) == 78
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      crystalline_conflict_casual_matches_won
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      crystalline_conflict_ranked_matches
    ) == 82
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      crystalline_conflict_ranked_matches_won
    ) == 84
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      crystalline_conflict_current_crystal_credit
    ) == 90
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      crystalline_conflict_highest_crystal_credit
    ) == 92
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      crystalline_conflict_current_rank
    ) == 98
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      crystalline_conflict_highest_rank
    ) == 99
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      crystalline_conflict_current_riser
    ) == 100
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      crystalline_conflict_highest_riser
    ) == 101
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      crystalline_conflict_current_rising_stars
    ) == 102
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      crystalline_conflict_highest_rising_stars
    ) == 103
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, rival_wings_total_matches) == 124);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      rival_wings_total_matches_won
    ) == 128
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::PvPProfile, rival_wings_weekly_matches) == 132);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::PvPProfile,
      rival_wings_weekly_matches_won
    ) == 136
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::QTE>() == 40);
  assert!(align_of::<crate::native::client::game::ui::QTE>() == 8);
  assert!(crate::native::client::game::ui::QTE::ATK_EVENT_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::ui::QTE::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::ui::QTE::AGENT_ID_OFFSET == 24);
  assert!(crate::native::client::game::ui::QTE::FLAGS1_OFFSET == 38);
  assert!(crate::native::client::game::ui::QTE::FLAGS2_OFFSET == 39);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::QuestTodoList>() == 1088);
  assert!(align_of::<crate::native::client::game::ui::QuestTodoList>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QuestTodoList, todo) == 168);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::QuestTodoList,
      pending_gathering_leve_row_id_index
    ) == 828
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QuestTodoList, quest_sheet) == 832);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QuestTodoList, quest_sheet_waiter) == 840);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QuestTodoList, leve_sheet) == 848);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QuestTodoList, leve_sheet_waiter) == 856);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QuestTodoList, craft_leve_sheet) == 864);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QuestTodoList, craft_leve_sheet_waiter) == 872);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QuestTodoList, item_sheet) == 880);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QuestTodoList, item_sheet_waiter) == 888);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QuestTodoList, gathering_leve_sheet) == 896);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::QuestTodoList,
      gathering_leve_sheet_waiter
    ) == 904
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QuestTodoList, fishing_spot_sheet) == 912);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::QuestTodoList,
      _fishing_spot_sheet_waiters
    ) == 920
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::QuestTodoList,
      spearfishing_notebook_sheet
    ) == 1000
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::QuestTodoList,
      _spearfishing_notebook_sheet_waiters
    ) == 1008
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::QuestUI>() == 4096);
  assert!(align_of::<crate::native::client::game::ui::QuestUI>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::QueueInfoState>() == 16);
  assert!(align_of::<crate::native::client::game::ui::QueueInfoState>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QueueInfoState, content_type) == 2);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QueueInfoState, is_reserving_server) == 3);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QueueInfoState, position_in_queue) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QueueInfoState, average_wait_time) == 5);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QueueInfoState, tanks_found) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QueueInfoState, tanks_needed) == 9);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QueueInfoState, healers_found) == 10);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QueueInfoState, healers_needed) == 11);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QueueInfoState, dps_found) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QueueInfoState, dps_needed) == 13);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QueueInfoState, players_found) == 14);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::QueueInfoState, players_needed) == 15);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::RecipeNote>() == 2880);
  assert!(align_of::<crate::native::client::game::ui::RecipeNote>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::RecipeNote, _jobs) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::RecipeNote, recipe_list) == 184);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::RecipeNote,
      _active_craft_required_ingredients
    ) == 192
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::RecipeNote,
      active_craft_status_required
    ) == 272
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::RecipeNote, active_craft_item_required) == 276);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::RecipeNote, active_craft_recipe_id) == 280);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::RecipeNote,
      active_craft_required_craftsmanship
    ) == 282
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::RecipeNote,
      active_craft_required_control
    ) == 284
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::RecipeNote,
      active_craft_quick_synth_craftsmanship
    ) == 286
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::RecipeNote,
      active_craft_quick_synth_control
    ) == 288
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::RecipeNote,
      active_craft_secret_recipe_book
    ) == 290
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::RecipeNote,
      active_craft_crystals0_amount
    ) == 292
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::RecipeNote,
      active_craft_crystals1_amount
    ) == 293
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::RecipeNote, active_craft_craft_type) == 294);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::RecipeNote, unk127) == 295);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::RecipeNote, unk128) == 296);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::RecipeNote,
      active_craft_requires_meister_soul_crystal
    ) == 298
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::RecipeNote, crafting_recipe_id) == 300);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::RecipeNote,
      _craft_ingredient_nq_amounts
    ) == 302
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::RecipeNote,
      _craft_ingredient_hq_amounts
    ) == 308
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::RecipeNote, is_recipe_list_ready) == 2828);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::RelicNote>() == 24);
  assert!(align_of::<crate::native::client::game::ui::RelicNote>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::RelicNote, relic_id) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::RelicNote, relic_note_id) == 9);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::RelicNote, _monster_progress) == 10);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::RelicNote, objective_progress) == 20);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::RelicSphereUpgrade>() == 120);
  assert!(align_of::<crate::native::client::game::ui::RelicSphereUpgrade>() == 8);
  assert!(crate::native::client::game::ui::RelicSphereUpgrade::ATK_EVENT_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::ui::RelicSphereUpgrade::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::Revive>() == 48);
  assert!(align_of::<crate::native::client::game::ui::Revive>() == 8);
  assert!(crate::native::client::game::ui::Revive::ATK_EVENT_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::ui::Revive::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::ui::Revive::STATE_OFFSET == 16);
  assert!(crate::native::client::game::ui::Revive::TIMER_OFFSET == 20);
  assert!(crate::native::client::game::ui::Revive::UNK18_OFFSET == 24);
  assert!(crate::native::client::game::ui::Revive::UNK1C_OFFSET == 28);
  assert!(crate::native::client::game::ui::Revive::FEAST_MEDALS_PREVIOUS_OFFSET == 32);
  assert!(crate::native::client::game::ui::Revive::FEAST_MEDALS_CURRENT_OFFSET == 36);
  assert!(crate::native::client::game::ui::Revive::REVIVE_STATE_OFFSET == 36);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::RidePillon>() == 64);
  assert!(align_of::<crate::native::client::game::ui::RidePillon>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::Telepo>() == 88);
  assert!(align_of::<crate::native::client::game::ui::Telepo>() == 8);
  assert!(crate::native::client::game::ui::Telepo::ATK_EVENT_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::ui::Telepo::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::game::ui::Telepo::TELEPORT_LIST_OFFSET == 16);
  assert!(crate::native::client::game::ui::Telepo::USE_TICKET_INVOKER_OFFSET == 40);
  assert!(crate::native::client::game::ui::Telepo::ACTIVE_TELEPORT_REQUEST_OFFSET == 81);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::TeleportInfo>() == 32);
  assert!(align_of::<crate::native::client::game::ui::TeleportInfo>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TeleportInfo, aetheryte_id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TeleportInfo, gil_cost) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TeleportInfo, territory_id) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TeleportInfo, estate_type) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TeleportInfo, house_id) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TeleportInfo, ward) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TeleportInfo, plot) == 25);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TeleportInfo, sub_index) == 26);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TeleportInfo, is_favourite) == 27);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TeleportInfo, is_free_aetheryte) == 28);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::TerritoryInfo>() == 96);
  assert!(align_of::<crate::native::client::game::ui::TerritoryInfo>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::TerritoryInfo,
      flying_height_max_err_timer
    ) == 8
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TerritoryInfo, dismount_timer) == 12);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::TerritoryInfo,
      lalafell_only_area_teleport_timer
    ) == 16
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TerritoryInfo, map_id_override) == 20);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::TerritoryInfo,
      chat_link_map_id_override
    ) == 24
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TerritoryInfo, in_sanctuary) == 28);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TerritoryInfo, lift_enabled) == 29);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TerritoryInfo, flying_disabled) == 30);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::TerritoryInfo,
      mounts_and_ornaments_disabled
    ) == 31
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TerritoryInfo, lalafell_only) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TerritoryInfo, area_place_name_id) == 36);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::TerritoryInfo, sub_area_place_name_id) == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::TripleTriad>() == 6192);
  assert!(align_of::<crate::native::client::game::ui::TripleTriad>() == 8);
  assert!(crate::native::client::game::ui::TripleTriad::ATK_EVENT_INTERFACE_OFFSET == 0);
  assert!(crate::native::client::game::ui::TripleTriad::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::WarpInfo>() == 232);
  assert!(align_of::<crate::native::client::game::ui::WarpInfo>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, state) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, elapsed_time_since_last_warp) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk8) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, warp_type) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, exit_range) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk18) == 24);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk1c) == 28);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, zone_line_last_hit) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, warp_pos) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk40) == 64);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk41) == 65);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk42) == 66);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk43) == 67);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk44) == 68);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk48) == 72);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, pop_range_id) == 76);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk50) == 80);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk51) == 81);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk52) == 82);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk53) == 83);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk54) == 84);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk55) == 85);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk56) == 86);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk57) == 87);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk58) == 88);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk5c) == 92);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk5d) == 93);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk5e) == 94);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk5f) == 95);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk60) == 96);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, prefetch_collider) == 104);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, prefetch_range) == 112);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::WarpInfo,
      prefetch_range_bound_instance_id
    ) == 120
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, prefetch_range_priority) == 124);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, prefetch_exit_range_id) == 128);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, prefetch_exit_range) == 136);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, prefetch_exit_range_pos) == 144);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::WarpInfo,
      prefetch_exit_range_territory_type
    ) == 160
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::WarpInfo,
      prefetch_exit_range_dest_instance_id
    ) == 164
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk_a8) == 168);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, territory_type_bg) == 176);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, instance_type) == 184);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, dest_instance_id) == 188);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, territory_type_id) == 192);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk_c4) == 196);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk_c5) == 197);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk_c6) == 198);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, unk_c7) == 199);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, local_player_draw_object) == 200);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WarpInfo, _weapons) == 208);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::WeaponState>() == 24);
  assert!(align_of::<crate::native::client::game::ui::WeaponState>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WeaponState, is_unsheathed) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WeaponState, sheathe_cooldown) == 4);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WeaponState, auto_sheath_timer) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WeaponState, auto_sheathe_state) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::WeaponState, auto_attack_state) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::WeatherForecast>() == 32);
  assert!(align_of::<crate::native::client::game::ui::WeatherForecast>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::Wedding>() == 104);
  assert!(align_of::<crate::native::client::game::ui::Wedding>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::achievement_members::AchievementBitmap>() == 510);
  assert!(align_of::<crate::native::client::game::ui::achievement_members::AchievementBitmap>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::achievement_members::AchievementBitmap,
      _bits
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::achievement_members::AchievementVirtualTable>() == 16);
  assert!(align_of::<crate::native::client::game::ui::achievement_members::AchievementVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::achievement_members::AchievementVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::achievement_members::AchievementVirtualTable,
      on_receive_packet
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::buddy_members::BuddyMember>() == 1008);
  assert!(align_of::<crate::native::client::game::ui::buddy_members::BuddyMember>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::buddy_members::BuddyMember, entity_id) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::buddy_members::BuddyMember,
      current_health
    ) == 4
  );
  assert!(core::mem::offset_of!(crate::native::client::game::ui::buddy_members::BuddyMember, max_health) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::buddy_members::BuddyMember, data_id) == 12);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::buddy_members::BuddyMember, synced) == 13);
  assert!(
    core::mem::offset_of!(
      crate::native::client::game::ui::buddy_members::BuddyMember,
      status_manager
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::chara_card_data_members::Data16Struct>() == 54);
  assert!(align_of::<crate::native::client::game::ui::chara_card_data_members::Data16Struct>() == 2);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::BANNER_TIMELINE_OFFSET == 0);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::_DATA_OFFSET == 0);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::ANIMATION_PROGRESS_OFFSET == 2);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::HEAD_DIRECTION_Y_OFFSET == 4);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::HEAD_DIRECTION_X_OFFSET == 6);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::EYE_DIRECTION_Y_OFFSET == 8);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::EYE_DIRECTION_X_OFFSET == 10);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::CAMERA_POSITION_X_OFFSET == 12);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::CAMERA_POSITION_Y_OFFSET == 14);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::CAMERA_POSITION_Z_OFFSET == 16);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::CAMERA_TARGET_X_OFFSET == 18);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::CAMERA_TARGET_Y_OFFSET == 20);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::CAMERA_TARGET_Z_OFFSET == 22);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::IMAGE_ROTATION_OFFSET == 24);
  assert!(
    crate::native::client::game::ui::chara_card_data_members::Data16Struct::DIRECTIONAL_LIGHTING_VERTICAL_ANGLE_OFFSET ==
      26
  );
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::DIRECTIONAL_LIGHTING_HORIZONTAL_ANGLE_OFFSET == 28);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::BANNER_DECORATION_OFFSET == 30);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::BANNER_BG_OFFSET == 32);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::BANNER_FRAME_OFFSET == 34);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::TITLE_ID_OFFSET == 36);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::BASE_PLATE_OFFSET == 38);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::_DECORATIONS_OFFSET == 40);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data16Struct::_GLASSES_IDS_OFFSET == 50);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::chara_card_data_members::Data32Struct>() == 52);
  assert!(align_of::<crate::native::client::game::ui::chara_card_data_members::Data32Struct>() == 4);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data32Struct::TIMESTAMP_OFFSET == 0);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data32Struct::_DATA_OFFSET == 0);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data32Struct::_ITEM_IDS_OFFSET == 4);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::chara_card_data_members::Data8Struct>() == 82);
  assert!(align_of::<crate::native::client::game::ui::chara_card_data_members::Data8Struct>() == 1);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::VERSION_OFFSET == 0);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::_DATA_OFFSET == 0);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::EXPRESSION_OFFSET == 1);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::CAMERA_ZOOM_OFFSET == 2);
  assert!(
    crate::native::client::game::ui::chara_card_data_members::Data8Struct::DIRECTIONAL_LIGHTING_COLOR_RED_OFFSET == 3
  );
  assert!(
    crate::native::client::game::ui::chara_card_data_members::Data8Struct::DIRECTIONAL_LIGHTING_COLOR_GREEN_OFFSET == 4
  );
  assert!(
    crate::native::client::game::ui::chara_card_data_members::Data8Struct::DIRECTIONAL_LIGHTING_COLOR_BLUE_OFFSET == 5
  );
  assert!(
    crate::native::client::game::ui::chara_card_data_members::Data8Struct::DIRECTIONAL_LIGHTING_BRIGHTNESS_OFFSET == 6
  );
  assert!(
    crate::native::client::game::ui::chara_card_data_members::Data8Struct::AMBIENT_LIGHTING_COLOR_RED_OFFSET == 7
  );
  assert!(
    crate::native::client::game::ui::chara_card_data_members::Data8Struct::AMBIENT_LIGHTING_COLOR_GREEN_OFFSET == 8
  );
  assert!(
    crate::native::client::game::ui::chara_card_data_members::Data8Struct::AMBIENT_LIGHTING_COLOR_BLUE_OFFSET == 9
  );
  assert!(
    crate::native::client::game::ui::chara_card_data_members::Data8Struct::AMBIENT_LIGHTING_BRIGHTNESS_OFFSET == 10
  );
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::CLASS_JOB_ID_OFFSET == 11);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::CUSTOMIZE_DATA_OFFSET == 12);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::_ITEM_STAIN0_IDS_OFFSET == 38);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::GEAR_VISIBILITY_FLAG_OFFSET == 50);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::TOP_BORDER_OFFSET == 51);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::BOTTOM_BORDER_OFFSET == 52);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::PREFERRED_CLASS_JOB_ID_OFFSET == 53);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::_ACTIVE_HOURS_WEEKDAYS_OFFSET == 54);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::_ACTIVE_HOURS_WEEKENDS_OFFSET == 57);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::_PLAY_STYLES_OFFSET == 60);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::FLAGS_OFFSET == 66);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::UNK43_OFFSET == 67);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::PRIVACY_FLAGS_OFFSET == 68);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::_ITEM_STAIN1_IDS_OFFSET == 69);
  assert!(crate::native::client::game::ui::chara_card_data_members::Data8Struct::UNK51_OFFSET == 81);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable>() == 736);
  assert!(align_of::<crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, dtor) == 0);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_name) == 8);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_name_short_or_category) == 16);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_content_type) == 32);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_pv_p) == 40);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_image) == 48);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_icon) == 56);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_content_type_icon) == 64);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_required_level) == 72);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_synced_level) == 80);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_item_level_required) == 88);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_item_level_sync) == 96);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_highest_average_item_level_applied) == 104);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_unlocked) == 112);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_completed) == 128);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_in_duty_finder_and_is_unlocked) == 136);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_class_job_category) == 144);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, has_one_player_per_job_details) == 152);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_separated_dps_roles) == 160);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_separated_healer_roles) == 168);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_crystalline_conflict) == 176);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_limited_job_allowed) == 184);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_num_parties) == 192);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_queue_max_players) == 200);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_queue_min_players) == 208);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_tanks_per_party) == 216);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_healers_per_party) == 224);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_total_dps_per_party) == 232);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_melees_per_party) == 240);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_ranged_per_party) == 248);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_party_count) == 256);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_alliance_party_count) == 264);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_role_independent) == 280);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_fixed_item_level_sync) == 288);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_unrestricted_party_allowed) == 296);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_matching_for_alliances_unavailable) == 304);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_member_required_in_every_party) == 312);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_loot_mode_type) == 320);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_additional_loot_rules_available) == 328);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_minimum_il_allowed) == 336);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_alliance_registration_allowed) == 352);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_alliance_registration_min_players) == 368);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_grand_company_required) == 384);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_battle_mentor_with_current_certification_only) == 392);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_registration_data_center_limited) == 416);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_explorer_mode_allowed) == 424);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_reward_reset_type) == 432);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_echo_setting) == 440);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_required_ex_version) == 448);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_time_limit) == 456);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_time_limit_max) == 464);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_content_ui_category) == 480);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_journal_genre) == 488);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_replacement_allowed) == 496);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_territory_type) == 504);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, unknown63) == 512);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_in_duty_finder) == 520);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_high_end_duty) == 528);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_consumable_item_allowed) == 536);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_sort_key) == 544);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_gold_saucer_register_condition_count) == 552);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_gold_saucer_register_condition_addon_id) == 560);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_only_pv_p_team_members) == 592);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_content_close_cycle) == 608);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_duty_recorder_allowed) == 616);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_registration_home_world_limited) == 624);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_current_unreal) == 656);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_registration_allowed_from_any_data_center) == 664);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_crystalline_conflict_gameplay_feature_count) == 672);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_crystalline_conflict_gameplay_feature_addon_id) == 680);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_unlock_type) == 688);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_unlock_criteria) == 696);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, get_penalty_timestamp_array_index) == 712);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_limited_time_bonus) == 720);
  assert!(core::mem::offset_of!(crate::native::client::game::ui::content_finder_condition_interface_members::ContentFinderConditionInterfaceVirtualTable, is_phoenix_down_allowed) == 728);
};
