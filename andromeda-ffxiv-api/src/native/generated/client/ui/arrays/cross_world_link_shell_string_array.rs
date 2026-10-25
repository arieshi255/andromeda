// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CrossWorldLinkShellStringArray {
  pub __storage: [u8; 1032]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossWorldLinkShellStringArray {
  #[doc = "source-name: MemberCountText"]
  pub const MEMBER_COUNT_TEXT_OFFSET: usize = 1024;
  #[doc = "source-name: MemberCountText"]
  pub unsafe fn member_count_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MEMBER_COUNT_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: MemberCountText"]
  pub unsafe fn set_member_count_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MEMBER_COUNT_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossWorldLinkShellStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 1] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 1]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossWorldLinkShellStringArray {
  #[doc = "source-name: _members"]
  pub const _MEMBERS_OFFSET: usize = 0;
  #[doc = "source-name: _members"]
  pub unsafe fn _members(&self) -> [crate::native::client::ui::arrays::cross_world_link_shell_string_array_members::CrossWorldSyncshellMemberStringArray; 64]{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MEMBERS_OFFSET).cast())
  }
  #[doc = "source-name: _members"]
  pub unsafe fn set__members(
    &mut self,
    value: [crate::native::client::ui::arrays::cross_world_link_shell_string_array_members::CrossWorldSyncshellMemberStringArray; 64]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MEMBERS_OFFSET).cast(), value);
  }
}
