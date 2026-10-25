// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct InventoryNumberArray {
  pub __storage: [u8; 5404]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryNumberArray {
  #[doc = "source-name: _crystals"]
  pub const _CRYSTALS_OFFSET: usize = 5168;
  #[doc = "source-name: _crystals"]
  pub unsafe fn _crystals(
    &self
  ) -> [crate::native::client::ui::arrays::inventory_number_array_members::InventoryCrystalNumberArray; 18] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CRYSTALS_OFFSET).cast())
  }
  #[doc = "source-name: _crystals"]
  pub unsafe fn set__crystals(
    &mut self,
    value: [crate::native::client::ui::arrays::inventory_number_array_members::InventoryCrystalNumberArray; 18]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_CRYSTALS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 1351] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 1351]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryNumberArray {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 0;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(
    &self
  ) -> [crate::native::client::ui::arrays::inventory_number_array_members::InventoryItemNumberArray; 140] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(
    &mut self,
    value: [crate::native::client::ui::arrays::inventory_number_array_members::InventoryItemNumberArray; 140]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryNumberArray {
  #[doc = "source-name: _keyItems"]
  pub const _KEY_ITEMS_OFFSET: usize = 3360;
  #[doc = "source-name: _keyItems"]
  pub unsafe fn _key_items(
    &self
  ) -> [crate::native::client::ui::arrays::inventory_number_array_members::InventoryKeyItemNumberArray; 124] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_KEY_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _keyItems"]
  pub unsafe fn set__key_items(
    &mut self,
    value: [crate::native::client::ui::arrays::inventory_number_array_members::InventoryKeyItemNumberArray; 124]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_KEY_ITEMS_OFFSET).cast(), value);
  }
}
