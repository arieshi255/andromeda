// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SocialListStringArray {
  pub __storage: [u8; 8016]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListStringArray {
  #[doc = "source-name: NotFoundText"]
  pub const NOT_FOUND_TEXT_OFFSET: usize = 8000;
  #[doc = "source-name: NotFoundText"]
  pub unsafe fn not_found_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NOT_FOUND_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: NotFoundText"]
  pub unsafe fn set_not_found_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NOT_FOUND_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 1002] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 1002]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialListStringArray {
  #[doc = "source-name: _friends"]
  pub const _FRIENDS_OFFSET: usize = 0;
  #[doc = "source-name: _friends"]
  pub unsafe fn _friends(&self) -> [crate::native::client::ui::arrays::common::SocialListMemberStringArray; 200] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FRIENDS_OFFSET).cast())
  }
  #[doc = "source-name: _friends"]
  pub unsafe fn set__friends(
    &mut self,
    value: [crate::native::client::ui::arrays::common::SocialListMemberStringArray; 200]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_FRIENDS_OFFSET).cast(), value);
  }
}
