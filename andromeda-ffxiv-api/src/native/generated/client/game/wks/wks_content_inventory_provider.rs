// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WKSContentInventoryProvider {
  pub __storage: [u8; 168]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryProvider {
  #[doc = "source-name: ContentInventoryProvider"]
  pub const CONTENT_INVENTORY_PROVIDER_OFFSET: usize = 0;
  #[doc = "source-name: ContentInventoryProvider"]
  pub unsafe fn content_inventory_provider(&self) -> crate::native::client::game::ContentInventoryProvider {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTENT_INVENTORY_PROVIDER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContentInventoryProvider"]
  pub unsafe fn set_content_inventory_provider(
    &mut self,
    value: crate::native::client::game::ContentInventoryProvider
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTENT_INVENTORY_PROVIDER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryProvider {
  #[doc = "source-name: Cosmopouch1"]
  pub const COSMOPOUCH1_OFFSET: usize = 40;
  #[doc = "source-name: Cosmopouch1"]
  pub unsafe fn cosmopouch1(&self) -> crate::native::client::game::wks::WKSContentInventoryContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COSMOPOUCH1_OFFSET).cast())
  }
  #[doc = "source-name: Cosmopouch1"]
  pub unsafe fn set_cosmopouch1(&mut self, value: crate::native::client::game::wks::WKSContentInventoryContainer) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COSMOPOUCH1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryProvider {
  #[doc = "source-name: Cosmopouch2"]
  pub const COSMOPOUCH2_OFFSET: usize = 104;
  #[doc = "source-name: Cosmopouch2"]
  pub unsafe fn cosmopouch2(&self) -> crate::native::client::game::wks::WKSContentInventoryContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COSMOPOUCH2_OFFSET).cast())
  }
  #[doc = "source-name: Cosmopouch2"]
  pub unsafe fn set_cosmopouch2(&mut self, value: crate::native::client::game::wks::WKSContentInventoryContainer) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COSMOPOUCH2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryProvider {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::wks::wks_content_inventory_provider_members::WKSContentInventoryProviderVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::wks::wks_content_inventory_provider_members::WKSContentInventoryProviderVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryProvider {
  #[doc = "source-name: ContentInventoryProvider.ItemIdInventoryItemMapping"]
  pub const BASE_CONTENT_INVENTORY_PROVIDER_ITEM_ID_INVENTORY_ITEM_MAPPING_OFFSET: usize = 16;
  #[doc = "source-name: ContentInventoryProvider.ItemIdInventoryItemMapping"]
  pub unsafe fn base_content_inventory_provider_item_id_inventory_item_mapping_ptr(
    &self
  ) -> *const crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_client_game_inventorytype {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_PROVIDER_ITEM_ID_INVENTORY_ITEM_MAPPING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryProvider {
  #[doc = "source-name: ContentInventoryProvider.SlotCount"]
  pub const BASE_CONTENT_INVENTORY_PROVIDER_SLOT_COUNT_OFFSET: usize = 32;
  #[doc = "source-name: ContentInventoryProvider.SlotCount"]
  pub unsafe fn base_content_inventory_provider_slot_count_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_PROVIDER_SLOT_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSContentInventoryProvider {
  #[doc = "source-name: ContentInventoryProvider.VirtualTable"]
  pub const BASE_CONTENT_INVENTORY_PROVIDER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ContentInventoryProvider.VirtualTable"]
  pub unsafe fn base_content_inventory_provider_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::content_inventory_provider_members::ContentInventoryProviderVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_INVENTORY_PROVIDER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
