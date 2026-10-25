// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentCabinet {
  pub __storage: [u8; 19160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCabinet {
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
impl AgentCabinet {
  #[doc = "source-name: ConfirmationAddonId"]
  pub const CONFIRMATION_ADDON_ID_OFFSET: usize = 48;
  #[doc = "source-name: ConfirmationAddonId"]
  pub unsafe fn confirmation_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONFIRMATION_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: ConfirmationAddonId"]
  pub unsafe fn set_confirmation_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONFIRMATION_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCabinet {
  #[doc = "source-name: ItemCount"]
  pub const ITEM_COUNT_OFFSET: usize = 19128;
  #[doc = "source-name: ItemCount"]
  pub unsafe fn item_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ItemCount"]
  pub unsafe fn set_item_count(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCabinet {
  #[doc = "source-name: Items"]
  pub const ITEMS_OFFSET: usize = 19120;
  #[doc = "source-name: Items"]
  pub unsafe fn items(&self) -> *mut crate::native::client::ui::agent::agent_cabinet_members::CabinetItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: Items"]
  pub unsafe fn set_items(&mut self, value: *mut crate::native::client::ui::agent::agent_cabinet_members::CabinetItem) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCabinet {
  #[doc = "source-name: OpenMode"]
  pub const OPEN_MODE_OFFSET: usize = 56;
  #[doc = "source-name: OpenMode"]
  pub unsafe fn open_mode(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OPEN_MODE_OFFSET).cast())
  }
  #[doc = "source-name: OpenMode"]
  pub unsafe fn set_open_mode(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OPEN_MODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCabinet {
  #[doc = "source-name: PendingUpdate"]
  pub const PENDING_UPDATE_OFFSET: usize = 74;
  #[doc = "source-name: PendingUpdate"]
  pub unsafe fn pending_update(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PENDING_UPDATE_OFFSET).cast())
  }
  #[doc = "source-name: PendingUpdate"]
  pub unsafe fn set_pending_update(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PENDING_UPDATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCabinet {
  #[doc = "source-name: SelectedCategoryIndex"]
  pub const SELECTED_CATEGORY_INDEX_OFFSET: usize = 73;
  #[doc = "source-name: SelectedCategoryIndex"]
  pub unsafe fn selected_category_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_CATEGORY_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedCategoryIndex"]
  pub unsafe fn set_selected_category_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_CATEGORY_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCabinet {
  #[doc = "source-name: SelectedIndex"]
  pub const SELECTED_INDEX_OFFSET: usize = 52;
  #[doc = "source-name: SelectedIndex"]
  pub unsafe fn selected_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedIndex"]
  pub unsafe fn set_selected_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCabinet {
  #[doc = "source-name: SelectedItemId"]
  pub const SELECTED_ITEM_ID_OFFSET: usize = 64;
  #[doc = "source-name: SelectedItemId"]
  pub unsafe fn selected_item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: SelectedItemId"]
  pub unsafe fn set_selected_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_ITEM_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCabinet {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_cabinet_members::AgentCabinetVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCabinet {
  #[doc = "source-name: _itemCaches"]
  pub const _ITEM_CACHES_OFFSET: usize = 80;
  #[doc = "source-name: _itemCaches"]
  pub unsafe fn _item_caches(&self) -> [crate::native::client::ui::rapture_atk_module_members::ItemCache; 140] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEM_CACHES_OFFSET).cast())
  }
  #[doc = "source-name: _itemCaches"]
  pub unsafe fn set__item_caches(
    &mut self,
    value: [crate::native::client::ui::rapture_atk_module_members::ItemCache; 140]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEM_CACHES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentCabinet {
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
impl AgentCabinet {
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
impl AgentCabinet {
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
impl AgentCabinet {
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
impl AgentCabinet {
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
