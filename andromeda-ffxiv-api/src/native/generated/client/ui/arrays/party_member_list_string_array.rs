// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct PartyMemberListStringArray {
  pub __storage: [u8; 1976]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyMemberListStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 247] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 247]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartyMemberListStringArray {
  #[doc = "source-name: _friends"]
  pub const _FRIENDS_OFFSET: usize = 0;
  #[doc = "source-name: _friends"]
  pub unsafe fn _friends(&self) -> [crate::native::client::ui::arrays::common::SocialListMemberStringArray; 48] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FRIENDS_OFFSET).cast())
  }
  #[doc = "source-name: _friends"]
  pub unsafe fn set__friends(
    &mut self,
    value: [crate::native::client::ui::arrays::common::SocialListMemberStringArray; 48]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_FRIENDS_OFFSET).cast(), value);
  }
}
