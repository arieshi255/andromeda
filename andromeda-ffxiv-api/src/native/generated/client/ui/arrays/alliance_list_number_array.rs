// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AllianceListNumberArray {
  pub __storage: [u8; 1184]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListNumberArray {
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
impl AllianceListNumberArray {
  #[doc = "source-name: PartyCount"]
  pub const PARTY_COUNT_OFFSET: usize = 12;
  #[doc = "source-name: PartyCount"]
  pub unsafe fn party_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARTY_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: PartyCount"]
  pub unsafe fn set_party_count(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PARTY_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListNumberArray {
  #[doc = "source-name: SoftTargetEntityId"]
  pub const SOFT_TARGET_ENTITY_ID_OFFSET: usize = 1180;
  #[doc = "source-name: SoftTargetEntityId"]
  pub unsafe fn soft_target_entity_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOFT_TARGET_ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: SoftTargetEntityId"]
  pub unsafe fn set_soft_target_entity_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SOFT_TARGET_ENTITY_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListNumberArray {
  #[doc = "source-name: TargetedEntityId"]
  pub const TARGETED_ENTITY_ID_OFFSET: usize = 1176;
  #[doc = "source-name: TargetedEntityId"]
  pub unsafe fn targeted_entity_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGETED_ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: TargetedEntityId"]
  pub unsafe fn set_targeted_entity_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGETED_ENTITY_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 296] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 296]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListNumberArray {
  #[doc = "source-name: _groups"]
  pub const _GROUPS_OFFSET: usize = 16;
  #[doc = "source-name: _groups"]
  pub unsafe fn _groups(
    &self
  ) -> [crate::native::client::ui::arrays::alliance_list_number_array_members::AllianceListGroupNumberArray; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_GROUPS_OFFSET).cast())
  }
  #[doc = "source-name: _groups"]
  pub unsafe fn set__groups(
    &mut self,
    value: [crate::native::client::ui::arrays::alliance_list_number_array_members::AllianceListGroupNumberArray; 5]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_GROUPS_OFFSET).cast(), value);
  }
}
