// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AllianceListGroupNumberArray {
  pub __storage: [u8; 232]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListGroupNumberArray {
  #[doc = "source-name: AggroMemberIndex"]
  pub const AGGRO_MEMBER_INDEX_OFFSET: usize = 4;
  #[doc = "source-name: AggroMemberIndex"]
  pub unsafe fn aggro_member_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGGRO_MEMBER_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: AggroMemberIndex"]
  pub unsafe fn set_aggro_member_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AGGRO_MEMBER_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListGroupNumberArray {
  #[doc = "source-name: MemberCount"]
  pub const MEMBER_COUNT_OFFSET: usize = 0;
  #[doc = "source-name: MemberCount"]
  pub unsafe fn member_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MEMBER_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: MemberCount"]
  pub unsafe fn set_member_count(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MEMBER_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListGroupNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 58] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 58]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListGroupNumberArray {
  #[doc = "source-name: _members"]
  pub const _MEMBERS_OFFSET: usize = 8;
  #[doc = "source-name: _members"]
  pub unsafe fn _members(
    &self
  ) -> [crate::native::client::ui::arrays::alliance_list_number_array_members::AllianceListMemberNumberArray; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MEMBERS_OFFSET).cast())
  }
  #[doc = "source-name: _members"]
  pub unsafe fn set__members(
    &mut self,
    value: [crate::native::client::ui::arrays::alliance_list_number_array_members::AllianceListMemberNumberArray; 8]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MEMBERS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AllianceListMemberNumberArray {
  pub __storage: [u8; 28]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListMemberNumberArray {
  #[doc = "source-name: ClassJobIconId"]
  pub const CLASS_JOB_ICON_ID_OFFSET: usize = 4;
  #[doc = "source-name: ClassJobIconId"]
  pub unsafe fn class_job_icon_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_JOB_ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: ClassJobIconId"]
  pub unsafe fn set_class_job_icon_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CLASS_JOB_ICON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListMemberNumberArray {
  #[doc = "source-name: CurrentHealthPercent"]
  pub const CURRENT_HEALTH_PERCENT_OFFSET: usize = 0;
  #[doc = "source-name: CurrentHealthPercent"]
  pub unsafe fn current_health_percent(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_HEALTH_PERCENT_OFFSET).cast())
  }
  #[doc = "source-name: CurrentHealthPercent"]
  pub unsafe fn set_current_health_percent(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_HEALTH_PERCENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListMemberNumberArray {
  #[doc = "source-name: EntityId"]
  pub const ENTITY_ID_OFFSET: usize = 12;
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
impl AllianceListMemberNumberArray {
  #[doc = "source-name: HasDebuff"]
  pub const HAS_DEBUFF_OFFSET: usize = 16;
  #[doc = "source-name: HasDebuff"]
  pub unsafe fn has_debuff(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAS_DEBUFF_OFFSET).cast())
  }
  #[doc = "source-name: HasDebuff"]
  pub unsafe fn set_has_debuff(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HAS_DEBUFF_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListMemberNumberArray {
  #[doc = "source-name: IsTargetable"]
  pub const IS_TARGETABLE_OFFSET: usize = 24;
  #[doc = "source-name: IsTargetable"]
  pub unsafe fn is_targetable(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_TARGETABLE_OFFSET).cast())
  }
  #[doc = "source-name: IsTargetable"]
  pub unsafe fn set_is_targetable(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_TARGETABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListMemberNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 7] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 7]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
