// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct InventoryItemRef {
  #[doc = "source-name: Container"]
  pub container: crate::native::client::game::InventoryType,
  #[doc = "source-name: Slot"]
  pub slot: i16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Quantity"]
  pub quantity: i32
}
