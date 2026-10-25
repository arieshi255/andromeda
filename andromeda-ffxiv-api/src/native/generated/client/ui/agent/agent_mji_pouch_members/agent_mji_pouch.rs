// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct PouchIndexInfo {
  #[doc = "source-name: CurrentIndex"]
  pub current_index: i32,
  #[doc = "source-name: MaxIndex"]
  pub max_index: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PouchInventoryData {
  pub __storage: [u8; 1016]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PouchInventoryData {
  #[doc = "source-name: Inventory"]
  pub const INVENTORY_OFFSET: usize = 160;
  #[doc = "source-name: Inventory"]
  pub unsafe fn inventory(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmjipouch_pouchinventoryitem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVENTORY_OFFSET).cast())
  }
  #[doc = "source-name: Inventory"]
  pub unsafe fn set_inventory(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmjipouch_pouchinventoryitem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INVENTORY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PouchInventoryData {
  #[doc = "source-name: InventoryNames"]
  pub const INVENTORY_NAMES_OFFSET: usize = 304;
  #[doc = "source-name: InventoryNames"]
  pub unsafe fn inventory_names(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_string_utf8string {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVENTORY_NAMES_OFFSET).cast())
  }
  #[doc = "source-name: InventoryNames"]
  pub unsafe fn set_inventory_names(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_string_utf8string
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INVENTORY_NAMES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PouchInventoryData {
  #[doc = "source-name: ItemPouchItems"]
  pub const ITEM_POUCH_ITEMS_OFFSET: usize = 280;
  #[doc = "source-name: ItemPouchItems"]
  pub unsafe fn item_pouch_items(&self) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjipouch_pouchinventoryitem{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_POUCH_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: ItemPouchItems"]
  pub unsafe fn set_item_pouch_items(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjipouch_pouchinventoryitem
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ITEM_POUCH_ITEMS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PouchInventoryData {
  #[doc = "source-name: MJIItemPouchItemCount"]
  pub const MJI_ITEM_POUCH_ITEM_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: MJIItemPouchItemCount"]
  pub unsafe fn mji_item_pouch_item_count(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MJI_ITEM_POUCH_ITEM_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MJIItemPouchItemCount"]
  pub unsafe fn set_mji_item_pouch_item_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MJI_ITEM_POUCH_ITEM_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PouchInventoryData {
  #[doc = "source-name: Materials"]
  pub const MATERIALS_OFFSET: usize = 184;
  #[doc = "source-name: Materials"]
  pub unsafe fn materials(&self) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjipouch_pouchinventoryitem{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIALS_OFFSET).cast())
  }
  #[doc = "source-name: Materials"]
  pub unsafe fn set_materials(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjipouch_pouchinventoryitem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MATERIALS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PouchInventoryData {
  #[doc = "source-name: Produce"]
  pub const PRODUCE_OFFSET: usize = 208;
  #[doc = "source-name: Produce"]
  pub unsafe fn produce(&self) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjipouch_pouchinventoryitem{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PRODUCE_OFFSET).cast())
  }
  #[doc = "source-name: Produce"]
  pub unsafe fn set_produce(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjipouch_pouchinventoryitem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PRODUCE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PouchInventoryData {
  #[doc = "source-name: StockStores"]
  pub const STOCK_STORES_OFFSET: usize = 232;
  #[doc = "source-name: StockStores"]
  pub unsafe fn stock_stores(&self) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjipouch_pouchinventoryitem{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STOCK_STORES_OFFSET).cast())
  }
  #[doc = "source-name: StockStores"]
  pub unsafe fn set_stock_stores(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjipouch_pouchinventoryitem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STOCK_STORES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PouchInventoryData {
  #[doc = "source-name: Tools"]
  pub const TOOLS_OFFSET: usize = 256;
  #[doc = "source-name: Tools"]
  pub unsafe fn tools(&self) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjipouch_pouchinventoryitem{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOOLS_OFFSET).cast())
  }
  #[doc = "source-name: Tools"]
  pub unsafe fn set_tools(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjipouch_pouchinventoryitem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TOOLS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PouchInventoryData {
  #[doc = "source-name: _inventories"]
  pub const _INVENTORIES_OFFSET: usize = 184;
  #[doc = "source-name: _inventories"]
  pub unsafe fn _inventories(&self) -> [crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjipouch_pouchinventoryitem; 4]{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_INVENTORIES_OFFSET).cast())
  }
  #[doc = "source-name: _inventories"]
  pub unsafe fn set__inventories(
    &mut self,
    value: [crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjipouch_pouchinventoryitem; 4]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_INVENTORIES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PouchInventoryData {
  #[doc = "source-name: _materialAllocation"]
  pub const _MATERIAL_ALLOCATION_OFFSET: usize = 336;
  #[doc = "source-name: _materialAllocation"]
  pub unsafe fn _material_allocation(
    &self
  ) -> [crate::native::client::ui::agent::agent_mji_craft_schedule_members::MaterialAllocationEntry; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MATERIAL_ALLOCATION_OFFSET).cast())
  }
  #[doc = "source-name: _materialAllocation"]
  pub unsafe fn set__material_allocation(
    &mut self,
    value: [crate::native::client::ui::agent::agent_mji_craft_schedule_members::MaterialAllocationEntry; 3]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_MATERIAL_ALLOCATION_OFFSET)
        .cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PouchInventoryItem {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: RowId"]
  pub row_id: u32,
  #[doc = "source-name: StackSize"]
  pub stack_size: i32,
  #[doc = "source-name: MaxStackSize"]
  pub max_stack_size: i32,
  #[doc = "source-name: InventoryIndex"]
  pub inventory_index: u8,
  #[doc = "source-name: ItemCategory"]
  pub item_category: u8,
  #[doc = "source-name: SortIndex"]
  pub sort_index: u8,
  #[doc = "source-name: MjiGatheringItemRowId"]
  pub mji_gathering_item_row_id: u8,
  #[doc = "source-name: IsUndiscovered"]
  pub is_undiscovered: u8,
  pub __pad_0: [u8; 7],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String
}
