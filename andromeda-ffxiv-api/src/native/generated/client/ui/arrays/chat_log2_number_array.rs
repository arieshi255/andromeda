// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct ChatLog2NumberArray {
  pub __storage: [u8; 8000]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLog2NumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 2000] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 2000]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLog2NumberArray {
  #[doc = "source-name: _tab1Messages"]
  pub const _TAB1_MESSAGES_OFFSET: usize = 0;
  #[doc = "source-name: _tab1Messages"]
  pub unsafe fn _tab1_messages(
    &self
  ) -> [crate::native::client::ui::arrays::chat_log2_number_array_members::ChatLog2ChatMessageNumberArray; 250] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TAB1_MESSAGES_OFFSET).cast())
  }
  #[doc = "source-name: _tab1Messages"]
  pub unsafe fn set__tab1_messages(
    &mut self,
    value: [crate::native::client::ui::arrays::chat_log2_number_array_members::ChatLog2ChatMessageNumberArray; 250]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TAB1_MESSAGES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLog2NumberArray {
  #[doc = "source-name: _tab2Messages"]
  pub const _TAB2_MESSAGES_OFFSET: usize = 2000;
  #[doc = "source-name: _tab2Messages"]
  pub unsafe fn _tab2_messages(
    &self
  ) -> [crate::native::client::ui::arrays::chat_log2_number_array_members::ChatLog2ChatMessageNumberArray; 250] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TAB2_MESSAGES_OFFSET).cast())
  }
  #[doc = "source-name: _tab2Messages"]
  pub unsafe fn set__tab2_messages(
    &mut self,
    value: [crate::native::client::ui::arrays::chat_log2_number_array_members::ChatLog2ChatMessageNumberArray; 250]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TAB2_MESSAGES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLog2NumberArray {
  #[doc = "source-name: _tab3Messages"]
  pub const _TAB3_MESSAGES_OFFSET: usize = 4000;
  #[doc = "source-name: _tab3Messages"]
  pub unsafe fn _tab3_messages(
    &self
  ) -> [crate::native::client::ui::arrays::chat_log2_number_array_members::ChatLog2ChatMessageNumberArray; 250] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TAB3_MESSAGES_OFFSET).cast())
  }
  #[doc = "source-name: _tab3Messages"]
  pub unsafe fn set__tab3_messages(
    &mut self,
    value: [crate::native::client::ui::arrays::chat_log2_number_array_members::ChatLog2ChatMessageNumberArray; 250]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TAB3_MESSAGES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLog2NumberArray {
  #[doc = "source-name: _tab4Messages"]
  pub const _TAB4_MESSAGES_OFFSET: usize = 6000;
  #[doc = "source-name: _tab4Messages"]
  pub unsafe fn _tab4_messages(
    &self
  ) -> [crate::native::client::ui::arrays::chat_log2_number_array_members::ChatLog2ChatMessageNumberArray; 250] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TAB4_MESSAGES_OFFSET).cast())
  }
  #[doc = "source-name: _tab4Messages"]
  pub unsafe fn set__tab4_messages(
    &mut self,
    value: [crate::native::client::ui::arrays::chat_log2_number_array_members::ChatLog2ChatMessageNumberArray; 250]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TAB4_MESSAGES_OFFSET).cast(),
      value
    );
  }
}
