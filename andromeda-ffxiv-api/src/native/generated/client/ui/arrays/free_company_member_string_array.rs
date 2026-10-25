// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FreeCompanyMemberStringArray {
  pub __storage: [u8; 11208]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FreeCompanyMemberStringArray {
  #[doc = "source-name: YourMemo"]
  pub const YOUR_MEMO_OFFSET: usize = 8000;
  #[doc = "source-name: YourMemo"]
  pub unsafe fn your_memo(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::YOUR_MEMO_OFFSET).cast())
  }
  #[doc = "source-name: YourMemo"]
  pub unsafe fn set_your_memo(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::YOUR_MEMO_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FreeCompanyMemberStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 1401] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 1401]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FreeCompanyMemberStringArray {
  #[doc = "source-name: _members"]
  pub const _MEMBERS_OFFSET: usize = 0;
  #[doc = "source-name: _members"]
  pub unsafe fn _members(&self) -> [crate::native::client::ui::arrays::common::SocialListMemberStringArray; 200] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MEMBERS_OFFSET).cast())
  }
  #[doc = "source-name: _members"]
  pub unsafe fn set__members(
    &mut self,
    value: [crate::native::client::ui::arrays::common::SocialListMemberStringArray; 200]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MEMBERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FreeCompanyMemberStringArray {
  #[doc = "source-name: _memos"]
  pub const _MEMOS_OFFSET: usize = 8008;
  #[doc = "source-name: _memos"]
  pub unsafe fn _memos(
    &self
  ) -> [crate::native::client::ui::arrays::free_company_member_string_array_members::FreeCompanyMemoStringArray; 200]
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MEMOS_OFFSET).cast())
  }
  #[doc = "source-name: _memos"]
  pub unsafe fn set__memos(
    &mut self,
    value: [crate::native::client::ui::arrays::free_company_member_string_array_members::FreeCompanyMemoStringArray;
      200]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MEMOS_OFFSET).cast(), value);
  }
}
