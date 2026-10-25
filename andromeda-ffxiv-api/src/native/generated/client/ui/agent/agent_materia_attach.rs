// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentMateriaAttach {
  pub __storage: [u8; 328]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMateriaAttach {
  #[doc = "source-name: AddonId0"]
  pub const ADDON_ID0_OFFSET: usize = 224;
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
impl AgentMateriaAttach {
  #[doc = "source-name: AddonId1"]
  pub const ADDON_ID1_OFFSET: usize = 228;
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
impl AgentMateriaAttach {
  #[doc = "source-name: AddonId2"]
  pub const ADDON_ID2_OFFSET: usize = 232;
  #[doc = "source-name: AddonId2"]
  pub unsafe fn addon_id2(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_ID2_OFFSET).cast())
  }
  #[doc = "source-name: AddonId2"]
  pub unsafe fn set_addon_id2(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADDON_ID2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMateriaAttach {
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
impl AgentMateriaAttach {
  #[doc = "source-name: Category"]
  pub const CATEGORY_OFFSET: usize = 236;
  #[doc = "source-name: Category"]
  pub unsafe fn category(&self) -> crate::native::client::ui::agent::agent_materia_attach_members::FilterCategory {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CATEGORY_OFFSET).cast())
  }
  #[doc = "source-name: Category"]
  pub unsafe fn set_category(
    &mut self,
    value: crate::native::client::ui::agent::agent_materia_attach_members::FilterCategory
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CATEGORY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMateriaAttach {
  #[doc = "source-name: Data"]
  pub const DATA_OFFSET: usize = 208;
  #[doc = "source-name: Data"]
  pub unsafe fn data(&self) -> *mut crate::native::client::ui::agent::agent_materia_attach_members::MateriaAttachData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_OFFSET).cast())
  }
  #[doc = "source-name: Data"]
  pub unsafe fn set_data(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_materia_attach_members::MateriaAttachData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMateriaAttach {
  #[doc = "source-name: DisplayItemIndex"]
  pub const DISPLAY_ITEM_INDEX_OFFSET: usize = 248;
  #[doc = "source-name: DisplayItemIndex"]
  pub unsafe fn display_item_index(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISPLAY_ITEM_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: DisplayItemIndex"]
  pub unsafe fn set_display_item_index(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DISPLAY_ITEM_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMateriaAttach {
  #[doc = "source-name: DisplayMateriaIndex"]
  pub const DISPLAY_MATERIA_INDEX_OFFSET: usize = 250;
  #[doc = "source-name: DisplayMateriaIndex"]
  pub unsafe fn display_materia_index(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISPLAY_MATERIA_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: DisplayMateriaIndex"]
  pub unsafe fn set_display_materia_index(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DISPLAY_MATERIA_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMateriaAttach {
  #[doc = "source-name: ItemCount"]
  pub const ITEM_COUNT_OFFSET: usize = 240;
  #[doc = "source-name: ItemCount"]
  pub unsafe fn item_count(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ItemCount"]
  pub unsafe fn set_item_count(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMateriaAttach {
  #[doc = "source-name: MateriaCount"]
  pub const MATERIA_COUNT_OFFSET: usize = 242;
  #[doc = "source-name: MateriaCount"]
  pub unsafe fn materia_count(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIA_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: MateriaCount"]
  pub unsafe fn set_materia_count(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MATERIA_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMateriaAttach {
  #[doc = "source-name: MateriaParamSheetId"]
  pub const MATERIA_PARAM_SHEET_ID_OFFSET: usize = 44;
  #[doc = "source-name: MateriaParamSheetId"]
  pub unsafe fn materia_param_sheet_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIA_PARAM_SHEET_ID_OFFSET).cast())
  }
  #[doc = "source-name: MateriaParamSheetId"]
  pub unsafe fn set_materia_param_sheet_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MATERIA_PARAM_SHEET_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMateriaAttach {
  #[doc = "source-name: SelectedItemIndex"]
  pub const SELECTED_ITEM_INDEX_OFFSET: usize = 244;
  #[doc = "source-name: SelectedItemIndex"]
  pub unsafe fn selected_item_index(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_ITEM_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedItemIndex"]
  pub unsafe fn set_selected_item_index(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_ITEM_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMateriaAttach {
  #[doc = "source-name: SelectedMateriaIndex"]
  pub const SELECTED_MATERIA_INDEX_OFFSET: usize = 246;
  #[doc = "source-name: SelectedMateriaIndex"]
  pub unsafe fn selected_materia_index(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_MATERIA_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedMateriaIndex"]
  pub unsafe fn set_selected_materia_index(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_MATERIA_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMateriaAttach {
  #[doc = "source-name: SheetLoadStatus"]
  pub const SHEET_LOAD_STATUS_OFFSET: usize = 40;
  #[doc = "source-name: SheetLoadStatus"]
  pub unsafe fn sheet_load_status(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_LOAD_STATUS_OFFSET).cast())
  }
  #[doc = "source-name: SheetLoadStatus"]
  pub unsafe fn set_sheet_load_status(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHEET_LOAD_STATUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMateriaAttach {
  #[doc = "source-name: UnkItem0"]
  pub const UNK_ITEM0_OFFSET: usize = 56;
  #[doc = "source-name: UnkItem0"]
  pub unsafe fn unk_item0(&self) -> crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_ITEM0_OFFSET).cast())
  }
  #[doc = "source-name: UnkItem0"]
  pub unsafe fn set_unk_item0(&mut self, value: crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_ITEM0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMateriaAttach {
  #[doc = "source-name: UnkItem1"]
  pub const UNK_ITEM1_OFFSET: usize = 128;
  #[doc = "source-name: UnkItem1"]
  pub unsafe fn unk_item1(&self) -> crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_ITEM1_OFFSET).cast())
  }
  #[doc = "source-name: UnkItem1"]
  pub unsafe fn set_unk_item1(&mut self, value: crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_ITEM1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMateriaAttach {
  #[doc = "source-name: UpdateState"]
  pub const UPDATE_STATE_OFFSET: usize = 220;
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
impl AgentMateriaAttach {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_materia_attach_members::AgentMateriaAttachVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_materia_attach_members::AgentMateriaAttachVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMateriaAttach {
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
impl AgentMateriaAttach {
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
impl AgentMateriaAttach {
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
impl AgentMateriaAttach {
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
impl AgentMateriaAttach {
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
