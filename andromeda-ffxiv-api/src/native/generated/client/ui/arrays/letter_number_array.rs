// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct LetterNumberArray {
  pub __storage: [u8; 584]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterNumberArray {
  #[doc = "source-name: AttatchedGilAmount"]
  pub const ATTATCHED_GIL_AMOUNT_OFFSET: usize = 560;
  #[doc = "source-name: AttatchedGilAmount"]
  pub unsafe fn attatched_gil_amount(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTATCHED_GIL_AMOUNT_OFFSET).cast())
  }
  #[doc = "source-name: AttatchedGilAmount"]
  pub unsafe fn set_attatched_gil_amount(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATTATCHED_GIL_AMOUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterNumberArray {
  #[doc = "source-name: CanSpeedUpStoreProcess"]
  pub const CAN_SPEED_UP_STORE_PROCESS_OFFSET: usize = 540;
  #[doc = "source-name: CanSpeedUpStoreProcess"]
  pub unsafe fn can_speed_up_store_process(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CAN_SPEED_UP_STORE_PROCESS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CanSpeedUpStoreProcess"]
  pub unsafe fn set_can_speed_up_store_process(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CAN_SPEED_UP_STORE_PROCESS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterNumberArray {
  #[doc = "source-name: ClientAcquiringLetters"]
  pub const CLIENT_ACQUIRING_LETTERS_OFFSET: usize = 552;
  #[doc = "source-name: ClientAcquiringLetters"]
  pub unsafe fn client_acquiring_letters(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CLIENT_ACQUIRING_LETTERS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ClientAcquiringLetters"]
  pub unsafe fn set_client_acquiring_letters(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CLIENT_ACQUIRING_LETTERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterNumberArray {
  #[doc = "source-name: ClientOccupiedSendingLetter"]
  pub const CLIENT_OCCUPIED_SENDING_LETTER_OFFSET: usize = 544;
  #[doc = "source-name: ClientOccupiedSendingLetter"]
  pub unsafe fn client_occupied_sending_letter(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CLIENT_OCCUPIED_SENDING_LETTER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ClientOccupiedSendingLetter"]
  pub unsafe fn set_client_occupied_sending_letter(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CLIENT_OCCUPIED_SENDING_LETTER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterNumberArray {
  #[doc = "source-name: LettersFromGameMasters"]
  pub const LETTERS_FROM_GAME_MASTERS_OFFSET: usize = 524;
  #[doc = "source-name: LettersFromGameMasters"]
  pub unsafe fn letters_from_game_masters(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LETTERS_FROM_GAME_MASTERS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LettersFromGameMasters"]
  pub unsafe fn set_letters_from_game_masters(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LETTERS_FROM_GAME_MASTERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterNumberArray {
  #[doc = "source-name: LettersFromStore"]
  pub const LETTERS_FROM_STORE_OFFSET: usize = 528;
  #[doc = "source-name: LettersFromStore"]
  pub unsafe fn letters_from_store(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LETTERS_FROM_STORE_OFFSET).cast())
  }
  #[doc = "source-name: LettersFromStore"]
  pub unsafe fn set_letters_from_store(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LETTERS_FROM_STORE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterNumberArray {
  #[doc = "source-name: LettersInMailbox"]
  pub const LETTERS_IN_MAILBOX_OFFSET: usize = 520;
  #[doc = "source-name: LettersInMailbox"]
  pub unsafe fn letters_in_mailbox(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LETTERS_IN_MAILBOX_OFFSET).cast())
  }
  #[doc = "source-name: LettersInMailbox"]
  pub unsafe fn set_letters_in_mailbox(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LETTERS_IN_MAILBOX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterNumberArray {
  #[doc = "source-name: UnclaimedGoods"]
  pub const UNCLAIMED_GOODS_OFFSET: usize = 532;
  #[doc = "source-name: UnclaimedGoods"]
  pub unsafe fn unclaimed_goods(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNCLAIMED_GOODS_OFFSET).cast())
  }
  #[doc = "source-name: UnclaimedGoods"]
  pub unsafe fn set_unclaimed_goods(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNCLAIMED_GOODS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterNumberArray {
  #[doc = "source-name: _allLetters"]
  pub const _ALL_LETTERS_OFFSET: usize = 0;
  #[doc = "source-name: _allLetters"]
  pub unsafe fn _all_letters(
    &self
  ) -> [crate::native::client::ui::arrays::letter_number_array_members::LetterLetterNumberArray; 130] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ALL_LETTERS_OFFSET).cast())
  }
  #[doc = "source-name: _allLetters"]
  pub unsafe fn set__all_letters(
    &mut self,
    value: [crate::native::client::ui::arrays::letter_number_array_members::LetterLetterNumberArray; 130]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ALL_LETTERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterNumberArray {
  #[doc = "source-name: _attatchedItemIds"]
  pub const _ATTATCHED_ITEM_IDS_OFFSET: usize = 564;
  #[doc = "source-name: _attatchedItemIds"]
  pub unsafe fn _attatched_item_ids(&self) -> [i32; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ATTATCHED_ITEM_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _attatchedItemIds"]
  pub unsafe fn set__attatched_item_ids(&mut self, value: [i32; 5]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_ATTATCHED_ITEM_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 146] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 146]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterNumberArray {
  #[doc = "source-name: _friendLetters"]
  pub const _FRIEND_LETTERS_OFFSET: usize = 0;
  #[doc = "source-name: _friendLetters"]
  pub unsafe fn _friend_letters(
    &self
  ) -> [crate::native::client::ui::arrays::letter_number_array_members::LetterLetterNumberArray; 100] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FRIEND_LETTERS_OFFSET).cast())
  }
  #[doc = "source-name: _friendLetters"]
  pub unsafe fn set__friend_letters(
    &mut self,
    value: [crate::native::client::ui::arrays::letter_number_array_members::LetterLetterNumberArray; 100]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_FRIEND_LETTERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterNumberArray {
  #[doc = "source-name: _gmLetters"]
  pub const _GM_LETTERS_OFFSET: usize = 480;
  #[doc = "source-name: _gmLetters"]
  pub unsafe fn _gm_letters(
    &self
  ) -> [crate::native::client::ui::arrays::letter_number_array_members::LetterLetterNumberArray; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_GM_LETTERS_OFFSET).cast())
  }
  #[doc = "source-name: _gmLetters"]
  pub unsafe fn set__gm_letters(
    &mut self,
    value: [crate::native::client::ui::arrays::letter_number_array_members::LetterLetterNumberArray; 10]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_GM_LETTERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LetterNumberArray {
  #[doc = "source-name: _storeLetters"]
  pub const _STORE_LETTERS_OFFSET: usize = 400;
  #[doc = "source-name: _storeLetters"]
  pub unsafe fn _store_letters(
    &self
  ) -> [crate::native::client::ui::arrays::letter_number_array_members::LetterLetterNumberArray; 20] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_STORE_LETTERS_OFFSET).cast())
  }
  #[doc = "source-name: _storeLetters"]
  pub unsafe fn set__store_letters(
    &mut self,
    value: [crate::native::client::ui::arrays::letter_number_array_members::LetterLetterNumberArray; 20]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_STORE_LETTERS_OFFSET).cast(),
      value
    );
  }
}
