// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentRaidFinder {
  pub __storage: [u8; 9064]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRaidFinder {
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
impl AgentRaidFinder {
  #[doc = "source-name: InterfaceSub"]
  pub const INTERFACE_SUB_OFFSET: usize = 56;
  #[doc = "source-name: InterfaceSub"]
  pub unsafe fn interface_sub(&self) -> crate::native::client::ui::agent::AgentContentsFinderInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INTERFACE_SUB_OFFSET).cast())
  }
  #[doc = "source-name: InterfaceSub"]
  pub unsafe fn set_interface_sub(&mut self, value: crate::native::client::ui::agent::AgentContentsFinderInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INTERFACE_SUB_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRaidFinder {
  #[doc = "source-name: RewardsSub"]
  pub const REWARDS_SUB_OFFSET: usize = 2232;
  #[doc = "source-name: RewardsSub"]
  pub unsafe fn rewards_sub(&self) -> crate::native::client::ui::agent::AgentContentsFinderReward {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REWARDS_SUB_OFFSET).cast())
  }
  #[doc = "source-name: RewardsSub"]
  pub unsafe fn set_rewards_sub(&mut self, value: crate::native::client::ui::agent::AgentContentsFinderReward) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::REWARDS_SUB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRaidFinder {
  #[doc = "source-name: SelectedEntry"]
  pub const SELECTED_ENTRY_OFFSET: usize = 44;
  #[doc = "source-name: SelectedEntry"]
  pub unsafe fn selected_entry(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_ENTRY_OFFSET).cast())
  }
  #[doc = "source-name: SelectedEntry"]
  pub unsafe fn set_selected_entry(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_ENTRY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRaidFinder {
  #[doc = "source-name: SelectedTab"]
  pub const SELECTED_TAB_OFFSET: usize = 8936;
  #[doc = "source-name: SelectedTab"]
  pub unsafe fn selected_tab(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_TAB_OFFSET).cast())
  }
  #[doc = "source-name: SelectedTab"]
  pub unsafe fn set_selected_tab(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SELECTED_TAB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRaidFinder {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_raid_finder_members::AgentRaidFinderVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_raid_finder_members::AgentRaidFinderVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRaidFinder {
  #[doc = "source-name: _tabs"]
  pub const _TABS_OFFSET: usize = 7848;
  #[doc = "source-name: _tabs"]
  pub unsafe fn _tabs(&self) -> [crate::native::client::ui::agent::agent_raid_finder_members::TabData; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TABS_OFFSET).cast())
  }
  #[doc = "source-name: _tabs"]
  pub unsafe fn set__tabs(&mut self, value: [crate::native::client::ui::agent::agent_raid_finder_members::TabData; 4]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_TABS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRaidFinder {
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
impl AgentRaidFinder {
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
impl AgentRaidFinder {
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
impl AgentRaidFinder {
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
impl AgentRaidFinder {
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
