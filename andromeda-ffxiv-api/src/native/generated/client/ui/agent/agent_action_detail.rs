// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentActionDetail {
  pub __storage: [u8; 112]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionDetail {
  #[doc = "source-name: ActionId"]
  pub const ACTION_ID_OFFSET: usize = 60;
  #[doc = "source-name: ActionId"]
  pub unsafe fn action_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTION_ID_OFFSET).cast())
  }
  #[doc = "source-name: ActionId"]
  pub unsafe fn set_action_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ACTION_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionDetail {
  #[doc = "source-name: ActionKind"]
  pub const ACTION_KIND_OFFSET: usize = 56;
  #[doc = "source-name: ActionKind"]
  pub unsafe fn action_kind(&self) -> crate::native::client::enums::DetailKind {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTION_KIND_OFFSET).cast())
  }
  #[doc = "source-name: ActionKind"]
  pub unsafe fn set_action_kind(&mut self, value: crate::native::client::enums::DetailKind) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ACTION_KIND_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionDetail {
  #[doc = "source-name: AdjustedId"]
  pub const ADJUSTED_ID_OFFSET: usize = 68;
  #[doc = "source-name: AdjustedId"]
  pub unsafe fn adjusted_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADJUSTED_ID_OFFSET).cast())
  }
  #[doc = "source-name: AdjustedId"]
  pub unsafe fn set_adjusted_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADJUSTED_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionDetail {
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
impl AgentActionDetail {
  #[doc = "source-name: IsLovmActionDetail"]
  pub const IS_LOVM_ACTION_DETAIL_OFFSET: usize = 105;
  #[doc = "source-name: IsLovmActionDetail"]
  pub unsafe fn is_lovm_action_detail(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_LOVM_ACTION_DETAIL_OFFSET).cast())
  }
  #[doc = "source-name: IsLovmActionDetail"]
  pub unsafe fn set_is_lovm_action_detail(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_LOVM_ACTION_DETAIL_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionDetail {
  #[doc = "source-name: NumberArray"]
  pub const NUMBER_ARRAY_OFFSET: usize = 40;
  #[doc = "source-name: NumberArray"]
  pub unsafe fn number_array(&self) -> *mut crate::native::component::gui::NumberArrayData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUMBER_ARRAY_OFFSET).cast())
  }
  #[doc = "source-name: NumberArray"]
  pub unsafe fn set_number_array(&mut self, value: *mut crate::native::component::gui::NumberArrayData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NUMBER_ARRAY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionDetail {
  #[doc = "source-name: OriginalId"]
  pub const ORIGINAL_ID_OFFSET: usize = 64;
  #[doc = "source-name: OriginalId"]
  pub unsafe fn original_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORIGINAL_ID_OFFSET).cast())
  }
  #[doc = "source-name: OriginalId"]
  pub unsafe fn set_original_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ORIGINAL_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionDetail {
  #[doc = "source-name: StringArray"]
  pub const STRING_ARRAY_OFFSET: usize = 48;
  #[doc = "source-name: StringArray"]
  pub unsafe fn string_array(&self) -> *mut crate::native::component::gui::StringArrayData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STRING_ARRAY_OFFSET).cast())
  }
  #[doc = "source-name: StringArray"]
  pub unsafe fn set_string_array(&mut self, value: *mut crate::native::component::gui::StringArrayData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STRING_ARRAY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionDetail {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_action_detail_members::AgentActionDetailVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentActionDetail {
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
impl AgentActionDetail {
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
impl AgentActionDetail {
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
impl AgentActionDetail {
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
impl AgentActionDetail {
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
