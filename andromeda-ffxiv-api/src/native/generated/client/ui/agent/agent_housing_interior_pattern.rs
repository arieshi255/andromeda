// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentHousingInteriorPattern {
  pub __storage: [u8; 2616]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingInteriorPattern {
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
impl AgentHousingInteriorPattern {
  #[doc = "source-name: CurrentRenovationRowId"]
  pub const CURRENT_RENOVATION_ROW_ID_OFFSET: usize = 2544;
  #[doc = "source-name: CurrentRenovationRowId"]
  pub unsafe fn current_renovation_row_id(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_RENOVATION_ROW_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentRenovationRowId"]
  pub unsafe fn set_current_renovation_row_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_RENOVATION_ROW_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingInteriorPattern {
  #[doc = "source-name: CurrentString"]
  pub const CURRENT_STRING_OFFSET: usize = 48;
  #[doc = "source-name: CurrentString"]
  pub unsafe fn current_string(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_STRING_OFFSET).cast())
  }
  #[doc = "source-name: CurrentString"]
  pub unsafe fn set_current_string(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_STRING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingInteriorPattern {
  #[doc = "source-name: PopupAddonId"]
  pub const POPUP_ADDON_ID_OFFSET: usize = 2592;
  #[doc = "source-name: PopupAddonId"]
  pub unsafe fn popup_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POPUP_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: PopupAddonId"]
  pub unsafe fn set_popup_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::POPUP_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingInteriorPattern {
  #[doc = "source-name: RenovationConfirmIndex"]
  pub const RENOVATION_CONFIRM_INDEX_OFFSET: usize = 2596;
  #[doc = "source-name: RenovationConfirmIndex"]
  pub unsafe fn renovation_confirm_index(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RENOVATION_CONFIRM_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RenovationConfirmIndex"]
  pub unsafe fn set_renovation_confirm_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RENOVATION_CONFIRM_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingInteriorPattern {
  #[doc = "source-name: Unk28"]
  pub const UNK28_OFFSET: usize = 40;
  #[doc = "source-name: Unk28"]
  pub unsafe fn unk28(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK28_OFFSET).cast())
  }
  #[doc = "source-name: Unk28"]
  pub unsafe fn set_unk28(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK28_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingInteriorPattern {
  #[doc = "source-name: Unk29"]
  pub const UNK29_OFFSET: usize = 41;
  #[doc = "source-name: Unk29"]
  pub unsafe fn unk29(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK29_OFFSET).cast())
  }
  #[doc = "source-name: Unk29"]
  pub unsafe fn set_unk29(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK29_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingInteriorPattern {
  #[doc = "source-name: UnkString"]
  pub const UNK_STRING_OFFSET: usize = 2440;
  #[doc = "source-name: UnkString"]
  pub unsafe fn unk_string(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_STRING_OFFSET).cast())
  }
  #[doc = "source-name: UnkString"]
  pub unsafe fn set_unk_string(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_STRING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingInteriorPattern {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_housing_interior_pattern_members::AgentHousingInteriorPatternVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_housing_interior_pattern_members::AgentHousingInteriorPatternVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingInteriorPattern {
  #[doc = "source-name: _availableRenovationNames"]
  pub const _AVAILABLE_RENOVATION_NAMES_OFFSET: usize = 152;
  #[doc = "source-name: _availableRenovationNames"]
  pub unsafe fn _available_renovation_names(&self) -> [crate::native::client::system::string::Utf8String; 22] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_AVAILABLE_RENOVATION_NAMES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _availableRenovationNames"]
  pub unsafe fn set__available_renovation_names(
    &mut self,
    value: [crate::native::client::system::string::Utf8String; 22]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_AVAILABLE_RENOVATION_NAMES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingInteriorPattern {
  #[doc = "source-name: _availableRenovationRowIds"]
  pub const _AVAILABLE_RENOVATION_ROW_IDS_OFFSET: usize = 2546;
  #[doc = "source-name: _availableRenovationRowIds"]
  pub unsafe fn _available_renovation_row_ids(&self) -> [u16; 22] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_AVAILABLE_RENOVATION_ROW_IDS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _availableRenovationRowIds"]
  pub unsafe fn set__available_renovation_row_ids(&mut self, value: [u16; 22]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_AVAILABLE_RENOVATION_ROW_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingInteriorPattern {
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
impl AgentHousingInteriorPattern {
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
impl AgentHousingInteriorPattern {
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
impl AgentHousingInteriorPattern {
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
impl AgentHousingInteriorPattern {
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
