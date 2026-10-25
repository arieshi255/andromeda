// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SelectableItem {
  #[doc = "source-name: ItemCache"]
  pub item_cache: *mut crate::native::client::ui::rapture_atk_module_members::ItemCache,
  #[doc = "source-name: InventoryType"]
  pub inventory_type: crate::native::client::game::InventoryType,
  #[doc = "source-name: InventorySlot"]
  pub inventory_slot: u16,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SelectedItem {
  #[doc = "source-name: InventoryType"]
  pub inventory_type: crate::native::client::game::InventoryType,
  #[doc = "source-name: InventorySlot"]
  pub inventory_slot: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  pub __tail: [u8; 4]
}
