// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ItemResult {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Count"]
  pub count: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PurifyItem {
  #[doc = "source-name: Inventory"]
  pub inventory: crate::native::client::game::InventoryType,
  #[doc = "source-name: Slot"]
  pub slot: i32,
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Collectability"]
  pub collectability: u16,
  pub __tail: [u8; 6]
}
