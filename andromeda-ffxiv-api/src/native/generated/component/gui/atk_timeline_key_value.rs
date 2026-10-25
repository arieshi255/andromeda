// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AtkTimelineKeyValue {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyValue {
  #[doc = "source-name: Byte"]
  pub const BYTE_OFFSET: usize = 0;
  #[doc = "source-name: Byte"]
  pub unsafe fn byte(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BYTE_OFFSET).cast())
  }
  #[doc = "source-name: Byte"]
  pub unsafe fn set_byte(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BYTE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyValue {
  #[doc = "source-name: Float"]
  pub const FLOAT_OFFSET: usize = 0;
  #[doc = "source-name: Float"]
  pub unsafe fn float(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLOAT_OFFSET).cast())
  }
  #[doc = "source-name: Float"]
  pub unsafe fn set_float(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLOAT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyValue {
  #[doc = "source-name: Float2"]
  pub const FLOAT2_OFFSET: usize = 0;
  #[doc = "source-name: Float2"]
  pub unsafe fn float2(&self) -> crate::native::std::StdPair__float__float {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLOAT2_OFFSET).cast())
  }
  #[doc = "source-name: Float2"]
  pub unsafe fn set_float2(&mut self, value: crate::native::std::StdPair__float__float) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLOAT2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyValue {
  #[doc = "source-name: Label"]
  pub const LABEL_OFFSET: usize = 0;
  #[doc = "source-name: Label"]
  pub unsafe fn label(&self) -> crate::native::component::gui::AtkTimelineLabel {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LABEL_OFFSET).cast())
  }
  #[doc = "source-name: Label"]
  pub unsafe fn set_label(&mut self, value: crate::native::component::gui::AtkTimelineLabel) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LABEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyValue {
  #[doc = "source-name: NodeTint"]
  pub const NODE_TINT_OFFSET: usize = 0;
  #[doc = "source-name: NodeTint"]
  pub unsafe fn node_tint(&self) -> crate::native::component::gui::AtkTimelineNodeTint {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NODE_TINT_OFFSET).cast())
  }
  #[doc = "source-name: NodeTint"]
  pub unsafe fn set_node_tint(&mut self, value: crate::native::component::gui::AtkTimelineNodeTint) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NODE_TINT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyValue {
  #[doc = "source-name: RGB"]
  pub const RGB_OFFSET: usize = 0;
  #[doc = "source-name: RGB"]
  pub unsafe fn rgb(&self) -> crate::native::client::graphics::ByteColor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RGB_OFFSET).cast())
  }
  #[doc = "source-name: RGB"]
  pub unsafe fn set_rgb(&mut self, value: crate::native::client::graphics::ByteColor) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RGB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyValue {
  #[doc = "source-name: Short"]
  pub const SHORT_OFFSET: usize = 0;
  #[doc = "source-name: Short"]
  pub unsafe fn short(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHORT_OFFSET).cast())
  }
  #[doc = "source-name: Short"]
  pub unsafe fn set_short(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHORT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyValue {
  #[doc = "source-name: UShort"]
  pub const U_SHORT_OFFSET: usize = 0;
  #[doc = "source-name: UShort"]
  pub unsafe fn u_short(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::U_SHORT_OFFSET).cast())
  }
  #[doc = "source-name: UShort"]
  pub unsafe fn set_u_short(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::U_SHORT_OFFSET).cast(), value);
  }
}
