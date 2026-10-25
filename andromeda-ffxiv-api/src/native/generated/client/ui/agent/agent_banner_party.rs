// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentBannerParty {
  pub __storage: [u8; 56]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBannerParty {
  #[doc = "source-name: AgentBannerInterface"]
  pub const AGENT_BANNER_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentBannerInterface"]
  pub unsafe fn agent_banner_interface(&self) -> crate::native::client::ui::agent::AgentBannerInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_BANNER_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AgentBannerInterface"]
  pub unsafe fn set_agent_banner_interface(&mut self, value: crate::native::client::ui::agent::AgentBannerInterface) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AGENT_BANNER_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBannerParty {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_banner_party_members::AgentBannerPartyVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBannerParty {
  #[doc = "source-name: AgentBannerInterface.AddonId"]
  pub const BASE_AGENT_BANNER_INTERFACE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentBannerInterface.AddonId"]
  pub unsafe fn base_agent_banner_interface_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_BANNER_INTERFACE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBannerParty {
  #[doc = "source-name: AgentBannerInterface.AgentInterface"]
  pub const BASE_AGENT_BANNER_INTERFACE_AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentBannerInterface.AgentInterface"]
  pub unsafe fn base_agent_banner_interface_agent_interface_ptr(
    &self
  ) -> *const crate::native::client::ui::agent::AgentInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_BANNER_INTERFACE_AGENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBannerParty {
  #[doc = "source-name: AgentBannerInterface.Data"]
  pub const BASE_AGENT_BANNER_INTERFACE_DATA_OFFSET: usize = 40;
  #[doc = "source-name: AgentBannerInterface.Data"]
  pub unsafe fn base_agent_banner_interface_data_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_banner_interface_members::Storage {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_BANNER_INTERFACE_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBannerParty {
  #[doc = "source-name: AgentBannerInterface.OpenerEventInterface"]
  pub const BASE_AGENT_BANNER_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentBannerInterface.OpenerEventInterface"]
  pub unsafe fn base_agent_banner_interface_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_BANNER_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBannerParty {
  #[doc = "source-name: AgentBannerInterface.UIModuleInterface"]
  pub const BASE_AGENT_BANNER_INTERFACE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentBannerInterface.UIModuleInterface"]
  pub unsafe fn base_agent_banner_interface_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_BANNER_INTERFACE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentBannerParty {
  #[doc = "source-name: AgentBannerInterface.VirtualTable"]
  pub const BASE_AGENT_BANNER_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentBannerInterface.VirtualTable"]
  pub unsafe fn base_agent_banner_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_banner_interface_members::AgentBannerInterfaceVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_BANNER_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
