// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentMinionMountBase {
  pub __storage: [u8; 528]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionMountBase {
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
impl AgentMinionMountBase {
  #[doc = "source-name: CurrentSelection"]
  pub const CURRENT_SELECTION_OFFSET: usize = 120;
  #[doc = "source-name: CurrentSelection"]
  pub unsafe fn current_selection(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_minion_mount_base_members::SelectionData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_SELECTION_OFFSET).cast())
  }
  #[doc = "source-name: CurrentSelection"]
  pub unsafe fn set_current_selection(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_minion_mount_base_members::SelectionData
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_SELECTION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionMountBase {
  #[doc = "source-name: FavoritesSelection"]
  pub const FAVORITES_SELECTION_OFFSET: usize = 80;
  #[doc = "source-name: FavoritesSelection"]
  pub unsafe fn favorites_selection(
    &self
  ) -> crate::native::client::ui::agent::agent_minion_mount_base_members::SelectionData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAVORITES_SELECTION_OFFSET).cast())
  }
  #[doc = "source-name: FavoritesSelection"]
  pub unsafe fn set_favorites_selection(
    &mut self,
    value: crate::native::client::ui::agent::agent_minion_mount_base_members::SelectionData
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FAVORITES_SELECTION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionMountBase {
  #[doc = "source-name: NormalSelection"]
  pub const NORMAL_SELECTION_OFFSET: usize = 92;
  #[doc = "source-name: NormalSelection"]
  pub unsafe fn normal_selection(
    &self
  ) -> crate::native::client::ui::agent::agent_minion_mount_base_members::SelectionData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NORMAL_SELECTION_OFFSET).cast())
  }
  #[doc = "source-name: NormalSelection"]
  pub unsafe fn set_normal_selection(
    &mut self,
    value: crate::native::client::ui::agent::agent_minion_mount_base_members::SelectionData
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NORMAL_SELECTION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionMountBase {
  #[doc = "source-name: SearchSelection"]
  pub const SEARCH_SELECTION_OFFSET: usize = 104;
  #[doc = "source-name: SearchSelection"]
  pub unsafe fn search_selection(
    &self
  ) -> crate::native::client::ui::agent::agent_minion_mount_base_members::SelectionData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEARCH_SELECTION_OFFSET).cast())
  }
  #[doc = "source-name: SearchSelection"]
  pub unsafe fn set_search_selection(
    &mut self,
    value: crate::native::client::ui::agent::agent_minion_mount_base_members::SelectionData
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SEARCH_SELECTION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionMountBase {
  #[doc = "source-name: ViewType"]
  pub const VIEW_TYPE_OFFSET: usize = 64;
  #[doc = "source-name: ViewType"]
  pub unsafe fn view_type(&self) -> crate::native::client::ui::addon_minion_mount_base_members::ViewType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIEW_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: ViewType"]
  pub unsafe fn set_view_type(&mut self, value: crate::native::client::ui::addon_minion_mount_base_members::ViewType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VIEW_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionMountBase {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_minion_mount_base_members::AgentMinionMountBaseVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_minion_mount_base_members::AgentMinionMountBaseVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionMountBase {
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
impl AgentMinionMountBase {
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
impl AgentMinionMountBase {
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
impl AgentMinionMountBase {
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
impl AgentMinionMountBase {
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
