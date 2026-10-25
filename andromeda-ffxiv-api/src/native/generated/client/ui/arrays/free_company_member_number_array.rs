// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FreeCompanyMemberNumberArray {
  pub __storage: [u8; 11224]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FreeCompanyMemberNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 2806] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 2806]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FreeCompanyMemberNumberArray {
  #[doc = "source-name: _freeCompanyMemberMemoSortIndexes"]
  pub const _FREE_COMPANY_MEMBER_MEMO_SORT_INDEXES_OFFSET: usize = 10424;
  #[doc = "source-name: _freeCompanyMemberMemoSortIndexes"]
  pub unsafe fn _free_company_member_memo_sort_indexes(&self) -> [i32; 200] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_FREE_COMPANY_MEMBER_MEMO_SORT_INDEXES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _freeCompanyMemberMemoSortIndexes"]
  pub unsafe fn set__free_company_member_memo_sort_indexes(&mut self, value: [i32; 200]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_FREE_COMPANY_MEMBER_MEMO_SORT_INDEXES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FreeCompanyMemberNumberArray {
  #[doc = "source-name: _freeCompanyMembers"]
  pub const _FREE_COMPANY_MEMBERS_OFFSET: usize = 0;
  #[doc = "source-name: _freeCompanyMembers"]
  pub unsafe fn _free_company_members(
    &self
  ) -> [crate::native::client::ui::arrays::common::SocialListMemberNumberArray; 200] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FREE_COMPANY_MEMBERS_OFFSET).cast())
  }
  #[doc = "source-name: _freeCompanyMembers"]
  pub unsafe fn set__free_company_members(
    &mut self,
    value: [crate::native::client::ui::arrays::common::SocialListMemberNumberArray; 200]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_FREE_COMPANY_MEMBERS_OFFSET)
        .cast(),
      value
    );
  }
}
