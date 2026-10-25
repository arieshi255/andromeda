// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ConfigSystemNumberArray {
  pub __storage: [u8; 100]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigSystemNumberArray {
  #[doc = "source-name: FPS"]
  pub const FPS_OFFSET: usize = 0;
  #[doc = "source-name: FPS"]
  pub unsafe fn fps(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FPS_OFFSET).cast())
  }
  #[doc = "source-name: FPS"]
  pub unsafe fn set_fps(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FPS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConfigSystemNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 25] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 25]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
