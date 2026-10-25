// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentBlacklist {
  pub __storage: [u8; 296]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBlacklist {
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
impl AgentBlacklist {
  #[doc = "source-name: InfoProxy"]
  pub const INFO_PROXY_OFFSET: usize = 40;
  #[doc = "source-name: InfoProxy"]
  pub unsafe fn info_proxy(&self) -> *mut crate::native::client::ui::info::InfoProxyBlacklist {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INFO_PROXY_OFFSET).cast())
  }
  #[doc = "source-name: InfoProxy"]
  pub unsafe fn set_info_proxy(&mut self, value: *mut crate::native::client::ui::info::InfoProxyBlacklist) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INFO_PROXY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBlacklist {
  #[doc = "source-name: SelectYesnoAddonId"]
  pub const SELECT_YESNO_ADDON_ID_OFFSET: usize = 280;
  #[doc = "source-name: SelectYesnoAddonId"]
  pub unsafe fn select_yesno_addon_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECT_YESNO_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: SelectYesnoAddonId"]
  pub unsafe fn set_select_yesno_addon_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECT_YESNO_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBlacklist {
  #[doc = "source-name: SelectedPlayerFullName"]
  pub const SELECTED_PLAYER_FULL_NAME_OFFSET: usize = 168;
  #[doc = "source-name: SelectedPlayerFullName"]
  pub unsafe fn selected_player_full_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_PLAYER_FULL_NAME_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedPlayerFullName"]
  pub unsafe fn set_selected_player_full_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_PLAYER_FULL_NAME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBlacklist {
  #[doc = "source-name: SelectedPlayerId"]
  pub const SELECTED_PLAYER_ID_OFFSET: usize = 272;
  #[doc = "source-name: SelectedPlayerId"]
  pub unsafe fn selected_player_id(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_PLAYER_ID_OFFSET).cast())
  }
  #[doc = "source-name: SelectedPlayerId"]
  pub unsafe fn set_selected_player_id(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_PLAYER_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBlacklist {
  #[doc = "source-name: SelectedPlayerName"]
  pub const SELECTED_PLAYER_NAME_OFFSET: usize = 64;
  #[doc = "source-name: SelectedPlayerName"]
  pub unsafe fn selected_player_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_PLAYER_NAME_OFFSET).cast())
  }
  #[doc = "source-name: SelectedPlayerName"]
  pub unsafe fn set_selected_player_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_PLAYER_NAME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBlacklist {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_blacklist_members::AgentBlacklistVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBlacklist {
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
impl AgentBlacklist {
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
impl AgentBlacklist {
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
impl AgentBlacklist {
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
impl AgentBlacklist {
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
