// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct PartyListMemberNumberArray {
  pub __storage: [u8; 172]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: CastId"]
  pub const CAST_ID_OFFSET: usize = 152;
  #[doc = "source-name: CastId"]
  pub unsafe fn cast_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAST_ID_OFFSET).cast())
  }
  #[doc = "source-name: CastId"]
  pub unsafe fn set_cast_id(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAST_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: CastTime"]
  pub const CAST_TIME_OFFSET: usize = 148;
  #[doc = "source-name: CastTime"]
  pub unsafe fn cast_time(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAST_TIME_OFFSET).cast())
  }
  #[doc = "source-name: CastTime"]
  pub unsafe fn set_cast_time(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAST_TIME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: ClassIconId"]
  pub const CLASS_ICON_ID_OFFSET: usize = 12;
  #[doc = "source-name: ClassIconId"]
  pub unsafe fn class_icon_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: ClassIconId"]
  pub unsafe fn set_class_icon_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CLASS_ICON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: ContentId"]
  pub const CONTENT_ID_OFFSET: usize = 160;
  #[doc = "source-name: ContentId"]
  pub unsafe fn content_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: ContentId"]
  pub unsafe fn set_content_id(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONTENT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: CurrentHealth"]
  pub const CURRENT_HEALTH_OFFSET: usize = 24;
  #[doc = "source-name: CurrentHealth"]
  pub unsafe fn current_health(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_HEALTH_OFFSET).cast())
  }
  #[doc = "source-name: CurrentHealth"]
  pub unsafe fn set_current_health(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_HEALTH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: CurrentMana"]
  pub const CURRENT_MANA_OFFSET: usize = 36;
  #[doc = "source-name: CurrentMana"]
  pub unsafe fn current_mana(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_MANA_OFFSET).cast())
  }
  #[doc = "source-name: CurrentMana"]
  pub unsafe fn set_current_mana(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENT_MANA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: DisplayRow"]
  pub const DISPLAY_ROW_OFFSET: usize = 168;
  #[doc = "source-name: DisplayRow"]
  pub unsafe fn display_row(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISPLAY_ROW_OFFSET).cast())
  }
  #[doc = "source-name: DisplayRow"]
  pub unsafe fn set_display_row(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DISPLAY_ROW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: EnmityLevel"]
  pub const ENMITY_LEVEL_OFFSET: usize = 52;
  #[doc = "source-name: EnmityLevel"]
  pub unsafe fn enmity_level(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENMITY_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: EnmityLevel"]
  pub unsafe fn set_enmity_level(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENMITY_LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: EnmityPercent"]
  pub const ENMITY_PERCENT_OFFSET: usize = 48;
  #[doc = "source-name: EnmityPercent"]
  pub unsafe fn enmity_percent(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENMITY_PERCENT_OFFSET).cast())
  }
  #[doc = "source-name: EnmityPercent"]
  pub unsafe fn set_enmity_percent(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ENMITY_PERCENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: EntityId"]
  pub const ENTITY_ID_OFFSET: usize = 160;
  #[doc = "source-name: EntityId"]
  pub unsafe fn entity_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: EntityId"]
  pub unsafe fn set_entity_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENTITY_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: Level"]
  pub const LEVEL_OFFSET: usize = 8;
  #[doc = "source-name: Level"]
  pub unsafe fn level(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: Level"]
  pub unsafe fn set_level(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: MaxHealth"]
  pub const MAX_HEALTH_OFFSET: usize = 28;
  #[doc = "source-name: MaxHealth"]
  pub unsafe fn max_health(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_HEALTH_OFFSET).cast())
  }
  #[doc = "source-name: MaxHealth"]
  pub unsafe fn set_max_health(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_HEALTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: MaxMana"]
  pub const MAX_MANA_OFFSET: usize = 40;
  #[doc = "source-name: MaxMana"]
  pub unsafe fn max_mana(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_MANA_OFFSET).cast())
  }
  #[doc = "source-name: MaxMana"]
  pub unsafe fn set_max_mana(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_MANA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: ShieldsPercentage"]
  pub const SHIELDS_PERCENTAGE_OFFSET: usize = 32;
  #[doc = "source-name: ShieldsPercentage"]
  pub unsafe fn shields_percentage(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHIELDS_PERCENTAGE_OFFSET).cast())
  }
  #[doc = "source-name: ShieldsPercentage"]
  pub unsafe fn set_shields_percentage(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHIELDS_PERCENTAGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: StatusCount"]
  pub const STATUS_COUNT_OFFSET: usize = 64;
  #[doc = "source-name: StatusCount"]
  pub unsafe fn status_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATUS_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: StatusCount"]
  pub unsafe fn set_status_count(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATUS_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: Targetable"]
  pub const TARGETABLE_OFFSET: usize = 164;
  #[doc = "source-name: Targetable"]
  pub unsafe fn targetable(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGETABLE_OFFSET).cast())
  }
  #[doc = "source-name: Targetable"]
  pub unsafe fn set_targetable(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TARGETABLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 43] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 43]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: _statusIconIds"]
  pub const _STATUS_ICON_IDS_OFFSET: usize = 68;
  #[doc = "source-name: _statusIconIds"]
  pub unsafe fn _status_icon_ids(&self) -> [i32; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_STATUS_ICON_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _statusIconIds"]
  pub unsafe fn set__status_icon_ids(&mut self, value: [i32; 10]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_STATUS_ICON_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberNumberArray {
  #[doc = "source-name: _statusIsDispellable"]
  pub const _STATUS_IS_DISPELLABLE_OFFSET: usize = 108;
  #[doc = "source-name: _statusIsDispellable"]
  pub unsafe fn _status_is_dispellable(&self) -> [u8; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_STATUS_IS_DISPELLABLE_OFFSET).cast())
  }
  #[doc = "source-name: _statusIsDispellable"]
  pub unsafe fn set__status_is_dispellable(&mut self, value: [u8; 10]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_STATUS_IS_DISPELLABLE_OFFSET)
        .cast(),
      value
    );
  }
}
