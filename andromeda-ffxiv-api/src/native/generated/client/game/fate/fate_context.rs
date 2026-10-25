// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FateContext {
  pub __storage: [u8; 10704]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: ArrayEventHandler"]
  pub const ARRAY_EVENT_HANDLER_OFFSET: usize = 2048;
  #[doc = "source-name: ArrayEventHandler"]
  pub unsafe fn array_event_handler(&self) -> crate::native::client::game::event::EventId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARRAY_EVENT_HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: ArrayEventHandler"]
  pub unsafe fn set_array_event_handler(&mut self, value: crate::native::client::game::event::EventId) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ARRAY_EVENT_HANDLER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Description"]
  pub const DESCRIPTION_OFFSET: usize = 296;
  #[doc = "source-name: Description"]
  pub unsafe fn description(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DESCRIPTION_OFFSET).cast())
  }
  #[doc = "source-name: Description"]
  pub unsafe fn set_description(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DESCRIPTION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Duration"]
  pub const DURATION_OFFSET: usize = 40;
  #[doc = "source-name: Duration"]
  pub unsafe fn duration(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DURATION_OFFSET).cast())
  }
  #[doc = "source-name: Duration"]
  pub unsafe fn set_duration(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DURATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: EurekaFate"]
  pub const EUREKA_FATE_OFFSET: usize = 26;
  #[doc = "source-name: EurekaFate"]
  pub unsafe fn eureka_fate(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EUREKA_FATE_OFFSET).cast())
  }
  #[doc = "source-name: EurekaFate"]
  pub unsafe fn set_eureka_fate(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EUREKA_FATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: EventItem"]
  pub const EVENT_ITEM_OFFSET: usize = 2016;
  #[doc = "source-name: EventItem"]
  pub unsafe fn event_item(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: EventItem"]
  pub unsafe fn set_event_item(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EVENT_ITEM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: EventRange"]
  pub const EVENT_RANGE_OFFSET: usize = 2020;
  #[doc = "source-name: EventRange"]
  pub unsafe fn event_range(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_RANGE_OFFSET).cast())
  }
  #[doc = "source-name: EventRange"]
  pub unsafe fn set_event_range(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EVENT_RANGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: FATEChain"]
  pub const FATE_CHAIN_OFFSET: usize = 2054;
  #[doc = "source-name: FATEChain"]
  pub unsafe fn fate_chain(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FATE_CHAIN_OFFSET).cast())
  }
  #[doc = "source-name: FATEChain"]
  pub unsafe fn set_fate_chain(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FATE_CHAIN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: FateId"]
  pub const FATE_ID_OFFSET: usize = 24;
  #[doc = "source-name: FateId"]
  pub unsafe fn fate_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FATE_ID_OFFSET).cast())
  }
  #[doc = "source-name: FateId"]
  pub unsafe fn set_fate_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FATE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: FateMode"]
  pub const FATE_MODE_OFFSET: usize = 26;
  #[doc = "source-name: FateMode"]
  pub unsafe fn fate_mode(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FATE_MODE_OFFSET).cast())
  }
  #[doc = "source-name: FateMode"]
  pub unsafe fn set_fate_mode(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FATE_MODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: FateModeLogMessage"]
  pub const FATE_MODE_LOG_MESSAGE_OFFSET: usize = 2108;
  #[doc = "source-name: FateModeLogMessage"]
  pub unsafe fn fate_mode_log_message(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FATE_MODE_LOG_MESSAGE_OFFSET).cast())
  }
  #[doc = "source-name: FateModeLogMessage"]
  pub unsafe fn set_fate_mode_log_message(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FATE_MODE_LOG_MESSAGE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: FateModeMotivationIcon"]
  pub const FATE_MODE_MOTIVATION_ICON_OFFSET: usize = 2112;
  #[doc = "source-name: FateModeMotivationIcon"]
  pub unsafe fn fate_mode_motivation_icon(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FATE_MODE_MOTIVATION_ICON_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FateModeMotivationIcon"]
  pub unsafe fn set_fate_mode_motivation_icon(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FATE_MODE_MOTIVATION_ICON_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: FateModeMotivationMapMarker"]
  pub const FATE_MODE_MOTIVATION_MAP_MARKER_OFFSET: usize = 2116;
  #[doc = "source-name: FateModeMotivationMapMarker"]
  pub unsafe fn fate_mode_motivation_map_marker(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FATE_MODE_MOTIVATION_MAP_MARKER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FateModeMotivationMapMarker"]
  pub unsafe fn set_fate_mode_motivation_map_marker(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FATE_MODE_MOTIVATION_MAP_MARKER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: FateModeObjectiveIcon"]
  pub const FATE_MODE_OBJECTIVE_ICON_OFFSET: usize = 2120;
  #[doc = "source-name: FateModeObjectiveIcon"]
  pub unsafe fn fate_mode_objective_icon(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FATE_MODE_OBJECTIVE_ICON_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FateModeObjectiveIcon"]
  pub unsafe fn set_fate_mode_objective_icon(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FATE_MODE_OBJECTIVE_ICON_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: FateModeObjectiveMapMarker"]
  pub const FATE_MODE_OBJECTIVE_MAP_MARKER_OFFSET: usize = 2124;
  #[doc = "source-name: FateModeObjectiveMapMarker"]
  pub unsafe fn fate_mode_objective_map_marker(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FATE_MODE_OBJECTIVE_MAP_MARKER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FateModeObjectiveMapMarker"]
  pub unsafe fn set_fate_mode_objective_map_marker(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FATE_MODE_OBJECTIVE_MAP_MARKER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: FateRuleEx"]
  pub const FATE_RULE_EX_OFFSET: usize = 2032;
  #[doc = "source-name: FateRuleEx"]
  pub unsafe fn fate_rule_ex(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FATE_RULE_EX_OFFSET).cast())
  }
  #[doc = "source-name: FateRuleEx"]
  pub unsafe fn set_fate_rule_ex(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FATE_RULE_EX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: FateRuleExUnknown0"]
  pub const FATE_RULE_EX_UNKNOWN0_OFFSET: usize = 2034;
  #[doc = "source-name: FateRuleExUnknown0"]
  pub unsafe fn fate_rule_ex_unknown0(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FATE_RULE_EX_UNKNOWN0_OFFSET).cast())
  }
  #[doc = "source-name: FateRuleExUnknown0"]
  pub unsafe fn set_fate_rule_ex_unknown0(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FATE_RULE_EX_UNKNOWN0_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 28;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: GivenStatus"]
  pub const GIVEN_STATUS_OFFSET: usize = 2026;
  #[doc = "source-name: GivenStatus"]
  pub unsafe fn given_status(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GIVEN_STATUS_OFFSET).cast())
  }
  #[doc = "source-name: GivenStatus"]
  pub unsafe fn set_given_status(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GIVEN_STATUS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: HandInCount"]
  pub const HAND_IN_COUNT_OFFSET: usize = 942;
  #[doc = "source-name: HandInCount"]
  pub unsafe fn hand_in_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAND_IN_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: HandInCount"]
  pub unsafe fn set_hand_in_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HAND_IN_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: IconId"]
  pub const ICON_ID_OFFSET: usize = 2004;
  #[doc = "source-name: IconId"]
  pub unsafe fn icon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: IconId"]
  pub unsafe fn set_icon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ICON_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: InactiveMapIcon"]
  pub const INACTIVE_MAP_ICON_OFFSET: usize = 2012;
  #[doc = "source-name: InactiveMapIcon"]
  pub unsafe fn inactive_map_icon(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INACTIVE_MAP_ICON_OFFSET).cast())
  }
  #[doc = "source-name: InactiveMapIcon"]
  pub unsafe fn set_inactive_map_icon(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INACTIVE_MAP_ICON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: IsBonus"]
  pub const IS_BONUS_OFFSET: usize = 961;
  #[doc = "source-name: IsBonus"]
  pub unsafe fn is_bonus(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_BONUS_OFFSET).cast())
  }
  #[doc = "source-name: IsBonus"]
  pub unsafe fn set_is_bonus(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_BONUS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Level"]
  pub const LEVEL_OFFSET: usize = 2035;
  #[doc = "source-name: Level"]
  pub unsafe fn level(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: Level"]
  pub unsafe fn set_level(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Location"]
  pub const LOCATION_OFFSET: usize = 2128;
  #[doc = "source-name: Location"]
  pub unsafe fn location(&self) -> crate::native::interop::framework::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOCATION_OFFSET).cast())
  }
  #[doc = "source-name: Location"]
  pub unsafe fn set_location(&mut self, value: crate::native::interop::framework::Vector3) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOCATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: MapIconId"]
  pub const MAP_ICON_ID_OFFSET: usize = 2008;
  #[doc = "source-name: MapIconId"]
  pub unsafe fn map_icon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: MapIconId"]
  pub unsafe fn set_map_icon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAP_ICON_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: MaxLevel"]
  pub const MAX_LEVEL_OFFSET: usize = 2036;
  #[doc = "source-name: MaxLevel"]
  pub unsafe fn max_level(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: MaxLevel"]
  pub unsafe fn set_max_level(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: MotivationNpc"]
  pub const MOTIVATION_NPC_OFFSET: usize = 16;
  #[doc = "source-name: MotivationNpc"]
  pub unsafe fn motivation_npc(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOTIVATION_NPC_OFFSET).cast())
  }
  #[doc = "source-name: MotivationNpc"]
  pub unsafe fn set_motivation_npc(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOTIVATION_NPC_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Music"]
  pub const MUSIC_OFFSET: usize = 2024;
  #[doc = "source-name: Music"]
  pub unsafe fn music(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MUSIC_OFFSET).cast())
  }
  #[doc = "source-name: Music"]
  pub unsafe fn set_music(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MUSIC_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Name"]
  pub const NAME_OFFSET: usize = 192;
  #[doc = "source-name: Name"]
  pub unsafe fn name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAME_OFFSET).cast())
  }
  #[doc = "source-name: Name"]
  pub unsafe fn set_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Objective"]
  pub const OBJECTIVE_OFFSET: usize = 400;
  #[doc = "source-name: Objective"]
  pub unsafe fn objective(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECTIVE_OFFSET).cast())
  }
  #[doc = "source-name: Objective"]
  pub unsafe fn set_objective(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECTIVE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: ObjectiveNpc"]
  pub const OBJECTIVE_NPC_OFFSET: usize = 20;
  #[doc = "source-name: ObjectiveNpc"]
  pub unsafe fn objective_npc(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECTIVE_NPC_OFFSET).cast())
  }
  #[doc = "source-name: ObjectiveNpc"]
  pub unsafe fn set_objective_npc(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OBJECTIVE_NPC_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: OccupiedPermission"]
  pub const OCCUPIED_PERMISSION_OFFSET: usize = 2096;
  #[doc = "source-name: OccupiedPermission"]
  pub unsafe fn occupied_permission(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OCCUPIED_PERMISSION_OFFSET).cast())
  }
  #[doc = "source-name: OccupiedPermission"]
  pub unsafe fn set_occupied_permission(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OCCUPIED_PERMISSION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Progress"]
  pub const PROGRESS_OFFSET: usize = 951;
  #[doc = "source-name: Progress"]
  pub unsafe fn progress(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROGRESS_OFFSET).cast())
  }
  #[doc = "source-name: Progress"]
  pub unsafe fn set_progress(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PROGRESS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Radius"]
  pub const RADIUS_OFFSET: usize = 2148;
  #[doc = "source-name: Radius"]
  pub unsafe fn radius(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RADIUS_OFFSET).cast())
  }
  #[doc = "source-name: Radius"]
  pub unsafe fn set_radius(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RADIUS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: ReqEventItem"]
  pub const REQ_EVENT_ITEM_OFFSET: usize = 2064;
  #[doc = "source-name: ReqEventItem"]
  pub unsafe fn req_event_item(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQ_EVENT_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: ReqEventItem"]
  pub unsafe fn set_req_event_item(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REQ_EVENT_ITEM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: RequiredClassJobCategory"]
  pub const REQUIRED_CLASS_JOB_CATEGORY_OFFSET: usize = 2037;
  #[doc = "source-name: RequiredClassJobCategory"]
  pub unsafe fn required_class_job_category(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::REQUIRED_CLASS_JOB_CATEGORY_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RequiredClassJobCategory"]
  pub unsafe fn set_required_class_job_category(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REQUIRED_CLASS_JOB_CATEGORY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: RequiredQuest"]
  pub const REQUIRED_QUEST_OFFSET: usize = 2104;
  #[doc = "source-name: RequiredQuest"]
  pub unsafe fn required_quest(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUIRED_QUEST_OFFSET).cast())
  }
  #[doc = "source-name: RequiredQuest"]
  pub unsafe fn set_required_quest(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REQUIRED_QUEST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: RequiredQuest2"]
  pub const REQUIRED_QUEST2_OFFSET: usize = 2038;
  #[doc = "source-name: RequiredQuest2"]
  pub unsafe fn required_quest2(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUIRED_QUEST2_OFFSET).cast())
  }
  #[doc = "source-name: RequiredQuest2"]
  pub unsafe fn set_required_quest2(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REQUIRED_QUEST2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Rule"]
  pub const RULE_OFFSET: usize = 2030;
  #[doc = "source-name: Rule"]
  pub unsafe fn rule(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RULE_OFFSET).cast())
  }
  #[doc = "source-name: Rule"]
  pub unsafe fn set_rule(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RULE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: ScreenImageAccept"]
  pub const SCREEN_IMAGE_ACCEPT_OFFSET: usize = 2040;
  #[doc = "source-name: ScreenImageAccept"]
  pub unsafe fn screen_image_accept(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_IMAGE_ACCEPT_OFFSET).cast())
  }
  #[doc = "source-name: ScreenImageAccept"]
  pub unsafe fn set_screen_image_accept(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCREEN_IMAGE_ACCEPT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: ScreenImageComplete"]
  pub const SCREEN_IMAGE_COMPLETE_OFFSET: usize = 2042;
  #[doc = "source-name: ScreenImageComplete"]
  pub unsafe fn screen_image_complete(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_IMAGE_COMPLETE_OFFSET).cast())
  }
  #[doc = "source-name: ScreenImageComplete"]
  pub unsafe fn set_screen_image_complete(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SCREEN_IMAGE_COMPLETE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: ScreenImageFailed"]
  pub const SCREEN_IMAGE_FAILED_OFFSET: usize = 2044;
  #[doc = "source-name: ScreenImageFailed"]
  pub unsafe fn screen_image_failed(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_IMAGE_FAILED_OFFSET).cast())
  }
  #[doc = "source-name: ScreenImageFailed"]
  pub unsafe fn set_screen_image_failed(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCREEN_IMAGE_FAILED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Sheet"]
  pub const SHEET_OFFSET: usize = 2952;
  #[doc = "source-name: Sheet"]
  pub unsafe fn sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_OFFSET).cast())
  }
  #[doc = "source-name: Sheet"]
  pub unsafe fn set_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHEET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: StartTimeEpoch"]
  pub const START_TIME_EPOCH_OFFSET: usize = 32;
  #[doc = "source-name: StartTimeEpoch"]
  pub unsafe fn start_time_epoch(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::START_TIME_EPOCH_OFFSET).cast())
  }
  #[doc = "source-name: StartTimeEpoch"]
  pub unsafe fn set_start_time_epoch(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::START_TIME_EPOCH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: State"]
  pub const STATE_OFFSET: usize = 940;
  #[doc = "source-name: State"]
  pub unsafe fn state(&self) -> crate::native::client::game::fate::FateState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_OFFSET).cast())
  }
  #[doc = "source-name: State"]
  pub unsafe fn set_state(&mut self, value: crate::native::client::game::fate::FateState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: StateFlags"]
  pub const STATE_FLAGS_OFFSET: usize = 941;
  #[doc = "source-name: StateFlags"]
  pub unsafe fn state_flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: StateFlags"]
  pub unsafe fn set_state_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: TurnInEventItem"]
  pub const TURN_IN_EVENT_ITEM_OFFSET: usize = 2068;
  #[doc = "source-name: TurnInEventItem"]
  pub unsafe fn turn_in_event_item(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TURN_IN_EVENT_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: TurnInEventItem"]
  pub unsafe fn set_turn_in_event_item(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TURN_IN_EVENT_ITEM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Unknown1"]
  pub const UNKNOWN1_OFFSET: usize = 2060;
  #[doc = "source-name: Unknown1"]
  pub unsafe fn unknown1(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN1_OFFSET).cast())
  }
  #[doc = "source-name: Unknown1"]
  pub unsafe fn set_unknown1(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Unknown10"]
  pub const UNKNOWN10_OFFSET: usize = 2084;
  #[doc = "source-name: Unknown10"]
  pub unsafe fn unknown10(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN10_OFFSET).cast())
  }
  #[doc = "source-name: Unknown10"]
  pub unsafe fn set_unknown10(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN10_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Unknown11"]
  pub const UNKNOWN11_OFFSET: usize = 2088;
  #[doc = "source-name: Unknown11"]
  pub unsafe fn unknown11(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN11_OFFSET).cast())
  }
  #[doc = "source-name: Unknown11"]
  pub unsafe fn set_unknown11(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN11_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Unknown12"]
  pub const UNKNOWN12_OFFSET: usize = 2092;
  #[doc = "source-name: Unknown12"]
  pub unsafe fn unknown12(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN12_OFFSET).cast())
  }
  #[doc = "source-name: Unknown12"]
  pub unsafe fn set_unknown12(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN12_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Unknown20"]
  pub const UNKNOWN20_OFFSET: usize = 2072;
  #[doc = "source-name: Unknown20"]
  pub unsafe fn unknown20(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN20_OFFSET).cast())
  }
  #[doc = "source-name: Unknown20"]
  pub unsafe fn set_unknown20(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN20_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Unknown21"]
  pub const UNKNOWN21_OFFSET: usize = 2076;
  #[doc = "source-name: Unknown21"]
  pub unsafe fn unknown21(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN21_OFFSET).cast())
  }
  #[doc = "source-name: Unknown21"]
  pub unsafe fn set_unknown21(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN21_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Unknown22"]
  pub const UNKNOWN22_OFFSET: usize = 2080;
  #[doc = "source-name: Unknown22"]
  pub unsafe fn unknown22(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN22_OFFSET).cast())
  }
  #[doc = "source-name: Unknown22"]
  pub unsafe fn set_unknown22(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN22_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Unknown4"]
  pub const UNKNOWN4_OFFSET: usize = 2028;
  #[doc = "source-name: Unknown4"]
  pub unsafe fn unknown4(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN4_OFFSET).cast())
  }
  #[doc = "source-name: Unknown4"]
  pub unsafe fn set_unknown4(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: Unknown6"]
  pub const UNKNOWN6_OFFSET: usize = 2100;
  #[doc = "source-name: Unknown6"]
  pub unsafe fn unknown6(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN6_OFFSET).cast())
  }
  #[doc = "source-name: Unknown6"]
  pub unsafe fn set_unknown6(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN6_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: _mapMarkers"]
  pub const _MAP_MARKERS_OFFSET: usize = 2992;
  #[doc = "source-name: _mapMarkers"]
  pub unsafe fn _map_markers(&self) -> [crate::native::client::game::fate::fate_context_members::FateMapMarker; 37] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MAP_MARKERS_OFFSET).cast())
  }
  #[doc = "source-name: _mapMarkers"]
  pub unsafe fn set__map_markers(
    &mut self,
    value: [crate::native::client::game::fate::fate_context_members::FateMapMarker; 37]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MAP_MARKERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateContext {
  #[doc = "source-name: _objectives"]
  pub const _OBJECTIVES_OFFSET: usize = 976;
  #[doc = "source-name: _objectives"]
  pub unsafe fn _objectives(&self) -> [crate::native::client::game::fate::fate_context_members::FateObjective; 32] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_OBJECTIVES_OFFSET).cast())
  }
  #[doc = "source-name: _objectives"]
  pub unsafe fn set__objectives(
    &mut self,
    value: [crate::native::client::game::fate::fate_context_members::FateObjective; 32]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_OBJECTIVES_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FateState(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateState {
  #[doc = "source-name: Ended"]
  pub const ENDED: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateState {
  #[doc = "source-name: Ending"]
  pub const ENDING: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateState {
  #[doc = "source-name: Failed"]
  pub const FAILED: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateState {
  #[doc = "source-name: Preparing"]
  pub const PREPARING: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateState {
  #[doc = "source-name: Running"]
  pub const RUNNING: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateState {
  #[doc = "source-name: Unk0"]
  pub const UNK0: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateState {
  #[doc = "source-name: Unk1"]
  pub const UNK1: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateState {
  #[doc = "source-name: Unk10"]
  pub const UNK10: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateState {
  #[doc = "source-name: Unk2"]
  pub const UNK2: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateState {
  #[doc = "source-name: Unk6"]
  pub const UNK6: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateState {
  #[doc = "source-name: Unk9"]
  pub const UNK9: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateState {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::fate::FateContext {
  /// source-name: TryGetPositionAndRadius
  /// Generated native callable for TryGetPositionAndRadius.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn try_get_position_and_radius_4964eed396<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    position: *mut crate::native::interop::framework::Vector3,
    radius: *mut crate::native::interop::framework::Vector3
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4964eed3963e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::interop::framework::Vector3,
        *mut crate::native::interop::framework::Vector3
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, position, radius) });
    }
  }
}