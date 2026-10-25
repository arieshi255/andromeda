// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentCraftActionSimulator {
  pub __storage: [u8; 104]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCraftActionSimulator {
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
impl AgentCraftActionSimulator {
  #[doc = "source-name: ContextSelectIndex"]
  pub const CONTEXT_SELECT_INDEX_OFFSET: usize = 92;
  #[doc = "source-name: ContextSelectIndex"]
  pub unsafe fn context_select_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_SELECT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ContextSelectIndex"]
  pub unsafe fn set_context_select_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEXT_SELECT_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCraftActionSimulator {
  #[doc = "source-name: ContextSelectedActionId"]
  pub const CONTEXT_SELECTED_ACTION_ID_OFFSET: usize = 96;
  #[doc = "source-name: ContextSelectedActionId"]
  pub unsafe fn context_selected_action_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTEXT_SELECTED_ACTION_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContextSelectedActionId"]
  pub unsafe fn set_context_selected_action_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEXT_SELECTED_ACTION_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCraftActionSimulator {
  #[doc = "source-name: Progress"]
  pub const PROGRESS_OFFSET: usize = 40;
  #[doc = "source-name: Progress"]
  pub unsafe fn progress(&self) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentcraftactionsimulator_efficiencycalculation{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROGRESS_OFFSET).cast())
  }
  #[doc = "source-name: Progress"]
  pub unsafe fn set_progress(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentcraftactionsimulator_efficiencycalculation
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PROGRESS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCraftActionSimulator {
  #[doc = "source-name: Quality"]
  pub const QUALITY_OFFSET: usize = 64;
  #[doc = "source-name: Quality"]
  pub unsafe fn quality(&self) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentcraftactionsimulator_efficiencycalculation{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUALITY_OFFSET).cast())
  }
  #[doc = "source-name: Quality"]
  pub unsafe fn set_quality(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentcraftactionsimulator_efficiencycalculation
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUALITY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCraftActionSimulator {
  #[doc = "source-name: SelectedTabIndex"]
  pub const SELECTED_TAB_INDEX_OFFSET: usize = 88;
  #[doc = "source-name: SelectedTabIndex"]
  pub unsafe fn selected_tab_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_TAB_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedTabIndex"]
  pub unsafe fn set_selected_tab_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_TAB_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCraftActionSimulator {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_craft_action_simulator_members::AgentCraftActionSimulatorVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_craft_action_simulator_members::AgentCraftActionSimulatorVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCraftActionSimulator {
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
impl AgentCraftActionSimulator {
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
impl AgentCraftActionSimulator {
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
impl AgentCraftActionSimulator {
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
impl AgentCraftActionSimulator {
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
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SimulatorActionStatus(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimulatorActionStatus {
  #[doc = "source-name: Available"]
  pub const AVAILABLE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimulatorActionStatus {
  #[doc = "source-name: NotCurrentlyAvailable"]
  pub const NOT_CURRENTLY_AVAILABLE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimulatorActionStatus {
  #[doc = "source-name: NotYetAvailable"]
  pub const NOT_YET_AVAILABLE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SimulatorActionStatus {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
