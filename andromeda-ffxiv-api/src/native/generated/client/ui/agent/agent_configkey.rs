// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentConfigkey {
  pub __storage: [u8; 8776]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigkey {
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
impl AgentConfigkey {
  #[doc = "source-name: ConfigModule"]
  pub const CONFIG_MODULE_OFFSET: usize = 64;
  #[doc = "source-name: ConfigModule"]
  pub unsafe fn config_module(&self) -> *mut crate::native::client::ui::misc::ConfigModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONFIG_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: ConfigModule"]
  pub unsafe fn set_config_module(&mut self, value: *mut crate::native::client::ui::misc::ConfigModule) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONFIG_MODULE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigkey {
  #[doc = "source-name: DirectChatChecked1"]
  pub const DIRECT_CHAT_CHECKED1_OFFSET: usize = 139;
  #[doc = "source-name: DirectChatChecked1"]
  pub unsafe fn direct_chat_checked1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIRECT_CHAT_CHECKED1_OFFSET).cast())
  }
  #[doc = "source-name: DirectChatChecked1"]
  pub unsafe fn set_direct_chat_checked1(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DIRECT_CHAT_CHECKED1_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigkey {
  #[doc = "source-name: DirectChatChecked2"]
  pub const DIRECT_CHAT_CHECKED2_OFFSET: usize = 140;
  #[doc = "source-name: DirectChatChecked2"]
  pub unsafe fn direct_chat_checked2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIRECT_CHAT_CHECKED2_OFFSET).cast())
  }
  #[doc = "source-name: DirectChatChecked2"]
  pub unsafe fn set_direct_chat_checked2(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DIRECT_CHAT_CHECKED2_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigkey {
  #[doc = "source-name: HasChanges"]
  pub const HAS_CHANGES_OFFSET: usize = 136;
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
impl AgentConfigkey {
  #[doc = "source-name: IsUserEditing"]
  pub const IS_USER_EDITING_OFFSET: usize = 137;
  #[doc = "source-name: IsUserEditing"]
  pub unsafe fn is_user_editing(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_USER_EDITING_OFFSET).cast())
  }
  #[doc = "source-name: IsUserEditing"]
  pub unsafe fn set_is_user_editing(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_USER_EDITING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigkey {
  #[doc = "source-name: LastFilledKeybind"]
  pub const LAST_FILLED_KEYBIND_OFFSET: usize = 440;
  #[doc = "source-name: LastFilledKeybind"]
  pub unsafe fn last_filled_keybind(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAST_FILLED_KEYBIND_OFFSET).cast())
  }
  #[doc = "source-name: LastFilledKeybind"]
  pub unsafe fn set_last_filled_keybind(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LAST_FILLED_KEYBIND_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigkey {
  #[doc = "source-name: SelectedTab"]
  pub const SELECTED_TAB_OFFSET: usize = 132;
  #[doc = "source-name: SelectedTab"]
  pub unsafe fn selected_tab(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_TAB_OFFSET).cast())
  }
  #[doc = "source-name: SelectedTab"]
  pub unsafe fn set_selected_tab(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SELECTED_TAB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigkey {
  #[doc = "source-name: TextChecker"]
  pub const TEXT_CHECKER_OFFSET: usize = 192;
  #[doc = "source-name: TextChecker"]
  pub unsafe fn text_checker(&self) -> crate::native::component::text::TextChecker {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_CHECKER_OFFSET).cast())
  }
  #[doc = "source-name: TextChecker"]
  pub unsafe fn set_text_checker(&mut self, value: crate::native::component::text::TextChecker) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXT_CHECKER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigkey {
  #[doc = "source-name: UIInputData"]
  pub const UI_INPUT_DATA_OFFSET: usize = 120;
  #[doc = "source-name: UIInputData"]
  pub unsafe fn ui_input_data(&self) -> *mut crate::native::client::ui::UIInputData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UI_INPUT_DATA_OFFSET).cast())
  }
  #[doc = "source-name: UIInputData"]
  pub unsafe fn set_ui_input_data(&mut self, value: *mut crate::native::client::ui::UIInputData) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UI_INPUT_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigkey {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_configkey_members::AgentConfigkeyVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_configkey_members::AgentConfigkeyVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentConfigkey {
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
impl AgentConfigkey {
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
impl AgentConfigkey {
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
impl AgentConfigkey {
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
impl AgentConfigkey {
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
