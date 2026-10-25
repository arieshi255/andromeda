// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct BlackListStringArray {
  pub __storage: [u8; 4800]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlackListStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 600] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 600]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlackListStringArray {
  #[doc = "source-name: _homeworlds"]
  pub const _HOMEWORLDS_OFFSET: usize = 1600;
  #[doc = "source-name: _homeworlds"]
  pub unsafe fn _homeworlds(&self) -> [*const core::ffi::c_char; 200] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_HOMEWORLDS_OFFSET).cast())
  }
  #[doc = "source-name: _homeworlds"]
  pub unsafe fn set__homeworlds(&mut self, value: [*const core::ffi::c_char; 200]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_HOMEWORLDS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlackListStringArray {
  #[doc = "source-name: _notes"]
  pub const _NOTES_OFFSET: usize = 3200;
  #[doc = "source-name: _notes"]
  pub unsafe fn _notes(&self) -> [*const core::ffi::c_char; 200] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_NOTES_OFFSET).cast())
  }
  #[doc = "source-name: _notes"]
  pub unsafe fn set__notes(&mut self, value: [*const core::ffi::c_char; 200]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_NOTES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlackListStringArray {
  #[doc = "source-name: _playerNames"]
  pub const _PLAYER_NAMES_OFFSET: usize = 0;
  #[doc = "source-name: _playerNames"]
  pub unsafe fn _player_names(&self) -> [*const core::ffi::c_char; 200] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PLAYER_NAMES_OFFSET).cast())
  }
  #[doc = "source-name: _playerNames"]
  pub unsafe fn set__player_names(&mut self, value: [*const core::ffi::c_char; 200]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PLAYER_NAMES_OFFSET).cast(),
      value
    );
  }
}
