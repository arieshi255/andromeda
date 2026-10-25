// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CrossWorldSyncshellMemberStringArray {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossWorldSyncshellMemberStringArray {
  #[doc = "source-name: Homeworld"]
  pub const HOMEWORLD_OFFSET: usize = 8;
  #[doc = "source-name: Homeworld"]
  pub unsafe fn homeworld(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOMEWORLD_OFFSET).cast())
  }
  #[doc = "source-name: Homeworld"]
  pub unsafe fn set_homeworld(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HOMEWORLD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossWorldSyncshellMemberStringArray {
  #[doc = "source-name: PlayerName"]
  pub const PLAYER_NAME_OFFSET: usize = 0;
  #[doc = "source-name: PlayerName"]
  pub unsafe fn player_name(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLAYER_NAME_OFFSET).cast())
  }
  #[doc = "source-name: PlayerName"]
  pub unsafe fn set_player_name(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PLAYER_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossWorldSyncshellMemberStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 2]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
