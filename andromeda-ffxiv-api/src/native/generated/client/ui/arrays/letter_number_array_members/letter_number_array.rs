// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct LetterLetterNumberArray {
  pub __storage: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterLetterNumberArray {
  #[doc = "source-name: MessageStatus"]
  pub const MESSAGE_STATUS_OFFSET: usize = 3;
  #[doc = "source-name: MessageStatus"]
  pub unsafe fn message_status(&self) -> crate::native::client::ui::arrays::letter_number_array_members::letter_letter_number_array_members::LetterLetterMessageStatus{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MESSAGE_STATUS_OFFSET).cast())
  }
  #[doc = "source-name: MessageStatus"]
  pub unsafe fn set_message_status(
    &mut self,
    value: crate::native::client::ui::arrays::letter_number_array_members::letter_letter_number_array_members::LetterLetterMessageStatus
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MESSAGE_STATUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterLetterNumberArray {
  #[doc = "source-name: UnkFlag1"]
  pub const UNK_FLAG1_OFFSET: usize = 2;
  #[doc = "source-name: UnkFlag1"]
  pub unsafe fn unk_flag1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_FLAG1_OFFSET).cast())
  }
  #[doc = "source-name: UnkFlag1"]
  pub unsafe fn set_unk_flag1(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_FLAG1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterLetterNumberArray {
  #[doc = "source-name: UnkFlag2"]
  pub const UNK_FLAG2_OFFSET: usize = 1;
  #[doc = "source-name: UnkFlag2"]
  pub unsafe fn unk_flag2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_FLAG2_OFFSET).cast())
  }
  #[doc = "source-name: UnkFlag2"]
  pub unsafe fn set_unk_flag2(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_FLAG2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterLetterNumberArray {
  #[doc = "source-name: UnkFlag3"]
  pub const UNK_FLAG3_OFFSET: usize = 0;
  #[doc = "source-name: UnkFlag3"]
  pub unsafe fn unk_flag3(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_FLAG3_OFFSET).cast())
  }
  #[doc = "source-name: UnkFlag3"]
  pub unsafe fn set_unk_flag3(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_FLAG3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterLetterNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 1] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 1]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
