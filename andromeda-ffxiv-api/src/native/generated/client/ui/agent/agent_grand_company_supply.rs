// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentGrandCompanySupply {
  pub __storage: [u8; 152]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGrandCompanySupply {
  #[doc = "source-name: AgentInterface"]
  pub const AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn agent_interface(&self) -> crate::native::client::ui::agent::AgentInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn set_agent_interface(&mut self, value: crate::native::client::ui::agent::AgentInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGrandCompanySupply {
  #[doc = "source-name: ItemArray"]
  pub const ITEM_ARRAY_OFFSET: usize = 104;
  #[doc = "source-name: ItemArray"]
  pub unsafe fn item_array(&self) -> *mut crate::native::client::ui::agent::GrandCompanyItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_ARRAY_OFFSET).cast())
  }
  #[doc = "source-name: ItemArray"]
  pub unsafe fn set_item_array(&mut self, value: *mut crate::native::client::ui::agent::GrandCompanyItem) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_ARRAY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGrandCompanySupply {
  #[doc = "source-name: NumItems"]
  pub const NUM_ITEMS_OFFSET: usize = 120;
  #[doc = "source-name: NumItems"]
  pub unsafe fn num_items(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: NumItems"]
  pub unsafe fn set_num_items(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NUM_ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGrandCompanySupply {
  #[doc = "source-name: SelectedTab"]
  pub const SELECTED_TAB_OFFSET: usize = 144;
  #[doc = "source-name: SelectedTab"]
  pub unsafe fn selected_tab(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_TAB_OFFSET).cast())
  }
  #[doc = "source-name: SelectedTab"]
  pub unsafe fn set_selected_tab(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SELECTED_TAB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGrandCompanySupply {
  #[doc = "source-name: SupplyProvisioningData"]
  pub const SUPPLY_PROVISIONING_DATA_OFFSET: usize = 96;
  #[doc = "source-name: SupplyProvisioningData"]
  pub unsafe fn supply_provisioning_data(&self) -> *mut crate::native::client::ui::agent::SupplyProvisioningData {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SUPPLY_PROVISIONING_DATA_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SupplyProvisioningData"]
  pub unsafe fn set_supply_provisioning_data(
    &mut self,
    value: *mut crate::native::client::ui::agent::SupplyProvisioningData
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SUPPLY_PROVISIONING_DATA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGrandCompanySupply {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_grand_company_supply_members::AgentGrandCompanySupplyVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_grand_company_supply_members::AgentGrandCompanySupplyVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGrandCompanySupply {
  #[doc = "source-name: AgentInterface.AddonId"]
  pub const BASE_AGENT_INTERFACE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentInterface.AddonId"]
  pub unsafe fn base_agent_interface_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGrandCompanySupply {
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub const BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub unsafe fn base_agent_interface_atk_event_interface_ptr(
    &self
  ) -> *const crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGrandCompanySupply {
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub const BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub unsafe fn base_agent_interface_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGrandCompanySupply {
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub const BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub unsafe fn base_agent_interface_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGrandCompanySupply {
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub const BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub unsafe fn base_agent_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_interface_members::AgentInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GrandCompanyItem {
  #[doc = "source-name: ItemName"]
  pub item_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Inventory"]
  pub inventory: crate::native::client::game::InventoryType,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: ExpReward"]
  pub exp_reward: i32,
  #[doc = "source-name: SealReward"]
  pub seal_reward: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: NumPossessed"]
  pub num_possessed: i32,
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: Position"]
  pub position: i32,
  #[doc = "source-name: NumRequested"]
  pub num_requested: i32,
  #[doc = "source-name: ItemLevel"]
  pub item_level: i16,
  #[doc = "source-name: ItemUiCategory"]
  pub item_ui_category: u8,
  #[doc = "source-name: Slot"]
  pub slot: u8,
  pub __pad_3: [u8; 2],
  #[doc = "source-name: TurnInAvailable"]
  pub turn_in_available: u8,
  #[doc = "source-name: Bonus"]
  pub bonus: u8,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct SupplyProvisioningData {
  pub __storage: [u8; 1936]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SupplyProvisioningData {
  #[doc = "source-name: _provisioningData"]
  pub const _PROVISIONING_DATA_OFFSET: usize = 1408;
  #[doc = "source-name: _provisioningData"]
  pub unsafe fn _provisioning_data(&self) -> [crate::native::client::ui::agent::SupplyProvisioningItem; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PROVISIONING_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _provisioningData"]
  pub unsafe fn set__provisioning_data(
    &mut self,
    value: [crate::native::client::ui::agent::SupplyProvisioningItem; 3]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PROVISIONING_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SupplyProvisioningData {
  #[doc = "source-name: _supplyData"]
  pub const _SUPPLY_DATA_OFFSET: usize = 64;
  #[doc = "source-name: _supplyData"]
  pub unsafe fn _supply_data(&self) -> [crate::native::client::ui::agent::SupplyProvisioningItem; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SUPPLY_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _supplyData"]
  pub unsafe fn set__supply_data(&mut self, value: [crate::native::client::ui::agent::SupplyProvisioningItem; 8]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SUPPLY_DATA_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SupplyProvisioningItem {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: ExpReward"]
  pub exp_reward: i32,
  #[doc = "source-name: SealReward"]
  pub seal_reward: i32,
  pub __pad_0: [u8; 14],
  #[doc = "source-name: NumRequested"]
  pub num_requested: u8,
  pub __pad_1: [u8; 13],
  #[doc = "source-name: ItemName"]
  pub item_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ItemCategoryIconId"]
  pub item_category_icon_id: u32,
  pub __tail: [u8; 20]
}
