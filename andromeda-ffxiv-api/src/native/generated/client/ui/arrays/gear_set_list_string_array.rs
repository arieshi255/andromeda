// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GearSetListStringArray {
  pub __storage: [u8; 888]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearSetListStringArray {
  #[doc = "source-name: CountText"]
  pub const COUNT_TEXT_OFFSET: usize = 0;
  #[doc = "source-name: CountText"]
  pub unsafe fn count_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COUNT_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: CountText"]
  pub unsafe fn set_count_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COUNT_TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearSetListStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 111] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 111]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearSetListStringArray {
  #[doc = "source-name: _gearSetNames"]
  pub const _GEAR_SET_NAMES_OFFSET: usize = 88;
  #[doc = "source-name: _gearSetNames"]
  pub unsafe fn _gear_set_names(&self) -> [*const core::ffi::c_char; 100] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_GEAR_SET_NAMES_OFFSET).cast())
  }
  #[doc = "source-name: _gearSetNames"]
  pub unsafe fn set__gear_set_names(&mut self, value: [*const core::ffi::c_char; 100]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_GEAR_SET_NAMES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearSetListStringArray {
  #[doc = "source-name: _warningTexts"]
  pub const _WARNING_TEXTS_OFFSET: usize = 8;
  #[doc = "source-name: _warningTexts"]
  pub unsafe fn _warning_texts(&self) -> [*const core::ffi::c_char; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_WARNING_TEXTS_OFFSET).cast())
  }
  #[doc = "source-name: _warningTexts"]
  pub unsafe fn set__warning_texts(&mut self, value: [*const core::ffi::c_char; 10]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_WARNING_TEXTS_OFFSET).cast(),
      value
    );
  }
}
