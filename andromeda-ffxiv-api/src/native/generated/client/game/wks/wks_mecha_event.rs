// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WKSMechaEvent {
    #[doc = "source-name: StageHandler1"]
    pub stage_handler1: crate::native::client::game::wks::WKSMechaEventStageHandlerBase,
    #[doc = "source-name: StageHandler2"]
    pub stage_handler2: crate::native::client::game::wks::WKSMechaEventStageHandlerBase,
    #[doc = "source-name: StageHandler3"]
    pub stage_handler3: crate::native::client::game::wks::WKSMechaEventStageHandlerBase,
    #[doc = "source-name: StageHandler4"]
    pub stage_handler4: crate::native::client::game::wks::WKSMechaEventStageHandlerBase,
    #[doc = "source-name: StageHandler5"]
    pub stage_handler5: crate::native::client::game::wks::WKSMechaEventStageHandlerBase,
    #[doc = "source-name: StageHandler6"]
    pub stage_handler6: crate::native::client::game::wks::WKSMechaEventStageHandlerBase,
    #[doc = "source-name: StageHandler7"]
    pub stage_handler7: crate::native::client::game::wks::WKSMechaEventStageHandlerBase,
    pub __pad_0: [u8; 25168],
    #[doc = "source-name: MapMarkerPtrs"]
    pub map_marker_ptrs: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_wks_wksmechaeventmapmarker,
    #[doc = "source-name: _mapMarkers"]
    pub _map_markers: [crate::native::client::game::wks::WKSMechaEventMapMarker; 40],
    pub __pad_1: [u8; 40],
    #[doc = "source-name: YesNoAddonId"]
    pub yes_no_addon_id: u32,
    #[doc = "source-name: YesNoShown"]
    pub yes_no_shown: u32,
    #[doc = "source-name: CurrentStateHandler"]
    pub current_state_handler: *mut crate::native::client::game::wks::WKSMechaEventStageHandlerBase,
    #[doc = "source-name: WKSMechaEventDataRowPtr"]
    pub wks_mecha_event_data_row_ptr: isize,
    #[doc = "source-name: WKSMechaEventDataRowId"]
    pub wks_mecha_event_data_row_id: u32,
    #[doc = "source-name: Flags"]
    pub flags: crate::native::client::game::wks::WKSMechaEventFlag,
    #[doc = "source-name: EventStartTimestamp"]
    pub event_start_timestamp: i32,
    #[doc = "source-name: EventEndTimestamp"]
    pub event_end_timestamp: i32,
    #[doc = "source-name: PilotRegistrationStartTimestamp"]
    pub pilot_registration_start_timestamp: i32,
    #[doc = "source-name: PilotRegistrationEndTimestamp"]
    pub pilot_registration_end_timestamp: i32,
    #[doc = "source-name: TeleportStartTimestamp"]
    pub teleport_start_timestamp: i32,
    pub __pad_2: [u8; 16],
    #[doc = "source-name: EventProgress"]
    pub event_progress: i32,
    #[doc = "source-name: EventProgressMax"]
    pub event_progress_max: i32,
    #[doc = "source-name: Contribution"]
    pub contribution: i32,
    pub __pad_3: [u8; 4],
    #[doc = "source-name: PersonalProgress"]
    pub personal_progress: i32,
    #[doc = "source-name: PersonalProgressMax"]
    pub personal_progress_max: i32,
    #[doc = "source-name: EnabledAutoTargeting"]
    pub enabled_auto_targeting: u8,
    pub __tail: [u8; 35],
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WKSMechaEventFlag(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSMechaEventFlag {
  #[doc = "source-name: GroundSupportTeleportOpen"]
  pub const GROUND_SUPPORT_TELEPORT_OPEN: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSMechaEventFlag {
  #[doc = "source-name: IsEventActive"]
  pub const IS_EVENT_ACTIVE: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSMechaEventFlag {
  #[doc = "source-name: IsParticipating"]
  pub const IS_PARTICIPATING: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSMechaEventFlag {
  #[doc = "source-name: PilotRegistrationOpen"]
  pub const PILOT_REGISTRATION_OPEN: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSMechaEventFlag {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
