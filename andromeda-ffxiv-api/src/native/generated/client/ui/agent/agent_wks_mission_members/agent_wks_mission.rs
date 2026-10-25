// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MissionData {
  pub __pad_0: [u8; 1],
  #[doc = "source-name: SelectedJobIndex"]
  pub selected_job_index: u8,
  #[doc = "source-name: SelectedTabIndex"]
  pub selected_tab_index: u8,
  #[doc = "source-name: SelectedFilterIndex"]
  pub selected_filter_index: u8,
  #[doc = "source-name: StartStep"]
  pub start_step: u8,
  #[doc = "source-name: IsMissionLog"]
  pub is_mission_log: u8,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: SelectedMissionUnitId"]
  pub selected_mission_unit_id: u32,
  #[doc = "source-name: SelectedMissionFlags"]
  pub selected_mission_flags: crate::native::client::ui::agent::agent_wks_mission_members::MissionFlags,
  #[doc = "source-name: SelectedMissionIndex"]
  pub selected_mission_index: i32,
  #[doc = "source-name: ConfirmMissionId"]
  pub confirm_mission_id: u32,
  #[doc = "source-name: ConfirmAddonId"]
  pub confirm_addon_id: u32,
  #[doc = "source-name: MapMissionId"]
  pub map_mission_id: u32,
  #[doc = "source-name: MapPlayerPosX"]
  pub map_player_pos_x: i32,
  #[doc = "source-name: MapPlayerPosY"]
  pub map_player_pos_y: i32,
  #[doc = "source-name: SelectedMissionTitle"]
  pub selected_mission_title: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ItemLevelWarningText"]
  pub item_level_warning_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: MissionList"]
  pub mission_list:
    crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentwksmission_missionentry,
  pub __pad_2: [u8; 5],
  #[doc = "source-name: MissionLogTabIndex"]
  pub mission_log_tab_index: u8,
  pub __pad_3: [u8; 2],
  #[doc = "source-name: UpdateFlags"]
  pub update_flags: u8,
  #[doc = "source-name: ControlFlags"]
  pub control_flags: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct MissionEntry {
  #[doc = "source-name: MissionUnitId"]
  pub mission_unit_id: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  pub __pad_0: [u8; 12],
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::ui::agent::agent_wks_mission_members::MissionFlags,
  #[doc = "source-name: MissionGroup"]
  pub mission_group: u8,
  #[doc = "source-name: ClassJobIndex"]
  pub class_job_index: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MissionFlags(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionFlags {
  #[doc = "source-name: ConditionLocked"]
  pub const CONDITION_LOCKED: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionFlags {
  #[doc = "source-name: CurrentlyActive"]
  pub const CURRENTLY_ACTIVE: Self = Self(2048);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionFlags {
  #[doc = "source-name: Gold"]
  pub const GOLD: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionFlags {
  #[doc = "source-name: Locked"]
  pub const LOCKED: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionFlags {
  #[doc = "source-name: Silver"]
  pub const SILVER: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionFlags {
  #[doc = "source-name: TimeRestricted"]
  pub const TIME_RESTRICTED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionFlags {
  #[doc = "source-name: Triggered"]
  pub const TRIGGERED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionFlags {
  #[doc = "source-name: WeatherRestricted"]
  pub const WEATHER_RESTRICTED: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionFlags {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
