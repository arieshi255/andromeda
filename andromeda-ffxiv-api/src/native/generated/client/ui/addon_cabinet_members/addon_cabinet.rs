// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ItemSlot {
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Unk68"]
  pub unk68: u32,
  #[doc = "source-name: InventorySlotIndex"]
  pub inventory_slot_index: u32,
  #[doc = "source-name: InventoryContainerType"]
  pub inventory_container_type: u32,
  #[doc = "source-name: ItemsArrayIndex"]
  pub items_array_index: u32,
  #[doc = "source-name: ConditionNormalized"]
  pub condition_normalized: f32,
  pub __tail: [u8; 4]
}
