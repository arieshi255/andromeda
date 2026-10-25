// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct BlackListNumberArray {
  pub __storage: [u8; 32]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlackListNumberArray {
  #[doc = "source-name: BlackListCount"]
  pub const BLACK_LIST_COUNT_OFFSET: usize = 0;
  #[doc = "source-name: BlackListCount"]
  pub unsafe fn black_list_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BLACK_LIST_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: BlackListCount"]
  pub unsafe fn set_black_list_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BLACK_LIST_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlackListNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 8]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
