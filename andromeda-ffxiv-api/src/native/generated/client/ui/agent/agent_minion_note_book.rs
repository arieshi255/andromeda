// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentMinionNoteBook {
  pub __storage: [u8; 528]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionNoteBook {
  #[doc = "source-name: AgentMinionMountBase"]
  pub const AGENT_MINION_MOUNT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AgentMinionMountBase"]
  pub unsafe fn agent_minion_mount_base(&self) -> crate::native::client::ui::agent::AgentMinionMountBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_MINION_MOUNT_BASE_OFFSET).cast())
  }
  #[doc = "source-name: AgentMinionMountBase"]
  pub unsafe fn set_agent_minion_mount_base(&mut self, value: crate::native::client::ui::agent::AgentMinionMountBase) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AGENT_MINION_MOUNT_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionNoteBook {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_minion_note_book_members::AgentMinionNoteBookVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_minion_note_book_members::AgentMinionNoteBookVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionNoteBook {
  #[doc = "source-name: AgentMinionMountBase.AddonId"]
  pub const BASE_AGENT_MINION_MOUNT_BASE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentMinionMountBase.AddonId"]
  pub unsafe fn base_agent_minion_mount_base_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_MINION_MOUNT_BASE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionNoteBook {
  #[doc = "source-name: AgentMinionMountBase.AgentInterface"]
  pub const BASE_AGENT_MINION_MOUNT_BASE_AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentMinionMountBase.AgentInterface"]
  pub unsafe fn base_agent_minion_mount_base_agent_interface_ptr(
    &self
  ) -> *const crate::native::client::ui::agent::AgentInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_MINION_MOUNT_BASE_AGENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionNoteBook {
  #[doc = "source-name: AgentMinionMountBase.CurrentSelection"]
  pub const BASE_AGENT_MINION_MOUNT_BASE_CURRENT_SELECTION_OFFSET: usize = 120;
  #[doc = "source-name: AgentMinionMountBase.CurrentSelection"]
  pub unsafe fn base_agent_minion_mount_base_current_selection_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_minion_mount_base_members::SelectionData {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_MINION_MOUNT_BASE_CURRENT_SELECTION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionNoteBook {
  #[doc = "source-name: AgentMinionMountBase.FavoritesSelection"]
  pub const BASE_AGENT_MINION_MOUNT_BASE_FAVORITES_SELECTION_OFFSET: usize = 80;
  #[doc = "source-name: AgentMinionMountBase.FavoritesSelection"]
  pub unsafe fn base_agent_minion_mount_base_favorites_selection_ptr(
    &self
  ) -> *const crate::native::client::ui::agent::agent_minion_mount_base_members::SelectionData {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_MINION_MOUNT_BASE_FAVORITES_SELECTION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionNoteBook {
  #[doc = "source-name: AgentMinionMountBase.NormalSelection"]
  pub const BASE_AGENT_MINION_MOUNT_BASE_NORMAL_SELECTION_OFFSET: usize = 92;
  #[doc = "source-name: AgentMinionMountBase.NormalSelection"]
  pub unsafe fn base_agent_minion_mount_base_normal_selection_ptr(
    &self
  ) -> *const crate::native::client::ui::agent::agent_minion_mount_base_members::SelectionData {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_MINION_MOUNT_BASE_NORMAL_SELECTION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionNoteBook {
  #[doc = "source-name: AgentMinionMountBase.OpenerEventInterface"]
  pub const BASE_AGENT_MINION_MOUNT_BASE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentMinionMountBase.OpenerEventInterface"]
  pub unsafe fn base_agent_minion_mount_base_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_MINION_MOUNT_BASE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionNoteBook {
  #[doc = "source-name: AgentMinionMountBase.SearchSelection"]
  pub const BASE_AGENT_MINION_MOUNT_BASE_SEARCH_SELECTION_OFFSET: usize = 104;
  #[doc = "source-name: AgentMinionMountBase.SearchSelection"]
  pub unsafe fn base_agent_minion_mount_base_search_selection_ptr(
    &self
  ) -> *const crate::native::client::ui::agent::agent_minion_mount_base_members::SelectionData {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_MINION_MOUNT_BASE_SEARCH_SELECTION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionNoteBook {
  #[doc = "source-name: AgentMinionMountBase.UIModuleInterface"]
  pub const BASE_AGENT_MINION_MOUNT_BASE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentMinionMountBase.UIModuleInterface"]
  pub unsafe fn base_agent_minion_mount_base_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_MINION_MOUNT_BASE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionNoteBook {
  #[doc = "source-name: AgentMinionMountBase.ViewType"]
  pub const BASE_AGENT_MINION_MOUNT_BASE_VIEW_TYPE_OFFSET: usize = 64;
  #[doc = "source-name: AgentMinionMountBase.ViewType"]
  pub unsafe fn base_agent_minion_mount_base_view_type_ptr(
    &self
  ) -> *const crate::native::client::ui::addon_minion_mount_base_members::ViewType {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_MINION_MOUNT_BASE_VIEW_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMinionNoteBook {
  #[doc = "source-name: AgentMinionMountBase.VirtualTable"]
  pub const BASE_AGENT_MINION_MOUNT_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentMinionMountBase.VirtualTable"]
  pub unsafe fn base_agent_minion_mount_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_minion_mount_base_members::AgentMinionMountBaseVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_MINION_MOUNT_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
