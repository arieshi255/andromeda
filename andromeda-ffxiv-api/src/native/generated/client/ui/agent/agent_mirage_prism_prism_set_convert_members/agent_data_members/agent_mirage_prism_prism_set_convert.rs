// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct HandInItem {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: BitField1"]
  pub bit_field1: u32,
  #[doc = "source-name: BitField2"]
  pub bit_field2: u32,
  #[doc = "source-name: Container"]
  pub container: crate::native::client::game::InventoryType,
  #[doc = "source-name: Slot"]
  pub slot: u32,
  #[doc = "source-name: IsLoaded"]
  pub is_loaded: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ItemSet {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: SlotUnlockMask"]
  pub slot_unlock_mask: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ItemSetItem {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: MirageStoreSetItemColumn"]
  pub mirage_store_set_item_column: u32,
  #[doc = "source-name: InventoryType"]
  pub inventory_type: crate::native::client::game::InventoryType,
  #[doc = "source-name: ArmouryInventoryType"]
  pub armoury_inventory_type: crate::native::client::game::InventoryType,
  #[doc = "source-name: Slot"]
  pub slot: u32,
  pub __tail: [u8; 12]
}
