// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentMaterialize {
  pub __storage: [u8; 232]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMaterialize {
  #[doc = "source-name: AddonId0"]
  pub const ADDON_ID0_OFFSET: usize = 64;
  #[doc = "source-name: AddonId0"]
  pub unsafe fn addon_id0(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_ID0_OFFSET).cast())
  }
  #[doc = "source-name: AddonId0"]
  pub unsafe fn set_addon_id0(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADDON_ID0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMaterialize {
  #[doc = "source-name: AddonId1"]
  pub const ADDON_ID1_OFFSET: usize = 68;
  #[doc = "source-name: AddonId1"]
  pub unsafe fn addon_id1(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_ID1_OFFSET).cast())
  }
  #[doc = "source-name: AddonId1"]
  pub unsafe fn set_addon_id1(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADDON_ID1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMaterialize {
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
impl AgentMaterialize {
  #[doc = "source-name: Category"]
  pub const CATEGORY_OFFSET: usize = 72;
  #[doc = "source-name: Category"]
  pub unsafe fn category(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CATEGORY_OFFSET).cast())
  }
  #[doc = "source-name: Category"]
  pub unsafe fn set_category(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CATEGORY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMaterialize {
  #[doc = "source-name: ConfirmationText"]
  pub const CONFIRMATION_TEXT_OFFSET: usize = 96;
  #[doc = "source-name: ConfirmationText"]
  pub unsafe fn confirmation_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONFIRMATION_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: ConfirmationText"]
  pub unsafe fn set_confirmation_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONFIRMATION_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMaterialize {
  #[doc = "source-name: ItemArray"]
  pub const ITEM_ARRAY_OFFSET: usize = 88;
  #[doc = "source-name: ItemArray"]
  pub unsafe fn item_array(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_materialize_members::MaterializeEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_ARRAY_OFFSET).cast())
  }
  #[doc = "source-name: ItemArray"]
  pub unsafe fn set_item_array(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_materialize_members::MaterializeEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_ARRAY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMaterialize {
  #[doc = "source-name: ItemArraySorted"]
  pub const ITEM_ARRAY_SORTED_OFFSET: usize = 80;
  #[doc = "source-name: ItemArraySorted"]
  pub unsafe fn item_array_sorted(
    &self
  ) -> *mut *mut crate::native::client::ui::agent::agent_materialize_members::MaterializeEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_ARRAY_SORTED_OFFSET).cast())
  }
  #[doc = "source-name: ItemArraySorted"]
  pub unsafe fn set_item_array_sorted(
    &mut self,
    value: *mut *mut crate::native::client::ui::agent::agent_materialize_members::MaterializeEntry
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ITEM_ARRAY_SORTED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMaterialize {
  #[doc = "source-name: ItemCount"]
  pub const ITEM_COUNT_OFFSET: usize = 76;
  #[doc = "source-name: ItemCount"]
  pub unsafe fn item_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ItemCount"]
  pub unsafe fn set_item_count(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMaterialize {
  #[doc = "source-name: SelectedItem"]
  pub const SELECTED_ITEM_OFFSET: usize = 56;
  #[doc = "source-name: SelectedItem"]
  pub unsafe fn selected_item(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: SelectedItem"]
  pub unsafe fn set_selected_item(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_ITEM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMaterialize {
  #[doc = "source-name: UpdateState"]
  pub const UPDATE_STATE_OFFSET: usize = 44;
  #[doc = "source-name: UpdateState"]
  pub unsafe fn update_state(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_STATE_OFFSET).cast())
  }
  #[doc = "source-name: UpdateState"]
  pub unsafe fn set_update_state(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UPDATE_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMaterialize {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_materialize_members::AgentMaterializeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_materialize_members::AgentMaterializeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMaterialize {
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
impl AgentMaterialize {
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
impl AgentMaterialize {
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
impl AgentMaterialize {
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
impl AgentMaterialize {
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
