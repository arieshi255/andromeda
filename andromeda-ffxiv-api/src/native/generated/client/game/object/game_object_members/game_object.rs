// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NamePlateColors {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateColors {
  #[doc = "source-name: Color"]
  pub const COLOR_OFFSET: usize = 4;
  #[doc = "source-name: Color"]
  pub unsafe fn color(&self) -> crate::native::client::graphics::ByteColor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLOR_OFFSET).cast())
  }
  #[doc = "source-name: Color"]
  pub unsafe fn set_color(&mut self, value: crate::native::client::graphics::ByteColor) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COLOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateColors {
  #[doc = "source-name: Data"]
  pub const DATA_OFFSET: usize = 0;
  #[doc = "source-name: Data"]
  pub unsafe fn data(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_OFFSET).cast())
  }
  #[doc = "source-name: Data"]
  pub unsafe fn set_data(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NamePlateColors {
  #[doc = "source-name: EdgeColor"]
  pub const EDGE_COLOR_OFFSET: usize = 0;
  #[doc = "source-name: EdgeColor"]
  pub unsafe fn edge_color(&self) -> crate::native::client::graphics::ByteColor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EDGE_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: EdgeColor"]
  pub unsafe fn set_edge_color(&mut self, value: crate::native::client::graphics::ByteColor) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EDGE_COLOR_OFFSET).cast(), value);
  }
}
