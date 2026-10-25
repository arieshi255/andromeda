// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LinkedInventoryItem {
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem"]
  pub const INVENTORY_ITEM_OFFSET: usize = 0;
  #[doc = "source-name: InventoryItem"]
  pub unsafe fn inventory_item(&self) -> crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVENTORY_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: InventoryItem"]
  pub unsafe fn set_inventory_item(&mut self, value: crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INVENTORY_ITEM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: LinkedItemQuality"]
  pub const LINKED_ITEM_QUALITY_OFFSET: usize = 72;
  #[doc = "source-name: LinkedItemQuality"]
  pub unsafe fn linked_item_quality(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINKED_ITEM_QUALITY_OFFSET).cast())
  }
  #[doc = "source-name: LinkedItemQuality"]
  pub unsafe fn set_linked_item_quality(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LINKED_ITEM_QUALITY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_chat_log_members::linked_inventory_item_members::LinkedInventoryItemVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_chat_log_members::linked_inventory_item_members::LinkedInventoryItemVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem.Condition"]
  pub const BASE_INVENTORY_ITEM_CONDITION_OFFSET: usize = 26;
  #[doc = "source-name: InventoryItem.Condition"]
  pub unsafe fn base_inventory_item_condition_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM_CONDITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem.Container"]
  pub const BASE_INVENTORY_ITEM_CONTAINER_OFFSET: usize = 8;
  #[doc = "source-name: InventoryItem.Container"]
  pub unsafe fn base_inventory_item_container_ptr(&self) -> *const crate::native::client::game::InventoryType {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM_CONTAINER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem.CrafterContentId"]
  pub const BASE_INVENTORY_ITEM_CRAFTER_CONTENT_ID_OFFSET: usize = 32;
  #[doc = "source-name: InventoryItem.CrafterContentId"]
  pub unsafe fn base_inventory_item_crafter_content_id_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM_CRAFTER_CONTENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem.EventId"]
  pub const BASE_INVENTORY_ITEM_EVENT_ID_OFFSET: usize = 64;
  #[doc = "source-name: InventoryItem.EventId"]
  pub unsafe fn base_inventory_item_event_id_ptr(&self) -> *const crate::native::client::game::event::EventId {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM_EVENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem.Flags"]
  pub const BASE_INVENTORY_ITEM_FLAGS_OFFSET: usize = 28;
  #[doc = "source-name: InventoryItem.Flags"]
  pub unsafe fn base_inventory_item_flags_ptr(
    &self
  ) -> *const crate::native::client::game::inventory_item_members::ItemFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem.GlamourId"]
  pub const BASE_INVENTORY_ITEM_GLAMOUR_ID_OFFSET: usize = 60;
  #[doc = "source-name: InventoryItem.GlamourId"]
  pub unsafe fn base_inventory_item_glamour_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM_GLAMOUR_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem.IsSymbolic"]
  pub const BASE_INVENTORY_ITEM_IS_SYMBOLIC_OFFSET: usize = 14;
  #[doc = "source-name: InventoryItem.IsSymbolic"]
  pub unsafe fn base_inventory_item_is_symbolic_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM_IS_SYMBOLIC_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem.ItemId"]
  pub const BASE_INVENTORY_ITEM_ITEM_ID_OFFSET: usize = 16;
  #[doc = "source-name: InventoryItem.ItemId"]
  pub unsafe fn base_inventory_item_item_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM_ITEM_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem.LinkedInventoryType"]
  pub const BASE_INVENTORY_ITEM_LINKED_INVENTORY_TYPE_OFFSET: usize = 18;
  #[doc = "source-name: InventoryItem.LinkedInventoryType"]
  pub unsafe fn base_inventory_item_linked_inventory_type_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM_LINKED_INVENTORY_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem.LinkedItemSlot"]
  pub const BASE_INVENTORY_ITEM_LINKED_ITEM_SLOT_OFFSET: usize = 16;
  #[doc = "source-name: InventoryItem.LinkedItemSlot"]
  pub unsafe fn base_inventory_item_linked_item_slot_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM_LINKED_ITEM_SLOT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem.Quantity"]
  pub const BASE_INVENTORY_ITEM_QUANTITY_OFFSET: usize = 20;
  #[doc = "source-name: InventoryItem.Quantity"]
  pub unsafe fn base_inventory_item_quantity_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM_QUANTITY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem.Slot"]
  pub const BASE_INVENTORY_ITEM_SLOT_OFFSET: usize = 12;
  #[doc = "source-name: InventoryItem.Slot"]
  pub unsafe fn base_inventory_item_slot_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM_SLOT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem.SpiritbondOrCollectability"]
  pub const BASE_INVENTORY_ITEM_SPIRITBOND_OR_COLLECTABILITY_OFFSET: usize = 24;
  #[doc = "source-name: InventoryItem.SpiritbondOrCollectability"]
  pub unsafe fn base_inventory_item_spiritbond_or_collectability_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM_SPIRITBOND_OR_COLLECTABILITY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem.VirtualTable"]
  pub const BASE_INVENTORY_ITEM_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: InventoryItem.VirtualTable"]
  pub unsafe fn base_inventory_item_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::inventory_item_members::InventoryItemVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem._materia"]
  pub const BASE_INVENTORY_ITEM__MATERIA_OFFSET: usize = 40;
  #[doc = "source-name: InventoryItem._materia"]
  pub unsafe fn base_inventory_item__materia_ptr(&self) -> *const [u16; 5] {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM__MATERIA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem._materiaGrades"]
  pub const BASE_INVENTORY_ITEM__MATERIA_GRADES_OFFSET: usize = 50;
  #[doc = "source-name: InventoryItem._materiaGrades"]
  pub unsafe fn base_inventory_item__materia_grades_ptr(&self) -> *const [u8; 5] {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM__MATERIA_GRADES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkedInventoryItem {
  #[doc = "source-name: InventoryItem._stains"]
  pub const BASE_INVENTORY_ITEM__STAINS_OFFSET: usize = 55;
  #[doc = "source-name: InventoryItem._stains"]
  pub unsafe fn base_inventory_item__stains_ptr(&self) -> *const [u8; 2] {
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_ITEM__STAINS_OFFSET)
      .cast()
  }
}
