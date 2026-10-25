// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Item {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: RequiredQuantity"]
  pub required_quantity: i32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: ItemName"]
  pub item_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: WantHQ"]
  pub want_hq: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: _wantMateriaIds"]
  pub _want_materia_ids: [u16; 5],
  #[doc = "source-name: _wantMateriaGrades"]
  pub _want_materia_grades: [u8; 5],
  #[doc = "source-name: WantMateriaFilledSlots"]
  pub want_materia_filled_slots: u8,
  #[doc = "source-name: MinCollectibility"]
  pub min_collectibility: u16,
  #[doc = "source-name: WantCollectible"]
  pub want_collectible: u8,
  #[doc = "source-name: Stackable"]
  pub stackable: u8,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct ItemRequests {
  pub __storage: [u8; 728]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemRequests {
  #[doc = "source-name: Count"]
  pub const COUNT_OFFSET: usize = 0;
  #[doc = "source-name: Count"]
  pub unsafe fn count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COUNT_OFFSET).cast())
  }
  #[doc = "source-name: Count"]
  pub unsafe fn set_count(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemRequests {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 8;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(&self) -> [crate::native::client::game::ui::npc_trade_members::Item; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(&mut self, value: [crate::native::client::game::ui::npc_trade_members::Item; 5]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}
