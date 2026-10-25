// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MaterializeEntry {
  #[doc = "source-name: Item"]
  pub item: *mut crate::native::client::game::InventoryItem,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: ItemLevel"]
  pub item_level: i16,
  #[doc = "source-name: Spiritbond"]
  pub spiritbond: i16,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: Index"]
  pub index: i16,
  pub __tail: [u8; 4]
}
