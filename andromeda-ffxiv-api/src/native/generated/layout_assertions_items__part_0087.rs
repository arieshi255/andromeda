use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_tryon_members::TryonCharaView>() == 808);
  assert!(align_of::<crate::native::client::ui::agent::agent_tryon_members::TryonCharaView>() == 8);
  assert!(crate::native::client::ui::agent::agent_tryon_members::TryonCharaView::CHARA_VIEW_OFFSET == 0);
  assert!(crate::native::client::ui::agent::agent_tryon_members::TryonCharaView::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::ui::agent::agent_tryon_members::TryonCharaView::DO_UPDATE_OFFSET == 792);
  assert!(crate::native::client::ui::agent::agent_tryon_members::TryonCharaView::HIDE_OTHER_EQUIPMENT_OFFSET == 793);
  assert!(crate::native::client::ui::agent::agent_tryon_members::TryonCharaView::HEADGEAR_HIDDEN_OFFSET == 794);
  assert!(crate::native::client::ui::agent::agent_tryon_members::TryonCharaView::HIDE_VISOR_OFFSET == 794);
  assert!(crate::native::client::ui::agent::agent_tryon_members::TryonCharaView::HIDE_WEAPON_OFFSET == 795);
  assert!(crate::native::client::ui::agent::agent_tryon_members::TryonCharaView::WEAPON_HIDDEN_OFFSET == 795);
  assert!(crate::native::client::ui::agent::agent_tryon_members::TryonCharaView::CLOSE_VISOR_OFFSET == 796);
  assert!(crate::native::client::ui::agent::agent_tryon_members::TryonCharaView::VISOR_CLOSED_OFFSET == 796);
  assert!(crate::native::client::ui::agent::agent_tryon_members::TryonCharaView::HIDE_VIERA_EARS_OFFSET == 797);
  assert!(crate::native::client::ui::agent::agent_tryon_members::TryonCharaView::VIERA_EARS_HIDDEN_OFFSET == 797);
  assert!(crate::native::client::ui::agent::agent_tryon_members::TryonCharaView::DRAW_WEAPON_OFFSET == 798);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::client::ui::agent::agent_tryon_members::tryon_chara_view_members::TryonCharaViewVirtualTable
    >() ==
      88
  );
  assert!(
    align_of::<
      crate::native::client::ui::agent::agent_tryon_members::tryon_chara_view_members::TryonCharaViewVirtualTable
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_tryon_members::tryon_chara_view_members::TryonCharaViewVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_tryon_members::tryon_chara_view_members::TryonCharaViewVirtualTable,
      initialize
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_tryon_members::tryon_chara_view_members::TryonCharaViewVirtualTable,
      release
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_tryon_members::tryon_chara_view_members::TryonCharaViewVirtualTable,
      reset_positions
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_tryon_members::tryon_chara_view_members::TryonCharaViewVirtualTable,
      set_camera_distance
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_tryon_members::tryon_chara_view_members::TryonCharaViewVirtualTable,
      set_camera_yaw_and_pitch
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_tryon_members::tryon_chara_view_members::TryonCharaViewVirtualTable,
      set_camera_x_and_y
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_tryon_members::tryon_chara_view_members::TryonCharaViewVirtualTable,
      on_ready
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_tryon_members::tryon_chara_view_members::TryonCharaViewVirtualTable,
      update
    ) == 80
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_vvd_finder_members::AgentVVDFinderVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_vvd_finder_members::AgentVVDFinderVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_vvd_finder_members::AgentVVDFinderVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_vvd_finder_members::AgentVVDFinderVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_vvd_finder_members::AgentVVDFinderVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_vvd_finder_members::AgentVVDFinderVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_vvd_finder_members::AgentVVDFinderVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_vvd_finder_members::AgentVVDFinderVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_vvd_finder_members::AgentVVDFinderVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_vvd_finder_members::AgentVVDFinderVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_vvd_finder_members::AgentVVDFinderVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_vvd_finder_members::AgentVVDFinderVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_vvd_finder_members::AgentVVDFinderVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_vvd_finder_members::AgentVVDFinderVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_vvd_finder_members::AgentVVDFinderVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_vvd_finder_members::VVDFinderData>() == 16920);
  assert!(align_of::<crate::native::client::ui::agent::agent_vvd_finder_members::VVDFinderData>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_vvd_finder_members::VVDFinderData,
      interface_sub
    ) == 8912
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable>() == 104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_weekly_bingo_members::AgentWeeklyBingoVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_wks_announce_members::AgentWKSAnnounceVirtualTable>() == 104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_wks_announce_members::AgentWKSAnnounceVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AgentWKSAnnounceVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AgentWKSAnnounceVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AgentWKSAnnounceVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AgentWKSAnnounceVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AgentWKSAnnounceVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AgentWKSAnnounceVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AgentWKSAnnounceVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AgentWKSAnnounceVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AgentWKSAnnounceVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AgentWKSAnnounceVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AgentWKSAnnounceVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AgentWKSAnnounceVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AgentWKSAnnounceVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_wks_announce_members::AnnounceData>() == 168);
  assert!(align_of::<crate::native::client::ui::agent::agent_wks_announce_members::AnnounceData>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AnnounceData,
      emergency_info_row_id
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AnnounceData,
      emergency_info_sub_row_id
    ) == 5
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AnnounceData,
      _emergency_progress
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AnnounceData,
      formatted_string
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AnnounceData,
      _emergency_progress_required
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AnnounceData,
      unk_float88
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AnnounceData,
      end_time
    ) == 140
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AnnounceData,
      class_job_type_flags
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AnnounceData,
      state_progress
    ) == 148
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AnnounceData,
      unk98
    ) == 152
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AnnounceData,
      dev_grade
    ) == 156
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AnnounceData,
      state
    ) == 160
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AnnounceData,
      addon_state
    ) == 161
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_announce_members::AnnounceData,
      has_update
    ) == 162
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_wks_hud_members::AgentWKSHudVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_wks_hud_members::AgentWKSHudVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::AgentWKSHudVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::AgentWKSHudVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::AgentWKSHudVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::AgentWKSHudVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::AgentWKSHudVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::AgentWKSHudVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::AgentWKSHudVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::AgentWKSHudVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::AgentWKSHudVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::AgentWKSHudVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::AgentWKSHudVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::AgentWKSHudVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::AgentWKSHudVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_wks_hud_members::HudInfo>() == 1944);
  assert!(align_of::<crate::native::client::ui::agent::agent_wks_hud_members::HudInfo>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::agent_wks_hud_members::HudInfo, state) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::HudInfo,
      cosmo_credits
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::HudInfo,
      cosmo_credits_max
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::HudInfo,
      cosmo_credits_icon
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::HudInfo,
      zone_credits
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::HudInfo,
      zone_credits_max
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::HudInfo,
      zone_credits_item_id
    ) == 28
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::HudInfo,
      zone_credits_icon
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::HudInfo,
      cosmo_credits_text
    ) == 1384
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_hud_members::HudInfo,
      zone_credits_text
    ) == 1488
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::AgentWKSMissionInfomationVirtualTable
    >() ==
      104
  );
  assert!(
    align_of::<
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::AgentWKSMissionInfomationVirtualTable
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::AgentWKSMissionInfomationVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::AgentWKSMissionInfomationVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::AgentWKSMissionInfomationVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::AgentWKSMissionInfomationVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::AgentWKSMissionInfomationVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::AgentWKSMissionInfomationVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::AgentWKSMissionInfomationVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::AgentWKSMissionInfomationVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::AgentWKSMissionInfomationVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::AgentWKSMissionInfomationVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::AgentWKSMissionInfomationVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::AgentWKSMissionInfomationVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::AgentWKSMissionInfomationVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_wks_mission_infomation_members::MissionInfo>() == 24);
  assert!(align_of::<crate::native::client::ui::agent::agent_wks_mission_infomation_members::MissionInfo>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::MissionInfo,
      server_time
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::MissionInfo,
      addon_id
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::MissionInfo,
      current_mission_unit_id
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::MissionInfo,
      state
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_infomation_members::MissionInfo,
      flags
    ) == 20
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_wks_mission_members::AgentWKSMissionVirtualTable>() == 104);
  assert!(align_of::<crate::native::client::ui::agent::agent_wks_mission_members::AgentWKSMissionVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::AgentWKSMissionVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::AgentWKSMissionVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::AgentWKSMissionVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::AgentWKSMissionVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::AgentWKSMissionVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::AgentWKSMissionVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::AgentWKSMissionVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::AgentWKSMissionVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::AgentWKSMissionVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::AgentWKSMissionVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::AgentWKSMissionVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::AgentWKSMissionVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::AgentWKSMissionVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_wks_mission_members::MissionData>() == 288);
  assert!(align_of::<crate::native::client::ui::agent::agent_wks_mission_members::MissionData>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      selected_job_index
    ) == 1
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      selected_tab_index
    ) == 2
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      selected_filter_index
    ) == 3
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      start_step
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      is_mission_log
    ) == 5
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      selected_mission_unit_id
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      selected_mission_flags
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      selected_mission_index
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      confirm_mission_id
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      confirm_addon_id
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      map_mission_id
    ) == 28
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      map_player_pos_x
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      map_player_pos_y
    ) == 36
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      selected_mission_title
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      item_level_warning_text
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      mission_list
    ) == 248
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      mission_log_tab_index
    ) == 277
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      update_flags
    ) == 280
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionData,
      control_flags
    ) == 281
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_wks_mission_members::MissionEntry>() == 32);
  assert!(align_of::<crate::native::client::ui::agent::agent_wks_mission_members::MissionEntry>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionEntry,
      mission_unit_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionEntry,
      icon_id
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionEntry,
      flags
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionEntry,
      mission_group
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_wks_mission_members::MissionEntry,
      class_job_index
    ) == 25
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable>() == 104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable>(
    ) == 104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_xbm_monster_notebook_members::NotebookEntry>() == 8);
  assert!(align_of::<crate::native::client::ui::agent::agent_xbm_monster_notebook_members::NotebookEntry>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_monster_notebook_members::NotebookEntry,
      pet_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_monster_notebook_members::NotebookEntry,
      sort_key
    ) == 4
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable>() == 104
  );
  assert!(
    align_of::<crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_xbm_pet_party_members::ParamGrowValues>() == 28);
  assert!(align_of::<crate::native::client::ui::agent::agent_xbm_pet_party_members::ParamGrowValues>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::ParamGrowValues,
      param_grow_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::ParamGrowValues,
      rank
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::ParamGrowValues,
      strength
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::ParamGrowValues,
      physical_resistance
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::ParamGrowValues,
      constitution
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::ParamGrowValues,
      intelligence
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::ParamGrowValues,
      magical_resistance
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_xbm_pet_party_members::PartyEntry>() == 8);
  assert!(align_of::<crate::native::client::ui::agent::agent_xbm_pet_party_members::PartyEntry>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::PartyEntry,
      pet_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_pet_party_members::PartyEntry,
      sort_key
    ) == 4
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::AgentXBMStageDetailListVirtualTable>(
    ) == 104
  );
  assert!(
    align_of::<
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::AgentXBMStageDetailListVirtualTable
    >() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::AgentXBMStageDetailListVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::AgentXBMStageDetailListVirtualTable,
      receive_event_with_result
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::AgentXBMStageDetailListVirtualTable,
      dtor
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::AgentXBMStageDetailListVirtualTable,
      show
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::AgentXBMStageDetailListVirtualTable,
      show_from_lua
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::AgentXBMStageDetailListVirtualTable,
      hide
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::AgentXBMStageDetailListVirtualTable,
      is_agent_active
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::AgentXBMStageDetailListVirtualTable,
      update
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::AgentXBMStageDetailListVirtualTable,
      is_activatable
    ) == 64
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::AgentXBMStageDetailListVirtualTable,
      get_addon_id
    ) == 72
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::AgentXBMStageDetailListVirtualTable,
      on_game_event
    ) == 80
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::AgentXBMStageDetailListVirtualTable,
      on_level_change
    ) == 88
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::AgentXBMStageDetailListVirtualTable,
      on_class_job_change
    ) == 96
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry>() == 160);
  assert!(align_of::<crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry,
      entry_type
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry,
      stage_event_id
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry,
      event_type
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry,
      stage_event_type
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry,
      name
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry,
      icon
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry,
      battle_detail_id
    ) == 124
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry,
      battle_detail_index
    ) == 128
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry,
      element_id
    ) == 132
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry,
      strength
    ) == 136
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry,
      physical_resistance
    ) == 140
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry,
      constitution
    ) == 144
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry,
      intelligence
    ) == 148
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry,
      magical_resistance
    ) == 152
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::agent_xbm_stage_detail_list_members::StageDetailEntry,
      resist_id
    ) == 156
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::hud_status_members::DisplayStatus>() == 12);
  assert!(align_of::<crate::native::client::ui::agent::hud_status_members::DisplayStatus>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::hud_status_members::DisplayStatus,
      icon_id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::hud_status_members::DisplayStatus,
      remaining_time
    ) == 4
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::hud_status_members::DisplayStatus,
      unk_status_flag
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::hud_status_members::DisplayStatus,
      is_updated
    ) == 9
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::hud_status_members::DisplayStatus,
      is_processed_once
    ) == 10
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::hud_status_members::Status>() == 16);
  assert!(align_of::<crate::native::client::ui::agent::hud_status_members::Status>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::hud_status_members::Status, status_id) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::hud_status_members::Status,
      remaining_time
    ) == 4
  );
  assert!(core::mem::offset_of!(crate::native::client::ui::agent::hud_status_members::Status, param) == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::hud_status_members::Status,
      party_list_priority
    ) == 10
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::hud_status_members::Status,
      can_increase_rewards
    ) == 11
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::hud_status_members::Status,
      is_own_status
    ) == 12
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::hud_status_members::Status,
      status_index
    ) == 13
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::item_catalog_context_event_members::ItemCatalogContextEventVirtualTable>(
    ) == 16
  );
  assert!(
    align_of::<crate::native::client::ui::agent::item_catalog_context_event_members::ItemCatalogContextEventVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::item_catalog_context_event_members::ItemCatalogContextEventVirtualTable,
      receive_event
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::item_catalog_context_event_members::ItemCatalogContextEventVirtualTable,
      receive_event_with_result
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::agent::lobby_ui_client_members::LobbyUIClientVirtualTable>() == 40);
  assert!(align_of::<crate::native::client::ui::agent::lobby_ui_client_members::LobbyUIClientVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::lobby_ui_client_members::LobbyUIClientVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::lobby_ui_client_members::LobbyUIClientVirtualTable,
      report_error
    ) == 32
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::ui::agent::recipe_search_context_members::RecipeSearchContextVirtualTable>() == 24
  );
  assert!(
    align_of::<crate::native::client::ui::agent::recipe_search_context_members::RecipeSearchContextVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::recipe_search_context_members::RecipeSearchContextVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::recipe_search_context_members::RecipeSearchContextVirtualTable,
      get_is_complete
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::agent::recipe_search_context_members::RecipeSearchContextVirtualTable,
      iterate
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::ActionBarNumberArray>() == 22256);
  assert!(align_of::<crate::native::client::ui::arrays::ActionBarNumberArray>() == 4);
  assert!(crate::native::client::ui::arrays::ActionBarNumberArray::HOT_BAR_LOCKED_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::ActionBarNumberArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::ActionBarNumberArray::_BARS_OFFSET == 60);
  assert!(crate::native::client::ui::arrays::ActionBarNumberArray::PULSE_DOT_FOR_BAR_OFFSET == 21892);
  assert!(crate::native::client::ui::arrays::ActionBarNumberArray::PULSE_DOT_FOR_SLOT_OFFSET == 21896);
  assert!(crate::native::client::ui::arrays::ActionBarNumberArray::DISPLAY_PET_BAR_OFFSET == 21928);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::AllianceListNumberArray>() == 1184);
  assert!(align_of::<crate::native::client::ui::arrays::AllianceListNumberArray>() == 4);
  assert!(crate::native::client::ui::arrays::AllianceListNumberArray::MEMBER_COUNT_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::AllianceListNumberArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::AllianceListNumberArray::PARTY_COUNT_OFFSET == 12);
  assert!(crate::native::client::ui::arrays::AllianceListNumberArray::_GROUPS_OFFSET == 16);
  assert!(crate::native::client::ui::arrays::AllianceListNumberArray::TARGETED_ENTITY_ID_OFFSET == 1176);
  assert!(crate::native::client::ui::arrays::AllianceListNumberArray::SOFT_TARGET_ENTITY_ID_OFFSET == 1180);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::AllianceListStringArray>() == 360);
  assert!(align_of::<crate::native::client::ui::arrays::AllianceListStringArray>() == 1);
  assert!(crate::native::client::ui::arrays::AllianceListStringArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::AllianceListStringArray::_GROUPS_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::AreaMapNumberArray>() == 24);
  assert!(align_of::<crate::native::client::ui::arrays::AreaMapNumberArray>() == 4);
  assert!(crate::native::client::ui::arrays::AreaMapNumberArray::X_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::AreaMapNumberArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::AreaMapNumberArray::Y_OFFSET == 4);
  assert!(crate::native::client::ui::arrays::AreaMapNumberArray::PLAYER_ROTATION_OFFSET == 8);
  assert!(crate::native::client::ui::arrays::AreaMapNumberArray::CONE_ROTATION_OFFSET == 12);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::BlackListNumberArray>() == 32);
  assert!(align_of::<crate::native::client::ui::arrays::BlackListNumberArray>() == 4);
  assert!(crate::native::client::ui::arrays::BlackListNumberArray::BLACK_LIST_COUNT_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::BlackListNumberArray::_DATA_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::BlackListStringArray>() == 4800);
  assert!(align_of::<crate::native::client::ui::arrays::BlackListStringArray>() == 1);
  assert!(crate::native::client::ui::arrays::BlackListStringArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::BlackListStringArray::_PLAYER_NAMES_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::BlackListStringArray::_HOMEWORLDS_OFFSET == 1600);
  assert!(crate::native::client::ui::arrays::BlackListStringArray::_NOTES_OFFSET == 3200);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::BuddyNumberArray>() == 40);
  assert!(align_of::<crate::native::client::ui::arrays::BuddyNumberArray>() == 4);
  assert!(crate::native::client::ui::arrays::BuddyNumberArray::CURRENT_EXP_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::BuddyNumberArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::BuddyNumberArray::MAX_EXP_OFFSET == 4);
  assert!(crate::native::client::ui::arrays::BuddyNumberArray::CURRENT_HP_OFFSET == 8);
  assert!(crate::native::client::ui::arrays::BuddyNumberArray::MAX_HP_OFFSET == 12);
  assert!(crate::native::client::ui::arrays::BuddyNumberArray::REMANING_SUMMON_TIME_OFFSET == 16);
  assert!(crate::native::client::ui::arrays::BuddyNumberArray::MAX_SUMMON_TIME_OFFSET == 20);
  assert!(crate::native::client::ui::arrays::BuddyNumberArray::AVAILABLE_COMBAT_POINTS_OFFSET == 24);
  assert!(crate::native::client::ui::arrays::BuddyNumberArray::BUDDY_RANK_OFFSET == 32);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::BuddyStringArray>() == 64);
  assert!(align_of::<crate::native::client::ui::arrays::BuddyStringArray>() == 8);
  assert!(crate::native::client::ui::arrays::BuddyStringArray::BUDDY_NAME_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::BuddyStringArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::BuddyStringArray::CURRENT_HP_OFFSET == 16);
  assert!(crate::native::client::ui::arrays::BuddyStringArray::MAX_HP_OFFSET == 24);
  assert!(crate::native::client::ui::arrays::BuddyStringArray::REMANING_SUMMON_TIME_OFFSET == 32);
  assert!(crate::native::client::ui::arrays::BuddyStringArray::MAX_SUMMON_TIME_OFFSET == 40);
  assert!(crate::native::client::ui::arrays::BuddyStringArray::AVAILABLE_COMBAT_POINTS_OFFSET == 48);
  assert!(crate::native::client::ui::arrays::BuddyStringArray::EXP_OFFSET == 56);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::CastBarEnemyNumberArray>() == 168);
  assert!(align_of::<crate::native::client::ui::arrays::CastBarEnemyNumberArray>() == 4);
  assert!(crate::native::client::ui::arrays::CastBarEnemyNumberArray::ACTIVE_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::CastBarEnemyNumberArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::CastBarEnemyNumberArray::CAST_BAR_COUNT_OFFSET == 4);
  assert!(crate::native::client::ui::arrays::CastBarEnemyNumberArray::_CAST_BAR_DATA_OFFSET == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::CastBarEnemyStringArray>() == 80);
  assert!(align_of::<crate::native::client::ui::arrays::CastBarEnemyStringArray>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::client::ui::arrays::CastBarEnemyStringArray,
      _cast_bar_strings
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::CastBarNumberArray>() == 28);
  assert!(align_of::<crate::native::client::ui::arrays::CastBarNumberArray>() == 4);
  assert!(crate::native::client::ui::arrays::CastBarNumberArray::CAST_ICON_ID_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::CastBarNumberArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::CastBarNumberArray::CAST_TIME_OFFSET == 8);
  assert!(crate::native::client::ui::arrays::CastBarNumberArray::TOTAL_CAST_TIME_OFFSET == 12);
  assert!(crate::native::client::ui::arrays::CastBarNumberArray::COMPLETION_PERCENTAGE_OFFSET == 16);
  assert!(crate::native::client::ui::arrays::CastBarNumberArray::INTERUPTED_OFFSET == 20);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::CastBarStringArray>() == 8);
  assert!(align_of::<crate::native::client::ui::arrays::CastBarStringArray>() == 8);
  assert!(crate::native::client::ui::arrays::CastBarStringArray::CAST_NAME_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::CastBarStringArray::_DATA_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::ChatLog2NumberArray>() == 8000);
  assert!(align_of::<crate::native::client::ui::arrays::ChatLog2NumberArray>() == 1);
  assert!(crate::native::client::ui::arrays::ChatLog2NumberArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::ChatLog2NumberArray::_TAB1_MESSAGES_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::ChatLog2NumberArray::_TAB2_MESSAGES_OFFSET == 2000);
  assert!(crate::native::client::ui::arrays::ChatLog2NumberArray::_TAB3_MESSAGES_OFFSET == 4000);
  assert!(crate::native::client::ui::arrays::ChatLog2NumberArray::_TAB4_MESSAGES_OFFSET == 6000);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::ChatLogNumberArray>() == 136);
  assert!(align_of::<crate::native::client::ui::arrays::ChatLogNumberArray>() == 4);
  assert!(crate::native::client::ui::arrays::ChatLogNumberArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::ChatLogNumberArray::TAB1_OFFSET == 20);
  assert!(crate::native::client::ui::arrays::ChatLogNumberArray::TAB2_OFFSET == 48);
  assert!(crate::native::client::ui::arrays::ChatLogNumberArray::TAB3_OFFSET == 76);
  assert!(crate::native::client::ui::arrays::ChatLogNumberArray::TAB4_OFFSET == 104);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::ChatLogStringArray>() == 72);
  assert!(align_of::<crate::native::client::ui::arrays::ChatLogStringArray>() == 8);
  assert!(crate::native::client::ui::arrays::ChatLogStringArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::ChatLogStringArray::TAB1_VISIBLE_CHAT_TEXT_OFFSET == 8);
  assert!(crate::native::client::ui::arrays::ChatLogStringArray::TAB2_VISIBLE_CHAT_TEXT_OFFSET == 24);
  assert!(crate::native::client::ui::arrays::ChatLogStringArray::TAB3_VISIBLE_CHAT_TEXT_OFFSET == 40);
  assert!(crate::native::client::ui::arrays::ChatLogStringArray::TAB4_VISIBLE_CHAT_TEXT_OFFSET == 56);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::ConfigSystemNumberArray>() == 100);
  assert!(align_of::<crate::native::client::ui::arrays::ConfigSystemNumberArray>() == 4);
  assert!(crate::native::client::ui::arrays::ConfigSystemNumberArray::FPS_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::ConfigSystemNumberArray::_DATA_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::ConfigSystemStringArray>() == 16);
  assert!(align_of::<crate::native::client::ui::arrays::ConfigSystemStringArray>() == 8);
  assert!(crate::native::client::ui::arrays::ConfigSystemStringArray::FPS_TEXT_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::ConfigSystemStringArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::ConfigSystemStringArray::IMMERSIVE_GAMEPACK_WARNING_LABEL_OFFSET == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::CrossWorldLinkShellStringArray>() == 1032);
  assert!(align_of::<crate::native::client::ui::arrays::CrossWorldLinkShellStringArray>() == 8);
  assert!(crate::native::client::ui::arrays::CrossWorldLinkShellStringArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::CrossWorldLinkShellStringArray::_MEMBERS_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::CrossWorldLinkShellStringArray::MEMBER_COUNT_TEXT_OFFSET == 1024);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::EnemyListNumberArray>() == 212);
  assert!(align_of::<crate::native::client::ui::arrays::EnemyListNumberArray>() == 4);
  assert!(crate::native::client::ui::arrays::EnemyListNumberArray::UNK0_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::EnemyListNumberArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::EnemyListNumberArray::ENEMY_COUNT_OFFSET == 4);
  assert!(crate::native::client::ui::arrays::EnemyListNumberArray::TARGET_ENTITY_ID_OFFSET == 8);
  assert!(crate::native::client::ui::arrays::EnemyListNumberArray::UNK_ENTITY_ID_OFFSET == 12);
  assert!(crate::native::client::ui::arrays::EnemyListNumberArray::UNK4_OFFSET == 16);
  assert!(crate::native::client::ui::arrays::EnemyListNumberArray::_ENEMIES_OFFSET == 20);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::EnemyListStringArray>() == 128);
  assert!(align_of::<crate::native::client::ui::arrays::EnemyListStringArray>() == 1);
  assert!(crate::native::client::ui::arrays::EnemyListStringArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::EnemyListStringArray::_MEMBERS_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::FreeCompanyMemberNumberArray>() == 11224);
  assert!(align_of::<crate::native::client::ui::arrays::FreeCompanyMemberNumberArray>() == 1);
  assert!(crate::native::client::ui::arrays::FreeCompanyMemberNumberArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::FreeCompanyMemberNumberArray::_FREE_COMPANY_MEMBERS_OFFSET == 0);
  assert!(
    crate::native::client::ui::arrays::FreeCompanyMemberNumberArray::_FREE_COMPANY_MEMBER_MEMO_SORT_INDEXES_OFFSET ==
      10424
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::FreeCompanyMemberStringArray>() == 11208);
  assert!(align_of::<crate::native::client::ui::arrays::FreeCompanyMemberStringArray>() == 8);
  assert!(crate::native::client::ui::arrays::FreeCompanyMemberStringArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::FreeCompanyMemberStringArray::_MEMBERS_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::FreeCompanyMemberStringArray::YOUR_MEMO_OFFSET == 8000);
  assert!(crate::native::client::ui::arrays::FreeCompanyMemberStringArray::_MEMOS_OFFSET == 8008);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::FriendListNumberArray>() == 9616);
  assert!(align_of::<crate::native::client::ui::arrays::FriendListNumberArray>() == 4);
  assert!(crate::native::client::ui::arrays::FriendListNumberArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::FriendListNumberArray::_FRIENDS_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::FriendListNumberArray::TOTAL_FRIEND_COUNT_OFFSET == 9600);
  assert!(crate::native::client::ui::arrays::FriendListNumberArray::FRIEND_COUNT_IN_GROUP_OFFSET == 9604);
  assert!(crate::native::client::ui::arrays::FriendListNumberArray::UNK_BOOL2403_OFFSET == 9612);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::FriendListStringArray>() == 8016);
  assert!(align_of::<crate::native::client::ui::arrays::FriendListStringArray>() == 8);
  assert!(crate::native::client::ui::arrays::FriendListStringArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::FriendListStringArray::_FRIENDS_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::FriendListStringArray::FRIENDS_WITH_MARK_FOUND_TEXT_OFFSET == 8000);
  assert!(crate::native::client::ui::arrays::FriendListStringArray::FRIENDS_IN_GROUP_TEXT_OFFSET == 8008);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::GearSetListStringArray>() == 888);
  assert!(align_of::<crate::native::client::ui::arrays::GearSetListStringArray>() == 8);
  assert!(crate::native::client::ui::arrays::GearSetListStringArray::COUNT_TEXT_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::GearSetListStringArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::GearSetListStringArray::_WARNING_TEXTS_OFFSET == 8);
  assert!(crate::native::client::ui::arrays::GearSetListStringArray::_GEAR_SET_NAMES_OFFSET == 88);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::ui::arrays::Hud2NumberArray>() == 768);
  assert!(align_of::<crate::native::client::ui::arrays::Hud2NumberArray>() == 4);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::TARGET_INFO_UI_COMBINED_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::_DATA_OFFSET == 0);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::TARGET_COUNT_OFFSET == 4);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::TARGET_OBJECT_KIND_OFFSET == 8);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::TARGET_CURRENT_HEALTH_OFFSET == 12);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::TARGET_STATUS_COUNT_OFFSET == 16);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::_TARGET_STATUS_ICON_IDS_OFFSET == 20);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::_TARGET_STATUS_DISPELLABLE_OFFSET == 140);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::TARGET_BAR_FILL_COLOR_OFFSET == 260);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::TARGET_BAR_BACKDROP_COLOR_OFFSET == 264);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::UNK_FLAG1_OFFSET == 268);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::TARGET_CAST_PERCENT_OFFSET == 276);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::TARGET_HAS_TARGET_OFFSET == 288);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::TARGET_OF_TARGET_COUNT_OFFSET == 296);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::UNK_FLAG2_OFFSET == 304);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::TARGET_OF_TARGET_ENTITY_ID_OFFSET == 308);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::TARGET_OF_TARGET_BAR_FILL_COLOR_OFFSET == 312);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::TARGET_OF_TARGET_BAR_BACKDROP_COLOR_OFFSET == 316);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::FOCUS_TARGET_COUNT_OFFSET == 320);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::FOCUS_TARGET_LEVEL_OFFSET == 324);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::FOCUS_TARGET_MAX_HEALTH_OFFSET == 336);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::FOCUS_TARGET_CURRENT_HEALTH_OFFSET == 340);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::FOCUS_TARGET_BAR_FILL_COLOR_OFFSET == 344);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::FOCUS_TARGET_BAR_BACKDROP_COLOR_OFFSET == 348);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::FOCUS_TARGET_CAST_PERCENT_OFFSET == 352);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::FOCUS_TARGET_STATUS_COUNT_OFFSET == 364);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::_FOCUS_TARGET_STATUS_ICON_IDS_OFFSET == 368);
  assert!(crate::native::client::ui::arrays::Hud2NumberArray::_FOCUS_TARGET_STATUS_DISPELLABLE_OFFSET == 388);
};
