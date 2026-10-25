// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ChatLog2ChatMessageNumberArray {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLog2ChatMessageNumberArray {
  #[doc = "source-name: MessageIndex"]
  pub const MESSAGE_INDEX_OFFSET: usize = 0;
  #[doc = "source-name: MessageIndex"]
  pub unsafe fn message_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MESSAGE_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: MessageIndex"]
  pub unsafe fn set_message_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MESSAGE_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLog2ChatMessageNumberArray {
  #[doc = "source-name: UpdateLineSpacing"]
  pub const UPDATE_LINE_SPACING_OFFSET: usize = 4;
  #[doc = "source-name: UpdateLineSpacing"]
  pub unsafe fn update_line_spacing(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_LINE_SPACING_OFFSET).cast())
  }
  #[doc = "source-name: UpdateLineSpacing"]
  pub unsafe fn set_update_line_spacing(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UPDATE_LINE_SPACING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLog2ChatMessageNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 2]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
