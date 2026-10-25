// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SocialListNumberArray {
  pub __storage: [u8; 9612]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListNumberArray {
  #[doc = "source-name: SocialListSize"]
  pub const SOCIAL_LIST_SIZE_OFFSET: usize = 9600;
  #[doc = "source-name: SocialListSize"]
  pub unsafe fn social_list_size(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOCIAL_LIST_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: SocialListSize"]
  pub unsafe fn set_social_list_size(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SOCIAL_LIST_SIZE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 2403] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 2403]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListNumberArray {
  #[doc = "source-name: _players"]
  pub const _PLAYERS_OFFSET: usize = 0;
  #[doc = "source-name: _players"]
  pub unsafe fn _players(&self) -> [crate::native::client::ui::arrays::common::SocialListMemberNumberArray; 200] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PLAYERS_OFFSET).cast())
  }
  #[doc = "source-name: _players"]
  pub unsafe fn set__players(
    &mut self,
    value: [crate::native::client::ui::arrays::common::SocialListMemberNumberArray; 200]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_PLAYERS_OFFSET).cast(), value);
  }
}
