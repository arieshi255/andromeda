// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Size {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Size {
  #[doc = "source-name: Height"]
  pub const HEIGHT_OFFSET: usize = 4;
  #[doc = "source-name: Height"]
  pub unsafe fn height(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: Height"]
  pub unsafe fn set_height(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HEIGHT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Size {
  #[doc = "source-name: Value"]
  pub const VALUE_OFFSET: usize = 0;
  #[doc = "source-name: Value"]
  pub unsafe fn value(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VALUE_OFFSET).cast())
  }
  #[doc = "source-name: Value"]
  pub unsafe fn set_value(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VALUE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Size {
  #[doc = "source-name: Width"]
  pub const WIDTH_OFFSET: usize = 0;
  #[doc = "source-name: Width"]
  pub unsafe fn width(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: Width"]
  pub unsafe fn set_width(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WIDTH_OFFSET).cast(), value);
  }
}
