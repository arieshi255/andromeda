// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ShopItem {
  #[doc = "source-name: ItemName"]
  pub item_name: crate::native::client::system::string::Utf8String,
  pub __pad_0: [u8; 208],
  #[doc = "source-name: Qty"]
  pub qty: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Set"]
  pub set: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: CategoryIconId"]
  pub category_icon_id: u32,
  #[doc = "source-name: ItemIconId"]
  pub item_icon_id: u32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: ItemCount"]
  pub item_count: u32,
  #[doc = "source-name: OwnedItemCount"]
  pub owned_item_count: u32,
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: MaxStack"]
  pub max_stack: u32,
  pub __tail: [u8; 24]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ShopRetainerBuybackItem {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Quantity"]
  pub quantity: u32,
  pub __pad_0: [u8; 12],
  #[doc = "source-name: Price"]
  pub price: u32,
  pub __pad_1: [u8; 6],
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::game::inventory_item_members::ItemFlags,
  pub __pad_2: [u8; 3],
  #[doc = "source-name: _materia"]
  pub _materia: [u16; 5],
  pub __tail: [u8; 4]
}
