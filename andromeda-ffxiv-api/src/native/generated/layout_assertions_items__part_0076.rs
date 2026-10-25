use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::SupplyProvisioningItem>() == 168);
  assert!(align_of::<crate::native::client::ui::agent::SupplyProvisioningItem>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::SupplyProvisioningItem, item_id) == 0);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::SupplyProvisioningItem, exp_reward) == 4);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::SupplyProvisioningItem, seal_reward) == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::SupplyProvisioningItem, num_requested) == 26);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::SupplyProvisioningItem, item_name) == 40);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::SupplyProvisioningItem,
      item_category_icon_id
    ) == 144
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::TempMapMarker>() == 280);
  assert!(align_of::<crate::native::client::ui::agent::TempMapMarker>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TempMapMarker, tooltip_text) == 0);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TempMapMarker, map_marker) == 104);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TempMapMarker, style_flags) == 168);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TempMapMarker, type_) == 172);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::TofuBoard>() == 136);
  assert!(align_of::<crate::native::client::ui::agent::TofuBoard>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuBoard, objects) == 0);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuBoard, name) == 24);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuBoard, background) == 132);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::TofuBoardShort>() == 24);
  assert!(align_of::<crate::native::client::ui::agent::TofuBoardShort>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuBoardShort, board) == 0);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuBoardShort, name) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::TofuListData>() == 16024);
  assert!(align_of::<crate::native::client::ui::agent::TofuListData>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, _boards) == 0);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, _board_shorts) == 9520);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, total_saved_list) == 11200);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, total_saved_boards) == 11204);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, total_saved) == 11208);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, saved_selected_index) == 11212);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, total_shared_list) == 11216);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, total_shared_boards) == 11220);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, total_shared) == 11224);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, shared_selected_index) == 11228);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, move_to_folder_dialog) == 11232);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, settings_dialog) == 15640);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, select_yes_no_text) == 15864);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, agent) == 15968);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, ui_module) == 15976);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, unk3e70) == 15984);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, unk3e7c) == 15996);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, is_shared_list_open) == 16004);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, unk3e88) == 16008);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuListData, child_addon_id) == 16012);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::TofuMoveToFolder>() == 4408);
  assert!(align_of::<crate::native::client::ui::agent::TofuMoveToFolder>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuMoveToFolder, unk18) == 24);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::TofuMoveToFolder,
      _selected_board_objects
    ) == 96
  );
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuMoveToFolder, _board_name) == 4300);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuMoveToFolder, unk1118) == 4376);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuMoveToFolder, number_of_folders) == 4384);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuMoveToFolder, agent) == 4392);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::TofuSettings>() == 224);
  assert!(align_of::<crate::native::client::ui::agent::TofuSettings>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuSettings, is_separate) == 72);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuSettings, icon_highlight) == 196);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::TofuSettings, agent) == 208);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_achievement_members::AgentAchievementVirtualTable>() == 104
  );
  assert!(align_of::<crate::native::client::ui::agent::agent_achievement_members::AgentAchievementVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_achievement_members::AgentAchievementVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_achievement_members::AgentAchievementVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_achievement_members::AgentAchievementVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_achievement_members::AgentAchievementVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_achievement_members::AgentAchievementVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_achievement_members::AgentAchievementVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_achievement_members::AgentAchievementVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_achievement_members::AgentAchievementVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_achievement_members::AgentAchievementVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_achievement_members::AgentAchievementVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_achievement_members::AgentAchievementVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_achievement_members::AgentAchievementVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_achievement_members::AgentAchievementVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable>() == 104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_action_menu_members::AgentActionMenuVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_aether_current_members::AgentAetherCurrentVirtualTable>() == 104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_aether_current_members::AgentAetherCurrentVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aether_current_members::AgentAetherCurrentVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aether_current_members::AgentAetherCurrentVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aether_current_members::AgentAetherCurrentVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aether_current_members::AgentAetherCurrentVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aether_current_members::AgentAetherCurrentVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aether_current_members::AgentAetherCurrentVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aether_current_members::AgentAetherCurrentVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aether_current_members::AgentAetherCurrentVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aether_current_members::AgentAetherCurrentVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aether_current_members::AgentAetherCurrentVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aether_current_members::AgentAetherCurrentVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aether_current_members::AgentAetherCurrentVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aether_current_members::AgentAetherCurrentVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable, receive_event) == 0);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable, receive_event_with_result) == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable, dtor) == 16);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable, show) == 24);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable, show_from_lua) == 32);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable, hide) == 40);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable, is_agent_active) == 48);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable, update) == 56);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable, is_activatable) == 64);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable, get_addon_id) == 72);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable, on_game_event) == 80);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable, on_level_change) == 88);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable, on_class_job_change) == 96);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_alarm_members::AgentAlarmVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_alarm_members::Alarm>() == 128);
  assert!(align_of::<crate::native::client::ui::agent::agent_alarm_members::Alarm>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_alarm_members::Alarm, name) == 0);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_alarm_members::Alarm, clock_time) == 104);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_alarm_members::Alarm, index) == 108);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_alarm_members::Alarm, hour) == 109);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_alarm_members::Alarm, minute) == 110);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_alarm_members::Alarm, reminder) == 111);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_alarm_members::Alarm,
      sound_effect
    ) == 112
  );
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_alarm_members::Alarm, timestamp) == 116);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_alarm_members::Alarm, flags) == 120);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable>(
    ) == 104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_briefing_members::AgentAozContentBriefingVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_aoz_content_result_members::AgentAozContentResultVirtualTable>() ==
      104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_aoz_content_result_members::AgentAozContentResultVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_result_members::AgentAozContentResultVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_result_members::AgentAozContentResultVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_result_members::AgentAozContentResultVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_result_members::AgentAozContentResultVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_result_members::AgentAozContentResultVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_result_members::AgentAozContentResultVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_result_members::AgentAozContentResultVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_result_members::AgentAozContentResultVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_result_members::AgentAozContentResultVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_result_members::AgentAozContentResultVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_result_members::AgentAozContentResultVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_result_members::AgentAozContentResultVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_aoz_content_result_members::AgentAozContentResultVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_archive_item_members::AgentArchiveItemVirtualTable>() == 104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_archive_item_members::AgentArchiveItemVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_archive_item_members::AgentArchiveItemVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_archive_item_members::AgentArchiveItemVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_archive_item_members::AgentArchiveItemVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_archive_item_members::AgentArchiveItemVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_archive_item_members::AgentArchiveItemVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_archive_item_members::AgentArchiveItemVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_archive_item_members::AgentArchiveItemVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_archive_item_members::AgentArchiveItemVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_archive_item_members::AgentArchiveItemVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_archive_item_members::AgentArchiveItemVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_archive_item_members::AgentArchiveItemVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_archive_item_members::AgentArchiveItemVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_archive_item_members::AgentArchiveItemVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_banner_editor_members::AgentBannerEditorVirtualTable>() == 104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_banner_editor_members::AgentBannerEditorVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_members::AgentBannerEditorVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_members::AgentBannerEditorVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_members::AgentBannerEditorVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_members::AgentBannerEditorVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_members::AgentBannerEditorVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_members::AgentBannerEditorVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_members::AgentBannerEditorVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_members::AgentBannerEditorVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_members::AgentBannerEditorVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_members::AgentBannerEditorVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_members::AgentBannerEditorVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_members::AgentBannerEditorVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_members::AgentBannerEditorVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_banner_editor_state_members::CharaCardDesignCategoryEntry>() ==
      16
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_banner_editor_state_members::CharaCardDesignCategoryEntry>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::CharaCardDesignCategoryEntry,
      row
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::CharaCardDesignCategoryEntry,
      row_id
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_banner_editor_state_members::Dataset>() == 48);
  assert!(align_of::<crate::native::client::ui::agent::agent_banner_editor_state_members::Dataset>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::Dataset,
      sorted_entries
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::Dataset,
      sorted_entries_count
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::Dataset,
      max_sorted_entries_count
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::Dataset,
      unlocked_entries
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::Dataset,
      unlocked_entries_count
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::Dataset,
      max_unlocked_entries_count
    ) == 28
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::Dataset,
      unsorted_entries
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::Dataset,
      unsorted_entries_count
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::Dataset,
      dataset_index
    ) == 44
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_banner_editor_state_members::DatasetEntry>() == 24);
  assert!(align_of::<crate::native::client::ui::agent::agent_banner_editor_state_members::DatasetEntry>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::DatasetEntry,
      row
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::DatasetEntry,
      supplemental_row
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::DatasetEntry,
      row_id
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::DatasetEntry,
      sort_key
    ) == 18
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::DatasetEntry,
      banner_condition_unlock_state
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_editor_state_members::DatasetEntry,
      class_job_matches
    ) == 21
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_banner_interface_members::AgentBannerInterfaceVirtualTable>() ==
      104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_banner_interface_members::AgentBannerInterfaceVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::AgentBannerInterfaceVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::AgentBannerInterfaceVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::AgentBannerInterfaceVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::AgentBannerInterfaceVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::AgentBannerInterfaceVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::AgentBannerInterfaceVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::AgentBannerInterfaceVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::AgentBannerInterfaceVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::AgentBannerInterfaceVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::AgentBannerInterfaceVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::AgentBannerInterfaceVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::AgentBannerInterfaceVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::AgentBannerInterfaceVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_banner_interface_members::Storage>() == 16048);
  assert!(align_of::<crate::native::client::ui::agent::agent_banner_interface_members::Storage>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::Storage,
      agent
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::Storage,
      ui_module
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::Storage,
      _characters
    ) == 32
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_banner_interface_members::storage_members::CharacterData>() ==
      2000
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_banner_interface_members::storage_members::CharacterData>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::storage_members::CharacterData,
      name1
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::storage_members::CharacterData,
      name2
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::storage_members::CharacterData,
      unk_string1
    ) == 232
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::storage_members::CharacterData,
      unk_string2
    ) == 336
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::storage_members::CharacterData,
      job
    ) == 448
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::storage_members::CharacterData,
      world_id
    ) == 568
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::storage_members::CharacterData,
      unk_string3
    ) == 576
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::storage_members::CharacterData,
      chara_view
    ) == 688
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::storage_members::CharacterData,
      title
    ) == 1872
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_interface_members::storage_members::CharacterData,
      some_pointer
    ) == 1984
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_banner_mip_members::AgentBannerMIPVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_banner_mip_members::AgentBannerMIPVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_mip_members::AgentBannerMIPVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_mip_members::AgentBannerMIPVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_mip_members::AgentBannerMIPVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_mip_members::AgentBannerMIPVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_mip_members::AgentBannerMIPVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_mip_members::AgentBannerMIPVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_mip_members::AgentBannerMIPVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_mip_members::AgentBannerMIPVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_mip_members::AgentBannerMIPVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_mip_members::AgentBannerMIPVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_mip_members::AgentBannerMIPVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_mip_members::AgentBannerMIPVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_mip_members::AgentBannerMIPVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable>() == 104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_banner_preview_members::AgentBannerPreviewVirtualTable>() == 104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_banner_preview_members::AgentBannerPreviewVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_preview_members::AgentBannerPreviewVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_preview_members::AgentBannerPreviewVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_preview_members::AgentBannerPreviewVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_preview_members::AgentBannerPreviewVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_preview_members::AgentBannerPreviewVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_preview_members::AgentBannerPreviewVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_preview_members::AgentBannerPreviewVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_preview_members::AgentBannerPreviewVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_preview_members::AgentBannerPreviewVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_preview_members::AgentBannerPreviewVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_preview_members::AgentBannerPreviewVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_preview_members::AgentBannerPreviewVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_banner_preview_members::AgentBannerPreviewVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable, receive_event) == 0);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable, receive_event_with_result) == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable, dtor) == 16);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable, show) == 24);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable, show_from_lua) == 32);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable, hide) == 40);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable, is_agent_active) == 48);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable, update) == 56);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable, is_activatable) == 64);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable, get_addon_id) == 72);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable, on_game_event) == 80);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable, on_level_change) == 88);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_beginners_mansion_problem_members::AgentBeginnersMansionProblemVirtualTable, on_class_job_change) == 96);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_cabinet_members::CabinetItem>() == 16);
  assert!(align_of::<crate::native::client::ui::agent::agent_cabinet_members::CabinetItem>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_members::CabinetItem,
      row
    ) == 0
  );
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_members::CabinetItem, id) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_cabinet_withdraw_members::AgentCabinetWithdrawVirtualTable>() ==
      104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_cabinet_withdraw_members::AgentCabinetWithdrawVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_withdraw_members::AgentCabinetWithdrawVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_withdraw_members::AgentCabinetWithdrawVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_withdraw_members::AgentCabinetWithdrawVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_withdraw_members::AgentCabinetWithdrawVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_withdraw_members::AgentCabinetWithdrawVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_withdraw_members::AgentCabinetWithdrawVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_withdraw_members::AgentCabinetWithdrawVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_withdraw_members::AgentCabinetWithdrawVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_withdraw_members::AgentCabinetWithdrawVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_withdraw_members::AgentCabinetWithdrawVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_withdraw_members::AgentCabinetWithdrawVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_withdraw_members::AgentCabinetWithdrawVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_cabinet_withdraw_members::AgentCabinetWithdrawVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_cabinet_withdraw_members::CabinetWithdrawData>() == 472);
  assert!(align_of::<crate::native::client::ui::agent::agent_cabinet_withdraw_members::CabinetWithdrawData>() == 8);
  assert!(
    crate::native::client::ui::agent::agent_cabinet_withdraw_members::CabinetWithdrawData::AGENT_INTERFACE_OFFSET == 0
  );
  assert!(
    crate::native::client::ui::agent::agent_cabinet_withdraw_members::CabinetWithdrawData::VIRTUAL_TABLE_OFFSET == 0
  );
  assert!(
    crate::native::client::ui::agent::agent_cabinet_withdraw_members::CabinetWithdrawData::SEARCH_TEXT_OFFSET == 48
  );
  assert!(
    crate::native::client::ui::agent::agent_cabinet_withdraw_members::CabinetWithdrawData::CABINET_CATEGORIES_OFFSET ==
      168
  );
  assert!(
    crate::native::client::ui::agent::agent_cabinet_withdraw_members::CabinetWithdrawData::AVAILABLE_ITEMS_OFFSET ==
      192
  );
  assert!(
    crate::native::client::ui::agent::agent_cabinet_withdraw_members::CabinetWithdrawData::CURRENT_TAB_INDEX_OFFSET ==
      216
  );
  assert!(
    crate::native::client::ui::agent::agent_cabinet_withdraw_members::CabinetWithdrawData::SHEET_WAITER_OFFSET == 232
  );
  assert!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::CabinetWithdrawData::CURRENT_CATEGORY_ITEMS_OFFSET == 424);
  assert!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::CabinetWithdrawData::CURRENT_CATEGORY_SELECTED_INDEX_OFFSET == 448);
  assert!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::CabinetWithdrawData::CONTEXT_MENU_SELECTED_ITEM_ID_OFFSET == 452);
  assert!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::CabinetWithdrawData::CONTEXT_MENU_SELECTED_ITEM_CABINET_ROW_ID_OFFSET == 464);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::AvailableItemDetail>() == 16);
  assert!(align_of::<crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::AvailableItemDetail>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::AvailableItemDetail, row_from_cabinet_sheet) == 0);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::AvailableItemDetail, cabinet_row_id) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetCategoryDetail>() == 128);
  assert!(align_of::<crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetCategoryDetail>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetCategoryDetail, row_from_category_sheet) == 0);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetCategoryDetail, cabinet_category_row_id) == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetCategoryDetail, name) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable, receive_event) == 0);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable, receive_event_with_result) == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable, dtor) == 16);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable, show) == 24);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable, show_from_lua) == 32);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable, hide) == 40);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable, is_agent_active) == 48);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable, update) == 56);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable, is_activatable) == 64);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable, get_addon_id) == 72);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable, on_game_event) == 80);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable, on_level_change) == 88);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CabinetWithdrawDataVirtualTable, on_class_job_change) == 96);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CurrentCategoryItemDetail>() == 16);
  assert!(align_of::<crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CurrentCategoryItemDetail>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CurrentCategoryItemDetail, item_cache) == 0);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_cabinet_withdraw_members::cabinet_withdraw_data_members::CurrentCategoryItemDetail, cabinet_row_id) == 12);
};
