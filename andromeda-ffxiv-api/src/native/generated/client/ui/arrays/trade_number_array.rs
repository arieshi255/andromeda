// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct TradeNumberArray {
  pub __storage: [u8; 532]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeNumberArray {
  #[doc = "source-name: IsLockedIn"]
  pub const IS_LOCKED_IN_OFFSET: usize = 256;
  #[doc = "source-name: IsLockedIn"]
  pub unsafe fn is_locked_in(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_LOCKED_IN_OFFSET).cast())
  }
  #[doc = "source-name: IsLockedIn"]
  pub unsafe fn set_is_locked_in(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_LOCKED_IN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeNumberArray {
  #[doc = "source-name: OtherState"]
  pub const OTHER_STATE_OFFSET: usize = 252;
  #[doc = "source-name: OtherState"]
  pub unsafe fn other_state(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OTHER_STATE_OFFSET).cast())
  }
  #[doc = "source-name: OtherState"]
  pub unsafe fn set_other_state(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OTHER_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeNumberArray {
  #[doc = "source-name: ReceiveGilCount"]
  pub const RECEIVE_GIL_COUNT_OFFSET: usize = 244;
  #[doc = "source-name: ReceiveGilCount"]
  pub unsafe fn receive_gil_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECEIVE_GIL_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ReceiveGilCount"]
  pub unsafe fn set_receive_gil_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RECEIVE_GIL_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeNumberArray {
  #[doc = "source-name: SelfState"]
  pub const SELF_STATE_OFFSET: usize = 248;
  #[doc = "source-name: SelfState"]
  pub unsafe fn self_state(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELF_STATE_OFFSET).cast())
  }
  #[doc = "source-name: SelfState"]
  pub unsafe fn set_self_state(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SELF_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeNumberArray {
  #[doc = "source-name: SendGilCount"]
  pub const SEND_GIL_COUNT_OFFSET: usize = 240;
  #[doc = "source-name: SendGilCount"]
  pub unsafe fn send_gil_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEND_GIL_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: SendGilCount"]
  pub unsafe fn set_send_gil_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SEND_GIL_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 133] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 133]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeNumberArray {
  #[doc = "source-name: _itemData"]
  pub const _ITEM_DATA_OFFSET: usize = 0;
  #[doc = "source-name: _itemData"]
  pub unsafe fn _item_data(&self) -> [crate::native::client::ui::arrays::trade_number_array_members::TradeItem; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEM_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _itemData"]
  pub unsafe fn set__item_data(
    &mut self,
    value: [crate::native::client::ui::arrays::trade_number_array_members::TradeItem; 10]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEM_DATA_OFFSET).cast(), value);
  }
}
