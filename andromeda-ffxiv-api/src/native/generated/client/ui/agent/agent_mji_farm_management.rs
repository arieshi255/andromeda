// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentMJIFarmManagement {
  pub __storage: [u8; 5080]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIFarmManagement {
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
impl AgentMJIFarmManagement {
  #[doc = "source-name: CurContextMenuRow"]
  pub const CUR_CONTEXT_MENU_ROW_OFFSET: usize = 5060;
  #[doc = "source-name: CurContextMenuRow"]
  pub unsafe fn cur_context_menu_row(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CUR_CONTEXT_MENU_ROW_OFFSET).cast())
  }
  #[doc = "source-name: CurContextMenuRow"]
  pub unsafe fn set_cur_context_menu_row(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CUR_CONTEXT_MENU_ROW_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIFarmManagement {
  #[doc = "source-name: CurContextOpType"]
  pub const CUR_CONTEXT_OP_TYPE_OFFSET: usize = 5064;
  #[doc = "source-name: CurContextOpType"]
  pub unsafe fn cur_context_op_type(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CUR_CONTEXT_OP_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: CurContextOpType"]
  pub unsafe fn set_cur_context_op_type(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CUR_CONTEXT_OP_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIFarmManagement {
  #[doc = "source-name: DelayShow"]
  pub const DELAY_SHOW_OFFSET: usize = 5068;
  #[doc = "source-name: DelayShow"]
  pub unsafe fn delay_show(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DELAY_SHOW_OFFSET).cast())
  }
  #[doc = "source-name: DelayShow"]
  pub unsafe fn set_delay_show(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DELAY_SHOW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIFarmManagement {
  #[doc = "source-name: ExpectedTotalAvailableYield"]
  pub const EXPECTED_TOTAL_AVAILABLE_YIELD_OFFSET: usize = 5076;
  #[doc = "source-name: ExpectedTotalAvailableYield"]
  pub unsafe fn expected_total_available_yield(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EXPECTED_TOTAL_AVAILABLE_YIELD_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ExpectedTotalAvailableYield"]
  pub unsafe fn set_expected_total_available_yield(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXPECTED_TOTAL_AVAILABLE_YIELD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIFarmManagement {
  #[doc = "source-name: NumSlots"]
  pub const NUM_SLOTS_OFFSET: usize = 5056;
  #[doc = "source-name: NumSlots"]
  pub unsafe fn num_slots(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_SLOTS_OFFSET).cast())
  }
  #[doc = "source-name: NumSlots"]
  pub unsafe fn set_num_slots(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NUM_SLOTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIFarmManagement {
  #[doc = "source-name: OpHandler"]
  pub const OP_HANDLER_OFFSET: usize = 40;
  #[doc = "source-name: OpHandler"]
  pub unsafe fn op_handler(
    &self
  ) -> *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OP_HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: OpHandler"]
  pub unsafe fn set_op_handler(
    &mut self,
    value: *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OP_HANDLER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIFarmManagement {
  #[doc = "source-name: Seeds"]
  pub const SEEDS_OFFSET: usize = 5032;
  #[doc = "source-name: Seeds"]
  pub unsafe fn seeds(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmjifarmmanagement_seed {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEEDS_OFFSET).cast())
  }
  #[doc = "source-name: Seeds"]
  pub unsafe fn set_seeds(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmjifarmmanagement_seed
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SEEDS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIFarmManagement {
  #[doc = "source-name: TotalAvailableYield"]
  pub const TOTAL_AVAILABLE_YIELD_OFFSET: usize = 5072;
  #[doc = "source-name: TotalAvailableYield"]
  pub unsafe fn total_available_yield(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOTAL_AVAILABLE_YIELD_OFFSET).cast())
  }
  #[doc = "source-name: TotalAvailableYield"]
  pub unsafe fn set_total_available_yield(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TOTAL_AVAILABLE_YIELD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIFarmManagement {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_mji_farm_management_members::AgentMJIFarmManagementVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_mji_farm_management_members::AgentMJIFarmManagementVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIFarmManagement {
  #[doc = "source-name: _slots"]
  pub const _SLOTS_OFFSET: usize = 72;
  #[doc = "source-name: _slots"]
  pub unsafe fn _slots(&self) -> [crate::native::client::ui::agent::agent_mji_farm_management_members::Slot; 20] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SLOTS_OFFSET).cast())
  }
  #[doc = "source-name: _slots"]
  pub unsafe fn set__slots(
    &mut self,
    value: [crate::native::client::ui::agent::agent_mji_farm_management_members::Slot; 20]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SLOTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIFarmManagement {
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
impl AgentMJIFarmManagement {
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
impl AgentMJIFarmManagement {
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
impl AgentMJIFarmManagement {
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
impl AgentMJIFarmManagement {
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
