// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct InventoryOperation {
  #[doc = "source-name: IsEmpty"]
  pub is_empty: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: ContextId"]
  pub context_id: u32,
  #[doc = "source-name: Type"]
  pub type_: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: SourceInventoryType"]
  pub source_inventory_type: crate::native::client::game::InventoryType,
  #[doc = "source-name: SourceInventorySlot"]
  pub source_inventory_slot: i16,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: SourceItemQuantity"]
  pub source_item_quantity: i32,
  #[doc = "source-name: SourceItemId"]
  pub source_item_id: u32,
  pub __pad_3: [u8; 4],
  #[doc = "source-name: DestinationInventoryType"]
  pub destination_inventory_type: crate::native::client::game::InventoryType,
  #[doc = "source-name: DestinationInventorySlot"]
  pub destination_inventory_slot: i16,
  pub __pad_4: [u8; 2],
  #[doc = "source-name: DestinationItemQuantity"]
  pub destination_item_quantity: i32,
  #[doc = "source-name: DestinationItemId"]
  pub destination_item_id: u32,
  #[doc = "source-name: Unk34"]
  pub unk34: u8,
  #[doc = "source-name: Unk35"]
  pub unk35: u8,
  #[doc = "source-name: Unk36"]
  pub unk36: u8,
  #[doc = "source-name: Unk37"]
  pub unk37: u8,
  #[doc = "source-name: Unk38"]
  pub unk38: u32
}
