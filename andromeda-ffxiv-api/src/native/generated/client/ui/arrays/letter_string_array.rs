// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LetterStringArray {
  pub __storage: [u8; 3144]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterStringArray {
  #[doc = "source-name: FullMailText"]
  pub const FULL_MAIL_TEXT_OFFSET: usize = 3128;
  #[doc = "source-name: FullMailText"]
  pub unsafe fn full_mail_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FULL_MAIL_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: FullMailText"]
  pub unsafe fn set_full_mail_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FULL_MAIL_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterStringArray {
  #[doc = "source-name: UnclaimedGoodsCountText"]
  pub const UNCLAIMED_GOODS_COUNT_TEXT_OFFSET: usize = 3136;
  #[doc = "source-name: UnclaimedGoodsCountText"]
  pub unsafe fn unclaimed_goods_count_text(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::UNCLAIMED_GOODS_COUNT_TEXT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: UnclaimedGoodsCountText"]
  pub unsafe fn set_unclaimed_goods_count_text(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::UNCLAIMED_GOODS_COUNT_TEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 393] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 393]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterStringArray {
  #[doc = "source-name: _mailSenders"]
  pub const _MAIL_SENDERS_OFFSET: usize = 0;
  #[doc = "source-name: _mailSenders"]
  pub unsafe fn _mail_senders(&self) -> [*const core::ffi::c_char; 130] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MAIL_SENDERS_OFFSET).cast())
  }
  #[doc = "source-name: _mailSenders"]
  pub unsafe fn set__mail_senders(&mut self, value: [*const core::ffi::c_char; 130]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_MAIL_SENDERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterStringArray {
  #[doc = "source-name: _mailTextPreviews"]
  pub const _MAIL_TEXT_PREVIEWS_OFFSET: usize = 2080;
  #[doc = "source-name: _mailTextPreviews"]
  pub unsafe fn _mail_text_previews(&self) -> [*const core::ffi::c_char; 130] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MAIL_TEXT_PREVIEWS_OFFSET).cast())
  }
  #[doc = "source-name: _mailTextPreviews"]
  pub unsafe fn set__mail_text_previews(&mut self, value: [*const core::ffi::c_char; 130]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_MAIL_TEXT_PREVIEWS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterStringArray {
  #[doc = "source-name: _timesPassed"]
  pub const _TIMES_PASSED_OFFSET: usize = 1040;
  #[doc = "source-name: _timesPassed"]
  pub unsafe fn _times_passed(&self) -> [*const core::ffi::c_char; 130] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TIMES_PASSED_OFFSET).cast())
  }
  #[doc = "source-name: _timesPassed"]
  pub unsafe fn set__times_passed(&mut self, value: [*const core::ffi::c_char; 130]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TIMES_PASSED_OFFSET).cast(),
      value
    );
  }
}
