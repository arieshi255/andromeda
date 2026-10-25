// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentMJIAnimalManagement {
  pub __storage: [u8; 480]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIAnimalManagement {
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
impl AgentMJIAnimalManagement {
  #[doc = "source-name: AnimalDescs"]
  pub const ANIMAL_DESCS_OFFSET: usize = 280;
  #[doc = "source-name: AnimalDescs"]
  pub unsafe fn animal_descs(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmjianimalmanagement_animaldesc {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANIMAL_DESCS_OFFSET).cast())
  }
  #[doc = "source-name: AnimalDescs"]
  pub unsafe fn set_animal_descs(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmjianimalmanagement_animaldesc
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ANIMAL_DESCS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIAnimalManagement {
  #[doc = "source-name: CurContextMenuRow"]
  pub const CUR_CONTEXT_MENU_ROW_OFFSET: usize = 356;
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
impl AgentMJIAnimalManagement {
  #[doc = "source-name: DataInitialized"]
  pub const DATA_INITIALIZED_OFFSET: usize = 473;
  #[doc = "source-name: DataInitialized"]
  pub unsafe fn data_initialized(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_INITIALIZED_OFFSET).cast())
  }
  #[doc = "source-name: DataInitialized"]
  pub unsafe fn set_data_initialized(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DATA_INITIALIZED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIAnimalManagement {
  #[doc = "source-name: DuringCapture"]
  pub const DURING_CAPTURE_OFFSET: usize = 472;
  #[doc = "source-name: DuringCapture"]
  pub unsafe fn during_capture(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DURING_CAPTURE_OFFSET).cast())
  }
  #[doc = "source-name: DuringCapture"]
  pub unsafe fn set_during_capture(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DURING_CAPTURE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIAnimalManagement {
  #[doc = "source-name: EntrustAvailableFood"]
  pub const ENTRUST_AVAILABLE_FOOD_OFFSET: usize = 328;
  #[doc = "source-name: EntrustAvailableFood"]
  pub unsafe fn entrust_available_food(&self) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjianimalmanagement_itemdesc{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENTRUST_AVAILABLE_FOOD_OFFSET).cast())
  }
  #[doc = "source-name: EntrustAvailableFood"]
  pub unsafe fn set_entrust_available_food(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjianimalmanagement_itemdesc
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ENTRUST_AVAILABLE_FOOD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIAnimalManagement {
  #[doc = "source-name: ExpectedCollectLeavings"]
  pub const EXPECTED_COLLECT_LEAVINGS_OFFSET: usize = 476;
  #[doc = "source-name: ExpectedCollectLeavings"]
  pub unsafe fn expected_collect_leavings(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EXPECTED_COLLECT_LEAVINGS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ExpectedCollectLeavings"]
  pub unsafe fn set_expected_collect_leavings(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXPECTED_COLLECT_LEAVINGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIAnimalManagement {
  #[doc = "source-name: ItemDescs"]
  pub const ITEM_DESCS_OFFSET: usize = 304;
  #[doc = "source-name: ItemDescs"]
  pub unsafe fn item_descs(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmjianimalmanagement_itemdesc {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_DESCS_OFFSET).cast())
  }
  #[doc = "source-name: ItemDescs"]
  pub unsafe fn set_item_descs(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmjianimalmanagement_itemdesc
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_DESCS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIAnimalManagement {
  #[doc = "source-name: NumPastureSlots"]
  pub const NUM_PASTURE_SLOTS_OFFSET: usize = 352;
  #[doc = "source-name: NumPastureSlots"]
  pub unsafe fn num_pasture_slots(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_PASTURE_SLOTS_OFFSET).cast())
  }
  #[doc = "source-name: NumPastureSlots"]
  pub unsafe fn set_num_pasture_slots(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUM_PASTURE_SLOTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIAnimalManagement {
  #[doc = "source-name: OpHandler"]
  pub const OP_HANDLER_OFFSET: usize = 208;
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
impl AgentMJIAnimalManagement {
  #[doc = "source-name: PendingReleaseEntityId"]
  pub const PENDING_RELEASE_ENTITY_ID_OFFSET: usize = 360;
  #[doc = "source-name: PendingReleaseEntityId"]
  pub unsafe fn pending_release_entity_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::PENDING_RELEASE_ENTITY_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: PendingReleaseEntityId"]
  pub unsafe fn set_pending_release_entity_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PENDING_RELEASE_ENTITY_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIAnimalManagement {
  #[doc = "source-name: ProposedNickname"]
  pub const PROPOSED_NICKNAME_OFFSET: usize = 368;
  #[doc = "source-name: ProposedNickname"]
  pub unsafe fn proposed_nickname(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROPOSED_NICKNAME_OFFSET).cast())
  }
  #[doc = "source-name: ProposedNickname"]
  pub unsafe fn set_proposed_nickname(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PROPOSED_NICKNAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIAnimalManagement {
  #[doc = "source-name: Slots"]
  pub const SLOTS_OFFSET: usize = 256;
  #[doc = "source-name: Slots"]
  pub unsafe fn slots(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmjianimalmanagement_slot {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SLOTS_OFFSET).cast())
  }
  #[doc = "source-name: Slots"]
  pub unsafe fn set_slots(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmjianimalmanagement_slot
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SLOTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIAnimalManagement {
  #[doc = "source-name: UpdateNeeded"]
  pub const UPDATE_NEEDED_OFFSET: usize = 474;
  #[doc = "source-name: UpdateNeeded"]
  pub unsafe fn update_needed(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_NEEDED_OFFSET).cast())
  }
  #[doc = "source-name: UpdateNeeded"]
  pub unsafe fn set_update_needed(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UPDATE_NEEDED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIAnimalManagement {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_mji_animal_management_members::AgentMJIAnimalManagementVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_mji_animal_management_members::AgentMJIAnimalManagementVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMJIAnimalManagement {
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
impl AgentMJIAnimalManagement {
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
impl AgentMJIAnimalManagement {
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
impl AgentMJIAnimalManagement {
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
impl AgentMJIAnimalManagement {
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
