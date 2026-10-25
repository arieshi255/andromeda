// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct EnemyListStringArray {
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnemyListStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 16]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnemyListStringArray {
  #[doc = "source-name: _members"]
  pub const _MEMBERS_OFFSET: usize = 0;
  #[doc = "source-name: _members"]
  pub unsafe fn _members(
    &self
  ) -> [crate::native::client::ui::arrays::enemy_list_string_array_members::EnemyListEnemyStringArray; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MEMBERS_OFFSET).cast())
  }
  #[doc = "source-name: _members"]
  pub unsafe fn set__members(
    &mut self,
    value: [crate::native::client::ui::arrays::enemy_list_string_array_members::EnemyListEnemyStringArray; 8]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MEMBERS_OFFSET).cast(), value);
  }
}
