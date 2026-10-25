// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentTeleport {
  pub __storage: [u8; 144]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTeleport {
  #[doc = "source-name: AetheryteCount"]
  pub const AETHERYTE_COUNT_OFFSET: usize = 96;
  #[doc = "source-name: AetheryteCount"]
  pub unsafe fn aetheryte_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AETHERYTE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: AetheryteCount"]
  pub unsafe fn set_aetheryte_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AETHERYTE_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTeleport {
  #[doc = "source-name: AetheryteList"]
  pub const AETHERYTE_LIST_OFFSET: usize = 104;
  #[doc = "source-name: AetheryteList"]
  pub unsafe fn aetheryte_list(
    &self
  ) -> *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_teleportinfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AETHERYTE_LIST_OFFSET).cast())
  }
  #[doc = "source-name: AetheryteList"]
  pub unsafe fn set_aetheryte_list(
    &mut self,
    value: *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_teleportinfo
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AETHERYTE_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTeleport {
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
impl AgentTeleport {
  #[doc = "source-name: ContextMenuAetheryteIndex"]
  pub const CONTEXT_MENU_AETHERYTE_INDEX_OFFSET: usize = 88;
  #[doc = "source-name: ContextMenuAetheryteIndex"]
  pub unsafe fn context_menu_aetheryte_index(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTEXT_MENU_AETHERYTE_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContextMenuAetheryteIndex"]
  pub unsafe fn set_context_menu_aetheryte_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEXT_MENU_AETHERYTE_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTeleport {
  #[doc = "source-name: PendingAetheryteId"]
  pub const PENDING_AETHERYTE_ID_OFFSET: usize = 92;
  #[doc = "source-name: PendingAetheryteId"]
  pub unsafe fn pending_aetheryte_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PENDING_AETHERYTE_ID_OFFSET).cast())
  }
  #[doc = "source-name: PendingAetheryteId"]
  pub unsafe fn set_pending_aetheryte_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PENDING_AETHERYTE_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTeleport {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_teleport_members::AgentTeleportVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_teleport_members::AgentTeleportVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTeleport {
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
impl AgentTeleport {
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
impl AgentTeleport {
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
impl AgentTeleport {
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
impl AgentTeleport {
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
