// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WKSContentInventoryItem {
  pub __storage: [u8; 96]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: ContentInventoryItem"]
  pub const CONTENT_INVENTORY_ITEM_OFFSET: usize = 0;
  #[doc = "source-name: ContentInventoryItem"]
  pub unsafe fn content_inventory_item(&self) -> crate::native::client::game::ContentInventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_INVENTORY_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: ContentInventoryItem"]
  pub unsafe fn set_content_inventory_item(&mut self, value: crate::native::client::game::ContentInventoryItem) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTENT_INVENTORY_ITEM_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::wks::wks_content_inventory_item_members::WKSContentInventoryItemVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: WKSInventoryType"]
  pub const WKS_INVENTORY_TYPE_OFFSET: usize = 72;
  #[doc = "source-name: WKSInventoryType"]
  pub unsafe fn wks_inventory_type(&self) -> crate::native::client::game::InventoryType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WKS_INVENTORY_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: WKSInventoryType"]
  pub unsafe fn set_wks_inventory_type(&mut self, value: crate::native::client::game::InventoryType) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WKS_INVENTORY_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: WKSItemCollectability"]
  pub const WKS_ITEM_COLLECTABILITY_OFFSET: usize = 88;
  #[doc = "source-name: WKSItemCollectability"]
  pub unsafe fn wks_item_collectability(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WKS_ITEM_COLLECTABILITY_OFFSET).cast())
  }
  #[doc = "source-name: WKSItemCollectability"]
  pub unsafe fn set_wks_item_collectability(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WKS_ITEM_COLLECTABILITY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: WKSItemFlags"]
  pub const WKS_ITEM_FLAGS_OFFSET: usize = 86;
  #[doc = "source-name: WKSItemFlags"]
  pub unsafe fn wks_item_flags(&self) -> crate::native::client::game::inventory_item_members::ItemFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WKS_ITEM_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: WKSItemFlags"]
  pub unsafe fn set_wks_item_flags(&mut self, value: crate::native::client::game::inventory_item_members::ItemFlags) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WKS_ITEM_FLAGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: WKSItemId"]
  pub const WKS_ITEM_ID_OFFSET: usize = 80;
  #[doc = "source-name: WKSItemId"]
  pub unsafe fn wks_item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WKS_ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: WKSItemId"]
  pub unsafe fn set_wks_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WKS_ITEM_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: WKSItemQuantity"]
  pub const WKS_ITEM_QUANTITY_OFFSET: usize = 84;
  #[doc = "source-name: WKSItemQuantity"]
  pub unsafe fn wks_item_quantity(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WKS_ITEM_QUANTITY_OFFSET).cast())
  }
  #[doc = "source-name: WKSItemQuantity"]
  pub unsafe fn set_wks_item_quantity(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WKS_ITEM_QUANTITY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: WKSItemSlot"]
  pub const WKS_ITEM_SLOT_OFFSET: usize = 76;
  #[doc = "source-name: WKSItemSlot"]
  pub unsafe fn wks_item_slot(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WKS_ITEM_SLOT_OFFSET).cast())
  }
  #[doc = "source-name: WKSItemSlot"]
  pub unsafe fn set_wks_item_slot(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WKS_ITEM_SLOT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: ContentInventoryItem.Condition"]
  pub const BASE_CONTENT_INVENTORY_ITEM_CONDITION_OFFSET: usize = 26;
  #[doc = "source-name: ContentInventoryItem.Condition"]
  pub unsafe fn base_content_inventory_item_condition_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_ITEM_CONDITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: ContentInventoryItem.Container"]
  pub const BASE_CONTENT_INVENTORY_ITEM_CONTAINER_OFFSET: usize = 8;
  #[doc = "source-name: ContentInventoryItem.Container"]
  pub unsafe fn base_content_inventory_item_container_ptr(&self) -> *const crate::native::client::game::InventoryType {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_ITEM_CONTAINER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: ContentInventoryItem.CrafterContentId"]
  pub const BASE_CONTENT_INVENTORY_ITEM_CRAFTER_CONTENT_ID_OFFSET: usize = 32;
  #[doc = "source-name: ContentInventoryItem.CrafterContentId"]
  pub unsafe fn base_content_inventory_item_crafter_content_id_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_ITEM_CRAFTER_CONTENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: ContentInventoryItem.EventId"]
  pub const BASE_CONTENT_INVENTORY_ITEM_EVENT_ID_OFFSET: usize = 64;
  #[doc = "source-name: ContentInventoryItem.EventId"]
  pub unsafe fn base_content_inventory_item_event_id_ptr(&self) -> *const crate::native::client::game::event::EventId {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_ITEM_EVENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: ContentInventoryItem.Flags"]
  pub const BASE_CONTENT_INVENTORY_ITEM_FLAGS_OFFSET: usize = 28;
  #[doc = "source-name: ContentInventoryItem.Flags"]
  pub unsafe fn base_content_inventory_item_flags_ptr(
    &self
  ) -> *const crate::native::client::game::inventory_item_members::ItemFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_ITEM_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: ContentInventoryItem.GlamourId"]
  pub const BASE_CONTENT_INVENTORY_ITEM_GLAMOUR_ID_OFFSET: usize = 60;
  #[doc = "source-name: ContentInventoryItem.GlamourId"]
  pub unsafe fn base_content_inventory_item_glamour_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_ITEM_GLAMOUR_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: ContentInventoryItem.InventoryItem"]
  pub const BASE_CONTENT_INVENTORY_ITEM_INVENTORY_ITEM_OFFSET: usize = 0;
  #[doc = "source-name: ContentInventoryItem.InventoryItem"]
  pub unsafe fn base_content_inventory_item_inventory_item_ptr(
    &self
  ) -> *const crate::native::client::game::InventoryItem {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_ITEM_INVENTORY_ITEM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: ContentInventoryItem.IsSymbolic"]
  pub const BASE_CONTENT_INVENTORY_ITEM_IS_SYMBOLIC_OFFSET: usize = 14;
  #[doc = "source-name: ContentInventoryItem.IsSymbolic"]
  pub unsafe fn base_content_inventory_item_is_symbolic_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_ITEM_IS_SYMBOLIC_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: ContentInventoryItem.ItemId"]
  pub const BASE_CONTENT_INVENTORY_ITEM_ITEM_ID_OFFSET: usize = 16;
  #[doc = "source-name: ContentInventoryItem.ItemId"]
  pub unsafe fn base_content_inventory_item_item_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_ITEM_ITEM_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: ContentInventoryItem.LinkedInventoryType"]
  pub const BASE_CONTENT_INVENTORY_ITEM_LINKED_INVENTORY_TYPE_OFFSET: usize = 18;
  #[doc = "source-name: ContentInventoryItem.LinkedInventoryType"]
  pub unsafe fn base_content_inventory_item_linked_inventory_type_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_ITEM_LINKED_INVENTORY_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: ContentInventoryItem.LinkedItemSlot"]
  pub const BASE_CONTENT_INVENTORY_ITEM_LINKED_ITEM_SLOT_OFFSET: usize = 16;
  #[doc = "source-name: ContentInventoryItem.LinkedItemSlot"]
  pub unsafe fn base_content_inventory_item_linked_item_slot_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_ITEM_LINKED_ITEM_SLOT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: ContentInventoryItem.Quantity"]
  pub const BASE_CONTENT_INVENTORY_ITEM_QUANTITY_OFFSET: usize = 20;
  #[doc = "source-name: ContentInventoryItem.Quantity"]
  pub unsafe fn base_content_inventory_item_quantity_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_ITEM_QUANTITY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: ContentInventoryItem.Slot"]
  pub const BASE_CONTENT_INVENTORY_ITEM_SLOT_OFFSET: usize = 12;
  #[doc = "source-name: ContentInventoryItem.Slot"]
  pub unsafe fn base_content_inventory_item_slot_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_ITEM_SLOT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: ContentInventoryItem.SpiritbondOrCollectability"]
  pub const BASE_CONTENT_INVENTORY_ITEM_SPIRITBOND_OR_COLLECTABILITY_OFFSET: usize = 24;
  #[doc = "source-name: ContentInventoryItem.SpiritbondOrCollectability"]
  pub unsafe fn base_content_inventory_item_spiritbond_or_collectability_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_ITEM_SPIRITBOND_OR_COLLECTABILITY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryItem {
  #[doc = "source-name: ContentInventoryItem.VirtualTable"]
  pub const BASE_CONTENT_INVENTORY_ITEM_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ContentInventoryItem.VirtualTable"]
  pub unsafe fn base_content_inventory_item_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::content_inventory_item_members::ContentInventoryItemVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_ITEM_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
