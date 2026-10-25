// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PartyListStringArray {
  pub __storage: [u8; 3176]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListStringArray {
  #[doc = "source-name: EnmityDisabledText"]
  pub const ENMITY_DISABLED_TEXT_OFFSET: usize = 8;
  #[doc = "source-name: EnmityDisabledText"]
  pub unsafe fn enmity_disabled_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENMITY_DISABLED_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: EnmityDisabledText"]
  pub unsafe fn set_enmity_disabled_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ENMITY_DISABLED_TEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListStringArray {
  #[doc = "source-name: EnmityLeaderText"]
  pub const ENMITY_LEADER_TEXT_OFFSET: usize = 0;
  #[doc = "source-name: EnmityLeaderText"]
  pub unsafe fn enmity_leader_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENMITY_LEADER_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: EnmityLeaderText"]
  pub unsafe fn set_enmity_leader_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ENMITY_LEADER_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListStringArray {
  #[doc = "source-name: InvalidValueText"]
  pub const INVALID_VALUE_TEXT_OFFSET: usize = 16;
  #[doc = "source-name: InvalidValueText"]
  pub unsafe fn invalid_value_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVALID_VALUE_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: InvalidValueText"]
  pub unsafe fn set_invalid_value_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INVALID_VALUE_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListStringArray {
  #[doc = "source-name: PartyTypeText"]
  pub const PARTY_TYPE_TEXT_OFFSET: usize = 32;
  #[doc = "source-name: PartyTypeText"]
  pub unsafe fn party_type_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARTY_TYPE_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: PartyTypeText"]
  pub unsafe fn set_party_type_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PARTY_TYPE_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 397] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 397]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListStringArray {
  #[doc = "source-name: _members"]
  pub const _MEMBERS_OFFSET: usize = 48;
  #[doc = "source-name: _members"]
  pub unsafe fn _members(
    &self
  ) -> [crate::native::client::ui::arrays::party_list_string_array_members::PartyListMemberStringArray; 17] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MEMBERS_OFFSET).cast())
  }
  #[doc = "source-name: _members"]
  pub unsafe fn set__members(
    &mut self,
    value: [crate::native::client::ui::arrays::party_list_string_array_members::PartyListMemberStringArray; 17]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MEMBERS_OFFSET).cast(), value);
  }
}
