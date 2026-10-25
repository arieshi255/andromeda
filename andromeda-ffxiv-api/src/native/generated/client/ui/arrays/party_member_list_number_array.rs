// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct PartyMemberListNumberArray {
  pub __storage: [u8; 2532]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyMemberListNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 633] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 633]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyMemberListNumberArray {
  #[doc = "source-name: _partyMembers"]
  pub const _PARTY_MEMBERS_OFFSET: usize = 0;
  #[doc = "source-name: _partyMembers"]
  pub unsafe fn _party_members(&self) -> [crate::native::client::ui::arrays::common::SocialListMemberNumberArray; 48] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PARTY_MEMBERS_OFFSET).cast())
  }
  #[doc = "source-name: _partyMembers"]
  pub unsafe fn set__party_members(
    &mut self,
    value: [crate::native::client::ui::arrays::common::SocialListMemberNumberArray; 48]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PARTY_MEMBERS_OFFSET).cast(),
      value
    );
  }
}
