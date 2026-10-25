// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct NamePlateStringArray {
  pub __storage: [u8; 2400]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 300] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 300]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateStringArray {
  #[doc = "source-name: _fc"]
  pub const _FC_OFFSET: usize = 800;
  #[doc = "source-name: _fc"]
  pub unsafe fn _fc(&self) -> [*const core::ffi::c_char; 50] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FC_OFFSET).cast())
  }
  #[doc = "source-name: _fc"]
  pub unsafe fn set__fc(&mut self, value: [*const core::ffi::c_char; 50]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_FC_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateStringArray {
  #[doc = "source-name: _letter"]
  pub const _LETTER_OFFSET: usize = 1200;
  #[doc = "source-name: _letter"]
  pub unsafe fn _letter(&self) -> [*const core::ffi::c_char; 50] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LETTER_OFFSET).cast())
  }
  #[doc = "source-name: _letter"]
  pub unsafe fn set__letter(&mut self, value: [*const core::ffi::c_char; 50]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_LETTER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateStringArray {
  #[doc = "source-name: _level"]
  pub const _LEVEL_OFFSET: usize = 2000;
  #[doc = "source-name: _level"]
  pub unsafe fn _level(&self) -> [*const core::ffi::c_char; 50] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: _level"]
  pub unsafe fn set__level(&mut self, value: [*const core::ffi::c_char; 50]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateStringArray {
  #[doc = "source-name: _name"]
  pub const _NAME_OFFSET: usize = 0;
  #[doc = "source-name: _name"]
  pub unsafe fn _name(&self) -> [*const core::ffi::c_char; 50] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_NAME_OFFSET).cast())
  }
  #[doc = "source-name: _name"]
  pub unsafe fn set__name(&mut self, value: [*const core::ffi::c_char; 50]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateStringArray {
  #[doc = "source-name: _target"]
  pub const _TARGET_OFFSET: usize = 1600;
  #[doc = "source-name: _target"]
  pub unsafe fn _target(&self) -> [*const core::ffi::c_char; 50] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TARGET_OFFSET).cast())
  }
  #[doc = "source-name: _target"]
  pub unsafe fn set__target(&mut self, value: [*const core::ffi::c_char; 50]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_TARGET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateStringArray {
  #[doc = "source-name: _title"]
  pub const _TITLE_OFFSET: usize = 400;
  #[doc = "source-name: _title"]
  pub unsafe fn _title(&self) -> [*const core::ffi::c_char; 50] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TITLE_OFFSET).cast())
  }
  #[doc = "source-name: _title"]
  pub unsafe fn set__title(&mut self, value: [*const core::ffi::c_char; 50]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_TITLE_OFFSET).cast(), value);
  }
}
