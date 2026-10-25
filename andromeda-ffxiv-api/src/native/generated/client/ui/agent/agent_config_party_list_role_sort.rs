// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentConfigPartyListRoleSort {
  pub __storage: [u8; 152]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigPartyListRoleSort {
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
impl AgentConfigPartyListRoleSort {
  #[doc = "source-name: HasChanges"]
  pub const HAS_CHANGES_OFFSET: usize = 48;
  #[doc = "source-name: HasChanges"]
  pub unsafe fn has_changes(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAS_CHANGES_OFFSET).cast())
  }
  #[doc = "source-name: HasChanges"]
  pub unsafe fn set_has_changes(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HAS_CHANGES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigPartyListRoleSort {
  #[doc = "source-name: SelectedItemIndex"]
  pub const SELECTED_ITEM_INDEX_OFFSET: usize = 44;
  #[doc = "source-name: SelectedItemIndex"]
  pub unsafe fn selected_item_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_ITEM_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedItemIndex"]
  pub unsafe fn set_selected_item_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_ITEM_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigPartyListRoleSort {
  #[doc = "source-name: SelectedRole"]
  pub const SELECTED_ROLE_OFFSET: usize = 40;
  #[doc = "source-name: SelectedRole"]
  pub unsafe fn selected_role(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_ROLE_OFFSET).cast())
  }
  #[doc = "source-name: SelectedRole"]
  pub unsafe fn set_selected_role(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_ROLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigPartyListRoleSort {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_config_party_list_role_sort_members::AgentConfigPartyListRoleSortVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_config_party_list_role_sort_members::AgentConfigPartyListRoleSortVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigPartyListRoleSort {
  #[doc = "source-name: YesNoAddonId"]
  pub const YES_NO_ADDON_ID_OFFSET: usize = 52;
  #[doc = "source-name: YesNoAddonId"]
  pub unsafe fn yes_no_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::YES_NO_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: YesNoAddonId"]
  pub unsafe fn set_yes_no_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::YES_NO_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigPartyListRoleSort {
  #[doc = "source-name: _dpsOrder"]
  pub const _DPS_ORDER_OFFSET: usize = 120;
  #[doc = "source-name: _dpsOrder"]
  pub unsafe fn _dps_order(&self) -> [u16; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DPS_ORDER_OFFSET).cast())
  }
  #[doc = "source-name: _dpsOrder"]
  pub unsafe fn set__dps_order(&mut self, value: [u16; 16]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DPS_ORDER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigPartyListRoleSort {
  #[doc = "source-name: _healerOrder"]
  pub const _HEALER_ORDER_OFFSET: usize = 88;
  #[doc = "source-name: _healerOrder"]
  pub unsafe fn _healer_order(&self) -> [u16; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_HEALER_ORDER_OFFSET).cast())
  }
  #[doc = "source-name: _healerOrder"]
  pub unsafe fn set__healer_order(&mut self, value: [u16; 16]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_HEALER_ORDER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigPartyListRoleSort {
  #[doc = "source-name: _tankOrder"]
  pub const _TANK_ORDER_OFFSET: usize = 56;
  #[doc = "source-name: _tankOrder"]
  pub unsafe fn _tank_order(&self) -> [u16; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TANK_ORDER_OFFSET).cast())
  }
  #[doc = "source-name: _tankOrder"]
  pub unsafe fn set__tank_order(&mut self, value: [u16; 16]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_TANK_ORDER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigPartyListRoleSort {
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
impl AgentConfigPartyListRoleSort {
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
impl AgentConfigPartyListRoleSort {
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
impl AgentConfigPartyListRoleSort {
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
impl AgentConfigPartyListRoleSort {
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
