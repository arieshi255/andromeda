// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct IndoorTerritoryAquariumData {
    pub __pad_0: [u8; 8],
    #[doc = "source-name: AquariumFishLookup"]
    pub aquarium_fish_lookup: crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_client_game_indoorterritory_indoorterritoryaquariumdata_aquariumfishentry,
    #[doc = "source-name: HousingObjectData"]
    pub housing_object_data: crate::native::client::game::housing_object_manager_members::HousingObjectData,
    pub __tail: [u8; 16],
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct IndoorTerritoryUIEventListener {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IndoorTerritoryUIEventListener {
  #[doc = "source-name: AddonId"]
  pub const ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AddonId"]
  pub unsafe fn addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: AddonId"]
  pub unsafe fn set_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADDON_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IndoorTerritoryUIEventListener {
  #[doc = "source-name: AtkEventInterface"]
  pub const ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn atk_event_interface(
    &self
  ) -> crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventInterface"]
  pub unsafe fn set_atk_event_interface(
    &mut self,
    value: crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IndoorTerritoryUIEventListener {
  #[doc = "source-name: IndoorTerritory"]
  pub const INDOOR_TERRITORY_OFFSET: usize = 16;
  #[doc = "source-name: IndoorTerritory"]
  pub unsafe fn indoor_territory(&self) -> *mut crate::native::client::game::IndoorTerritory {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INDOOR_TERRITORY_OFFSET).cast())
  }
  #[doc = "source-name: IndoorTerritory"]
  pub unsafe fn set_indoor_territory(&mut self, value: *mut crate::native::client::game::IndoorTerritory) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INDOOR_TERRITORY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IndoorTerritoryUIEventListener {
  #[doc = "source-name: InventoryItem"]
  pub const INVENTORY_ITEM_OFFSET: usize = 24;
  #[doc = "source-name: InventoryItem"]
  pub unsafe fn inventory_item(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVENTORY_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: InventoryItem"]
  pub unsafe fn set_inventory_item(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INVENTORY_ITEM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IndoorTerritoryUIEventListener {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::indoor_territory_members::indoor_territory_ui_event_listener_members::IndoorTerritoryUIEventListenerVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::indoor_territory_members::indoor_territory_ui_event_listener_members::IndoorTerritoryUIEventListenerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IndoorTerritoryUIEventListener {
  #[doc = "source-name: AtkEventInterface.VirtualTable"]
  pub const BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventInterface.VirtualTable"]  pub unsafe fn base_atk_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::component::gui::atk_module_interface_members::atk_event_interface_members::AtkEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
