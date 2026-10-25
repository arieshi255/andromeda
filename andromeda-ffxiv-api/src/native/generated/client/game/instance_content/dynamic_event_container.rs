// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DynamicEvent {
  pub __storage: [u8; 464]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: Announce"]
  pub const ANNOUNCE_OFFSET: usize = 68;
  #[doc = "source-name: Announce"]
  pub unsafe fn announce(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANNOUNCE_OFFSET).cast())
  }
  #[doc = "source-name: Announce"]
  pub unsafe fn set_announce(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ANNOUNCE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: Description"]
  pub const DESCRIPTION_OFFSET: usize = 232;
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
impl DynamicEvent {
  #[doc = "source-name: DescriptionOffset"]
  pub const DESCRIPTION_OFFSET_OFFSET: usize = 52;
  #[doc = "source-name: DescriptionOffset"]
  pub unsafe fn description_offset(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DESCRIPTION_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: DescriptionOffset"]
  pub unsafe fn set_description_offset(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DESCRIPTION_OFFSET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: Duration"]
  pub const DURATION_OFFSET: usize = 89;
  #[doc = "source-name: Duration"]
  pub unsafe fn duration(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DURATION_OFFSET).cast())
  }
  #[doc = "source-name: Duration"]
  pub unsafe fn set_duration(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DURATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: DynamicEventId"]
  pub const DYNAMIC_EVENT_ID_OFFSET: usize = 116;
  #[doc = "source-name: DynamicEventId"]
  pub unsafe fn dynamic_event_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DYNAMIC_EVENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: DynamicEventId"]
  pub unsafe fn set_dynamic_event_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DYNAMIC_EVENT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: DynamicEventType"]
  pub const DYNAMIC_EVENT_TYPE_OFFSET: usize = 118;
  #[doc = "source-name: DynamicEventType"]
  pub unsafe fn dynamic_event_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DYNAMIC_EVENT_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: DynamicEventType"]
  pub unsafe fn set_dynamic_event_type(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DYNAMIC_EVENT_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: EnemyType"]
  pub const ENEMY_TYPE_OFFSET: usize = 87;
  #[doc = "source-name: EnemyType"]
  pub unsafe fn enemy_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENEMY_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: EnemyType"]
  pub unsafe fn set_enemy_type(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENEMY_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: EventContainer"]
  pub const EVENT_CONTAINER_OFFSET: usize = 448;
  #[doc = "source-name: EventContainer"]
  pub unsafe fn event_container(&self) -> *mut crate::native::client::game::instance_content::DynamicEventContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_CONTAINER_OFFSET).cast())
  }
  #[doc = "source-name: EventContainer"]
  pub unsafe fn set_event_container(
    &mut self,
    value: *mut crate::native::client::game::instance_content::DynamicEventContainer
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_CONTAINER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: EventType"]
  pub const EVENT_TYPE_OFFSET: usize = 86;
  #[doc = "source-name: EventType"]
  pub unsafe fn event_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: EventType"]
  pub unsafe fn set_event_type(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EVENT_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: ExcelSheetWaiter"]
  pub const EXCEL_SHEET_WAITER_OFFSET: usize = 0;
  #[doc = "source-name: ExcelSheetWaiter"]
  pub unsafe fn excel_sheet_waiter(&self) -> crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXCEL_SHEET_WAITER_OFFSET).cast())
  }
  #[doc = "source-name: ExcelSheetWaiter"]
  pub unsafe fn set_excel_sheet_waiter(&mut self, value: crate::native::common::component::excel::ExcelSheetWaiter) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXCEL_SHEET_WAITER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: IconObjective0"]
  pub const ICON_OBJECTIVE0_OFFSET: usize = 336;
  #[doc = "source-name: IconObjective0"]
  pub unsafe fn icon_objective0(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ICON_OBJECTIVE0_OFFSET).cast())
  }
  #[doc = "source-name: IconObjective0"]
  pub unsafe fn set_icon_objective0(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ICON_OBJECTIVE0_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: LGBEventObject"]
  pub const LGB_EVENT_OBJECT_OFFSET: usize = 56;
  #[doc = "source-name: LGBEventObject"]
  pub unsafe fn lgb_event_object(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LGB_EVENT_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: LGBEventObject"]
  pub unsafe fn set_lgb_event_object(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LGB_EVENT_OBJECT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: LGBMapRange"]
  pub const LGB_MAP_RANGE_OFFSET: usize = 60;
  #[doc = "source-name: LGBMapRange"]
  pub unsafe fn lgb_map_range(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LGB_MAP_RANGE_OFFSET).cast())
  }
  #[doc = "source-name: LGBMapRange"]
  pub unsafe fn set_lgb_map_range(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LGB_MAP_RANGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: MapMarker"]
  pub const MAP_MARKER_OFFSET: usize = 368;
  #[doc = "source-name: MapMarker"]
  pub unsafe fn map_marker(&self) -> crate::native::client::game::ui::MapMarkerData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_MARKER_OFFSET).cast())
  }
  #[doc = "source-name: MapMarker"]
  pub unsafe fn set_map_marker(&mut self, value: crate::native::client::game::ui::MapMarkerData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAP_MARKER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: MaxParticipants"]
  pub const MAX_PARTICIPANTS_OFFSET: usize = 88;
  #[doc = "source-name: MaxParticipants"]
  pub unsafe fn max_participants(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_PARTICIPANTS_OFFSET).cast())
  }
  #[doc = "source-name: MaxParticipants"]
  pub unsafe fn set_max_participants(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAX_PARTICIPANTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: MaxParticipants2"]
  pub const MAX_PARTICIPANTS2_OFFSET: usize = 340;
  #[doc = "source-name: MaxParticipants2"]
  pub unsafe fn max_participants2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_PARTICIPANTS2_OFFSET).cast())
  }
  #[doc = "source-name: MaxParticipants2"]
  pub unsafe fn set_max_participants2(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAX_PARTICIPANTS2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: Name"]
  pub const NAME_OFFSET: usize = 128;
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
impl DynamicEvent {
  #[doc = "source-name: NameOffset"]
  pub const NAME_OFFSET_OFFSET: usize = 48;
  #[doc = "source-name: NameOffset"]
  pub unsafe fn name_offset(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAME_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: NameOffset"]
  pub unsafe fn set_name_offset(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NAME_OFFSET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: Participants"]
  pub const PARTICIPANTS_OFFSET: usize = 122;
  #[doc = "source-name: Participants"]
  pub unsafe fn participants(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARTICIPANTS_OFFSET).cast())
  }
  #[doc = "source-name: Participants"]
  pub unsafe fn set_participants(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PARTICIPANTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: Progress"]
  pub const PROGRESS_OFFSET: usize = 123;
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
impl DynamicEvent {
  #[doc = "source-name: Quest"]
  pub const QUEST_OFFSET: usize = 64;
  #[doc = "source-name: Quest"]
  pub unsafe fn quest(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUEST_OFFSET).cast())
  }
  #[doc = "source-name: Quest"]
  pub unsafe fn set_quest(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUEST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: SecondsDuration"]
  pub const SECONDS_DURATION_OFFSET: usize = 104;
  #[doc = "source-name: SecondsDuration"]
  pub unsafe fn seconds_duration(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SECONDS_DURATION_OFFSET).cast())
  }
  #[doc = "source-name: SecondsDuration"]
  pub unsafe fn set_seconds_duration(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SECONDS_DURATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: SecondsLeft"]
  pub const SECONDS_LEFT_OFFSET: usize = 100;
  #[doc = "source-name: SecondsLeft"]
  pub unsafe fn seconds_left(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SECONDS_LEFT_OFFSET).cast())
  }
  #[doc = "source-name: SecondsLeft"]
  pub unsafe fn set_seconds_left(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SECONDS_LEFT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: SecondsRegistrationTime"]
  pub const SECONDS_REGISTRATION_TIME_OFFSET: usize = 108;
  #[doc = "source-name: SecondsRegistrationTime"]
  pub unsafe fn seconds_registration_time(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SECONDS_REGISTRATION_TIME_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SecondsRegistrationTime"]
  pub unsafe fn set_seconds_registration_time(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SECONDS_REGISTRATION_TIME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: SecondsWarmupTime"]
  pub const SECONDS_WARMUP_TIME_OFFSET: usize = 112;
  #[doc = "source-name: SecondsWarmupTime"]
  pub unsafe fn seconds_warmup_time(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SECONDS_WARMUP_TIME_OFFSET).cast())
  }
  #[doc = "source-name: SecondsWarmupTime"]
  pub unsafe fn set_seconds_warmup_time(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SECONDS_WARMUP_TIME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: SingleBattle"]
  pub const SINGLE_BATTLE_OFFSET: usize = 91;
  #[doc = "source-name: SingleBattle"]
  pub unsafe fn single_battle(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SINGLE_BATTLE_OFFSET).cast())
  }
  #[doc = "source-name: SingleBattle"]
  pub unsafe fn set_single_battle(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SINGLE_BATTLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: StartTimestamp"]
  pub const START_TIMESTAMP_OFFSET: usize = 96;
  #[doc = "source-name: StartTimestamp"]
  pub unsafe fn start_timestamp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::START_TIMESTAMP_OFFSET).cast())
  }
  #[doc = "source-name: StartTimestamp"]
  pub unsafe fn set_start_timestamp(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::START_TIMESTAMP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: State"]
  pub const STATE_OFFSET: usize = 120;
  #[doc = "source-name: State"]
  pub unsafe fn state(&self) -> crate::native::client::game::instance_content::DynamicEventState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_OFFSET).cast())
  }
  #[doc = "source-name: State"]
  pub unsafe fn set_state(&mut self, value: crate::native::client::game::instance_content::DynamicEventState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: Unk77"]
  pub const UNK77_OFFSET: usize = 119;
  #[doc = "source-name: Unk77"]
  pub unsafe fn unk77(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK77_OFFSET).cast())
  }
  #[doc = "source-name: Unk77"]
  pub unsafe fn set_unk77(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK77_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: Unknown0"]
  pub const UNKNOWN0_OFFSET: usize = 72;
  #[doc = "source-name: Unknown0"]
  pub unsafe fn unknown0(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN0_OFFSET).cast())
  }
  #[doc = "source-name: Unknown0"]
  pub unsafe fn set_unknown0(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: Unknown1"]
  pub const UNKNOWN1_OFFSET: usize = 76;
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
impl DynamicEvent {
  #[doc = "source-name: Unknown2"]
  pub const UNKNOWN2_OFFSET: usize = 84;
  #[doc = "source-name: Unknown2"]
  pub unsafe fn unknown2(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN2_OFFSET).cast())
  }
  #[doc = "source-name: Unknown2"]
  pub unsafe fn set_unknown2(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: Unknown5"]
  pub const UNKNOWN5_OFFSET: usize = 90;
  #[doc = "source-name: Unknown5"]
  pub unsafe fn unknown5(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN5_OFFSET).cast())
  }
  #[doc = "source-name: Unknown5"]
  pub unsafe fn set_unknown5(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN5_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: Unknown6"]
  pub const UNKNOWN6_OFFSET: usize = 80;
  #[doc = "source-name: Unknown6"]
  pub unsafe fn unknown6(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN6_OFFSET).cast())
  }
  #[doc = "source-name: Unknown6"]
  pub unsafe fn set_unknown6(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN6_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: Unknown7"]
  pub const UNKNOWN7_OFFSET: usize = 82;
  #[doc = "source-name: Unknown7"]
  pub unsafe fn unknown7(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN7_OFFSET).cast())
  }
  #[doc = "source-name: Unknown7"]
  pub unsafe fn set_unknown7(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN7_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: Unknown8"]
  pub const UNKNOWN8_OFFSET: usize = 92;
  #[doc = "source-name: Unknown8"]
  pub unsafe fn unknown8(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN8_OFFSET).cast())
  }
  #[doc = "source-name: Unknown8"]
  pub unsafe fn set_unknown8(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::instance_content::dynamic_event_members::DynamicEventVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::instance_content::dynamic_event_members::DynamicEventVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptorCount"]
  pub const BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTOR_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptorCount"]
  pub unsafe fn base_excel_sheet_waiter_row_descriptor_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTOR_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptors"]
  pub const BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTORS_OFFSET: usize = 32;
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptors"]
  pub unsafe fn base_excel_sheet_waiter_row_descriptors_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::excel_sheet_waiter_members::DescriptorRowWrapperEntry {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTORS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: ExcelSheetWaiter.Rows"]
  pub const BASE_EXCEL_SHEET_WAITER_ROWS_OFFSET: usize = 40;
  #[doc = "source-name: ExcelSheetWaiter.Rows"]
  pub unsafe fn base_excel_sheet_waiter_rows_ptr(&self) -> *const *mut *mut crate::native::component::excel::ExcelRow {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_ROWS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: ExcelSheetWaiter.SheetIndex"]
  pub const BASE_EXCEL_SHEET_WAITER_SHEET_INDEX_OFFSET: usize = 24;
  #[doc = "source-name: ExcelSheetWaiter.SheetIndex"]
  pub unsafe fn base_excel_sheet_waiter_sheet_index_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_SHEET_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: ExcelSheetWaiter.UnkC"]
  pub const BASE_EXCEL_SHEET_WAITER_UNK_C_OFFSET: usize = 12;
  #[doc = "source-name: ExcelSheetWaiter.UnkC"]
  pub unsafe fn base_excel_sheet_waiter_unk_c_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_UNK_C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEvent {
  #[doc = "source-name: ExcelSheetWaiter.VirtualTable"]
  pub const BASE_EXCEL_SHEET_WAITER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ExcelSheetWaiter.VirtualTable"]
  pub unsafe fn base_excel_sheet_waiter_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::excel_sheet_waiter_members::ExcelSheetWaiterVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct DynamicEventContainer {
  pub __storage: [u8; 7552]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEventContainer {
  #[doc = "source-name: ContentMemberLimit"]
  pub const CONTENT_MEMBER_LIMIT_OFFSET: usize = 7551;
  #[doc = "source-name: ContentMemberLimit"]
  pub unsafe fn content_member_limit(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_MEMBER_LIMIT_OFFSET).cast())
  }
  #[doc = "source-name: ContentMemberLimit"]
  pub unsafe fn set_content_member_limit(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTENT_MEMBER_LIMIT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEventContainer {
  #[doc = "source-name: CurrentEventId"]
  pub const CURRENT_EVENT_ID_OFFSET: usize = 7548;
  #[doc = "source-name: CurrentEventId"]
  pub unsafe fn current_event_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_EVENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: CurrentEventId"]
  pub unsafe fn set_current_event_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_EVENT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEventContainer {
  #[doc = "source-name: CurrentEventIndex"]
  pub const CURRENT_EVENT_INDEX_OFFSET: usize = 7550;
  #[doc = "source-name: CurrentEventIndex"]
  pub unsafe fn current_event_index(&self) -> i8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_EVENT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: CurrentEventIndex"]
  pub unsafe fn set_current_event_index(&mut self, value: i8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_EVENT_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEventContainer {
  #[doc = "source-name: Unk1D78"]
  pub const UNK1D78_OFFSET: usize = 7544;
  #[doc = "source-name: Unk1D78"]
  pub unsafe fn unk1d78(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1D78_OFFSET).cast())
  }
  #[doc = "source-name: Unk1D78"]
  pub unsafe fn set_unk1d78(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1D78_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEventContainer {
  #[doc = "source-name: _events"]
  pub const _EVENTS_OFFSET: usize = 8;
  #[doc = "source-name: _events"]
  pub unsafe fn _events(&self) -> [crate::native::client::game::instance_content::DynamicEvent; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_EVENTS_OFFSET).cast())
  }
  #[doc = "source-name: _events"]
  pub unsafe fn set__events(&mut self, value: [crate::native::client::game::instance_content::DynamicEvent; 16]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_EVENTS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DynamicEventState(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEventState {
  #[doc = "source-name: Battle"]
  pub const BATTLE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEventState {
  #[doc = "source-name: Inactive"]
  pub const INACTIVE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEventState {
  #[doc = "source-name: Register"]
  pub const REGISTER: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEventState {
  #[doc = "source-name: Warmup"]
  pub const WARMUP: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DynamicEventState {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::DynamicEvent {
  /// source-name: IsActive
  /// Generated native callable for IsActive.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_active_90ae3081fa<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_90ae3081fa79>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::DynamicEventContainer {
  /// source-name: GetCurrentEvent
  /// Generated native callable for GetCurrentEvent.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_current_event_47ec08720c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::game::instance_content::DynamicEvent, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_47ec08720c80>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::client::game::instance_content::DynamicEvent = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::DynamicEventContainer {
  /// source-name: GetInstance
  /// Generated native callable for GetInstance.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_instance_2f64c106bb<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<
    *mut crate::native::client::game::instance_content::DynamicEventContainer,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2f64c106bb6b>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> *mut crate::native::client::game::instance_content::DynamicEventContainer = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}