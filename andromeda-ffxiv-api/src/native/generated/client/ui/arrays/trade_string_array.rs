// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TradeStringArray {
  pub __storage: [u8; 176]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeStringArray {
  #[doc = "source-name: OwnName"]
  pub const OWN_NAME_OFFSET: usize = 80;
  #[doc = "source-name: OwnName"]
  pub unsafe fn own_name(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWN_NAME_OFFSET).cast())
  }
  #[doc = "source-name: OwnName"]
  pub unsafe fn set_own_name(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OWN_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeStringArray {
  #[doc = "source-name: TradePartnerName"]
  pub const TRADE_PARTNER_NAME_OFFSET: usize = 88;
  #[doc = "source-name: TradePartnerName"]
  pub unsafe fn trade_partner_name(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRADE_PARTNER_NAME_OFFSET).cast())
  }
  #[doc = "source-name: TradePartnerName"]
  pub unsafe fn set_trade_partner_name(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TRADE_PARTNER_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 22] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 22]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TradeStringArray {
  #[doc = "source-name: _itemNames"]
  pub const _ITEM_NAMES_OFFSET: usize = 0;
  #[doc = "source-name: _itemNames"]
  pub unsafe fn _item_names(&self) -> [*const core::ffi::c_char; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEM_NAMES_OFFSET).cast())
  }
  #[doc = "source-name: _itemNames"]
  pub unsafe fn set__item_names(&mut self, value: [*const core::ffi::c_char; 10]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEM_NAMES_OFFSET).cast(), value);
  }
}
