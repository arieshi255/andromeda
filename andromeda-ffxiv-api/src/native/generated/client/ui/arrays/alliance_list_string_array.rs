// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct AllianceListStringArray {
  pub __storage: [u8; 360]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 45] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 45]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListStringArray {
  #[doc = "source-name: _groups"]
  pub const _GROUPS_OFFSET: usize = 0;
  #[doc = "source-name: _groups"]
  pub unsafe fn _groups(
    &self
  ) -> [crate::native::client::ui::arrays::alliance_list_string_array_members::AllianceListGroupStringArray; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_GROUPS_OFFSET).cast())
  }
  #[doc = "source-name: _groups"]
  pub unsafe fn set__groups(
    &mut self,
    value: [crate::native::client::ui::arrays::alliance_list_string_array_members::AllianceListGroupStringArray; 5]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_GROUPS_OFFSET).cast(), value);
  }
}
