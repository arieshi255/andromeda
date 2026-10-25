// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PartyListMemberStringArray {
  pub __storage: [u8; 184]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberStringArray {
  #[doc = "source-name: CastingActionName"]
  pub const CASTING_ACTION_NAME_OFFSET: usize = 16;
  #[doc = "source-name: CastingActionName"]
  pub unsafe fn casting_action_name(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CASTING_ACTION_NAME_OFFSET).cast())
  }
  #[doc = "source-name: CastingActionName"]
  pub unsafe fn set_casting_action_name(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CASTING_ACTION_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberStringArray {
  #[doc = "source-name: GroupSlotIndicator"]
  pub const GROUP_SLOT_INDICATOR_OFFSET: usize = 0;
  #[doc = "source-name: GroupSlotIndicator"]
  pub unsafe fn group_slot_indicator(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GROUP_SLOT_INDICATOR_OFFSET).cast())
  }
  #[doc = "source-name: GroupSlotIndicator"]
  pub unsafe fn set_group_slot_indicator(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GROUP_SLOT_INDICATOR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberStringArray {
  #[doc = "source-name: Name"]
  pub const NAME_OFFSET: usize = 8;
  #[doc = "source-name: Name"]
  pub unsafe fn name(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAME_OFFSET).cast())
  }
  #[doc = "source-name: Name"]
  pub unsafe fn set_name(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 23] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 23]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyListMemberStringArray {
  #[doc = "source-name: _statusTexts"]
  pub const _STATUS_TEXTS_OFFSET: usize = 24;
  #[doc = "source-name: _statusTexts"]
  pub unsafe fn _status_texts(&self) -> [*const core::ffi::c_char; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_STATUS_TEXTS_OFFSET).cast())
  }
  #[doc = "source-name: _statusTexts"]
  pub unsafe fn set__status_texts(&mut self, value: [*const core::ffi::c_char; 10]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_STATUS_TEXTS_OFFSET).cast(),
      value
    );
  }
}
