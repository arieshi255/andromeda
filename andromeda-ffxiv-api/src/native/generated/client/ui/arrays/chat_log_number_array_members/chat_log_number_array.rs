// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ChatLogChatTabNumberArray {
  pub __storage: [u8; 28]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogChatTabNumberArray {
  #[doc = "source-name: LineCountLoaded"]
  pub const LINE_COUNT_LOADED_OFFSET: usize = 8;
  #[doc = "source-name: LineCountLoaded"]
  pub unsafe fn line_count_loaded(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINE_COUNT_LOADED_OFFSET).cast())
  }
  #[doc = "source-name: LineCountLoaded"]
  pub unsafe fn set_line_count_loaded(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LINE_COUNT_LOADED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogChatTabNumberArray {
  #[doc = "source-name: LineCountVisible"]
  pub const LINE_COUNT_VISIBLE_OFFSET: usize = 4;
  #[doc = "source-name: LineCountVisible"]
  pub unsafe fn line_count_visible(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINE_COUNT_VISIBLE_OFFSET).cast())
  }
  #[doc = "source-name: LineCountVisible"]
  pub unsafe fn set_line_count_visible(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LINE_COUNT_VISIBLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogChatTabNumberArray {
  #[doc = "source-name: ScrollOffset"]
  pub const SCROLL_OFFSET_OFFSET: usize = 16;
  #[doc = "source-name: ScrollOffset"]
  pub unsafe fn scroll_offset(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCROLL_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: ScrollOffset"]
  pub unsafe fn set_scroll_offset(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCROLL_OFFSET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogChatTabNumberArray {
  #[doc = "source-name: TotalLineCount"]
  pub const TOTAL_LINE_COUNT_OFFSET: usize = 12;
  #[doc = "source-name: TotalLineCount"]
  pub unsafe fn total_line_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOTAL_LINE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: TotalLineCount"]
  pub unsafe fn set_total_line_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TOTAL_LINE_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogChatTabNumberArray {
  #[doc = "source-name: TotalMessageCount"]
  pub const TOTAL_MESSAGE_COUNT_OFFSET: usize = 24;
  #[doc = "source-name: TotalMessageCount"]
  pub unsafe fn total_message_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOTAL_MESSAGE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: TotalMessageCount"]
  pub unsafe fn set_total_message_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TOTAL_MESSAGE_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogChatTabNumberArray {
  #[doc = "source-name: UnkLastLineVisibleHelper"]
  pub const UNK_LAST_LINE_VISIBLE_HELPER_OFFSET: usize = 0;
  #[doc = "source-name: UnkLastLineVisibleHelper"]
  pub unsafe fn unk_last_line_visible_helper(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::UNK_LAST_LINE_VISIBLE_HELPER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: UnkLastLineVisibleHelper"]
  pub unsafe fn set_unk_last_line_visible_helper(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::UNK_LAST_LINE_VISIBLE_HELPER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogChatTabNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 7] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 7]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
