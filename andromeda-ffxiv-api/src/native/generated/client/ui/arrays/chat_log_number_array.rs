// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ChatLogNumberArray {
  pub __storage: [u8; 136]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogNumberArray {
  #[doc = "source-name: Tab1"]
  pub const TAB1_OFFSET: usize = 20;
  #[doc = "source-name: Tab1"]
  pub unsafe fn tab1(
    &self
  ) -> crate::native::client::ui::arrays::chat_log_number_array_members::ChatLogChatTabNumberArray {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TAB1_OFFSET).cast())
  }
  #[doc = "source-name: Tab1"]
  pub unsafe fn set_tab1(
    &mut self,
    value: crate::native::client::ui::arrays::chat_log_number_array_members::ChatLogChatTabNumberArray
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TAB1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogNumberArray {
  #[doc = "source-name: Tab2"]
  pub const TAB2_OFFSET: usize = 48;
  #[doc = "source-name: Tab2"]
  pub unsafe fn tab2(
    &self
  ) -> crate::native::client::ui::arrays::chat_log_number_array_members::ChatLogChatTabNumberArray {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TAB2_OFFSET).cast())
  }
  #[doc = "source-name: Tab2"]
  pub unsafe fn set_tab2(
    &mut self,
    value: crate::native::client::ui::arrays::chat_log_number_array_members::ChatLogChatTabNumberArray
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TAB2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogNumberArray {
  #[doc = "source-name: Tab3"]
  pub const TAB3_OFFSET: usize = 76;
  #[doc = "source-name: Tab3"]
  pub unsafe fn tab3(
    &self
  ) -> crate::native::client::ui::arrays::chat_log_number_array_members::ChatLogChatTabNumberArray {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TAB3_OFFSET).cast())
  }
  #[doc = "source-name: Tab3"]
  pub unsafe fn set_tab3(
    &mut self,
    value: crate::native::client::ui::arrays::chat_log_number_array_members::ChatLogChatTabNumberArray
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TAB3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogNumberArray {
  #[doc = "source-name: Tab4"]
  pub const TAB4_OFFSET: usize = 104;
  #[doc = "source-name: Tab4"]
  pub unsafe fn tab4(
    &self
  ) -> crate::native::client::ui::arrays::chat_log_number_array_members::ChatLogChatTabNumberArray {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TAB4_OFFSET).cast())
  }
  #[doc = "source-name: Tab4"]
  pub unsafe fn set_tab4(
    &mut self,
    value: crate::native::client::ui::arrays::chat_log_number_array_members::ChatLogChatTabNumberArray
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TAB4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatLogNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 34] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 34]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
