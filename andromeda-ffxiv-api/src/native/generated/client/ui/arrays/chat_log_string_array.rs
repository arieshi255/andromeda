// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ChatLogStringArray {
  pub __storage: [u8; 72]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogStringArray {
  #[doc = "source-name: Tab1VisibleChatText"]
  pub const TAB1_VISIBLE_CHAT_TEXT_OFFSET: usize = 8;
  #[doc = "source-name: Tab1VisibleChatText"]
  pub unsafe fn tab1_visible_chat_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TAB1_VISIBLE_CHAT_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: Tab1VisibleChatText"]
  pub unsafe fn set_tab1_visible_chat_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TAB1_VISIBLE_CHAT_TEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogStringArray {
  #[doc = "source-name: Tab2VisibleChatText"]
  pub const TAB2_VISIBLE_CHAT_TEXT_OFFSET: usize = 24;
  #[doc = "source-name: Tab2VisibleChatText"]
  pub unsafe fn tab2_visible_chat_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TAB2_VISIBLE_CHAT_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: Tab2VisibleChatText"]
  pub unsafe fn set_tab2_visible_chat_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TAB2_VISIBLE_CHAT_TEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogStringArray {
  #[doc = "source-name: Tab3VisibleChatText"]
  pub const TAB3_VISIBLE_CHAT_TEXT_OFFSET: usize = 40;
  #[doc = "source-name: Tab3VisibleChatText"]
  pub unsafe fn tab3_visible_chat_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TAB3_VISIBLE_CHAT_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: Tab3VisibleChatText"]
  pub unsafe fn set_tab3_visible_chat_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TAB3_VISIBLE_CHAT_TEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogStringArray {
  #[doc = "source-name: Tab4VisibleChatText"]
  pub const TAB4_VISIBLE_CHAT_TEXT_OFFSET: usize = 56;
  #[doc = "source-name: Tab4VisibleChatText"]
  pub unsafe fn tab4_visible_chat_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TAB4_VISIBLE_CHAT_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: Tab4VisibleChatText"]
  pub unsafe fn set_tab4_visible_chat_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TAB4_VISIBLE_CHAT_TEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 9] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 9]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
