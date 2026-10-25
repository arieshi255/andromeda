// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AllianceListGroupStringArray {
  pub __storage: [u8; 72]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListGroupStringArray {
  #[doc = "source-name: Header"]
  pub const HEADER_OFFSET: usize = 0;
  #[doc = "source-name: Header"]
  pub unsafe fn header(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HEADER_OFFSET).cast())
  }
  #[doc = "source-name: Header"]
  pub unsafe fn set_header(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HEADER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListGroupStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 9] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 9]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AllianceListGroupStringArray {
  #[doc = "source-name: _memberNames"]
  pub const _MEMBER_NAMES_OFFSET: usize = 8;
  #[doc = "source-name: _memberNames"]
  pub unsafe fn _member_names(&self) -> [*const core::ffi::c_char; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MEMBER_NAMES_OFFSET).cast())
  }
  #[doc = "source-name: _memberNames"]
  pub unsafe fn set__member_names(&mut self, value: [*const core::ffi::c_char; 8]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_MEMBER_NAMES_OFFSET).cast(),
      value
    );
  }
}
