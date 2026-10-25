// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ItemWrap {
  #[doc = "source-name: Item"]
  pub item: crate::native::client::game::InventoryItem,
  #[doc = "source-name: IsValid"]
  pub is_valid: u32,
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Quantity"]
  pub quantity: i32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: String"]
  pub string: crate::native::client::system::string::Utf8String,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct RewardWrap {
  pub __storage: [u8; 544]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardWrap {
  #[doc = "source-name: LimitedTimeBonus"]
  pub const LIMITED_TIME_BONUS_OFFSET: usize = 540;
  #[doc = "source-name: LimitedTimeBonus"]
  pub unsafe fn limited_time_bonus(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIMITED_TIME_BONUS_OFFSET).cast())
  }
  #[doc = "source-name: LimitedTimeBonus"]
  pub unsafe fn set_limited_time_bonus(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LIMITED_TIME_BONUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardWrap {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 0;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(&self) -> [crate::native::client::game::InventoryItem; 7] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(&mut self, value: [crate::native::client::game::InventoryItem; 7]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardWrap {
  #[doc = "source-name: _rewards"]
  pub const _REWARDS_OFFSET: usize = 504;
  #[doc = "source-name: _rewards"]
  pub unsafe fn _rewards(&self) -> [i32; 9] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_REWARDS_OFFSET).cast())
  }
  #[doc = "source-name: _rewards"]
  pub unsafe fn set__rewards(&mut self, value: [i32; 9]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_REWARDS_OFFSET).cast(), value);
  }
}
