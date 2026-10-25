// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SellListEntry {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: ItemName"]
  pub item_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Quantity"]
  pub quantity: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: TotalPriceText"]
  pub total_price_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: UnitPriceText"]
  pub unit_price_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: InventorySlot"]
  pub inventory_slot: u16,
  pub __tail: [u8; 30]
}
