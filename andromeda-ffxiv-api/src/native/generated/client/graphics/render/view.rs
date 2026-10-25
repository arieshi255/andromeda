// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct View {
  pub __storage: [u8; 400]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl View {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 8;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl View {
  #[doc = "source-name: Unk"]
  pub const UNK_OFFSET: usize = 12;
  #[doc = "source-name: Unk"]
  pub unsafe fn unk(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_OFFSET).cast())
  }
  #[doc = "source-name: Unk"]
  pub unsafe fn set_unk(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl View {
  #[doc = "source-name: _subViews"]
  pub const _SUB_VIEWS_OFFSET: usize = 16;
  #[doc = "source-name: _subViews"]
  pub unsafe fn _sub_views(&self) -> [crate::native::client::graphics::render::SubView; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SUB_VIEWS_OFFSET).cast())
  }
  #[doc = "source-name: _subViews"]
  pub unsafe fn set__sub_views(&mut self, value: [crate::native::client::graphics::render::SubView; 16]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SUB_VIEWS_OFFSET).cast(), value);
  }
}
