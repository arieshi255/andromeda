// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentFieldMarker {
  pub __storage: [u8; 3296]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFieldMarker {
  #[doc = "source-name: ActiveMarkerFlags"]
  pub const ACTIVE_MARKER_FLAGS_OFFSET: usize = 52;
  #[doc = "source-name: ActiveMarkerFlags"]
  pub unsafe fn active_marker_flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_MARKER_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: ActiveMarkerFlags"]
  pub unsafe fn set_active_marker_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTIVE_MARKER_FLAGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFieldMarker {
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
impl AgentFieldMarker {
  #[doc = "source-name: PageIndexOffset"]
  pub const PAGE_INDEX_OFFSET_OFFSET: usize = 56;
  #[doc = "source-name: PageIndexOffset"]
  pub unsafe fn page_index_offset(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PAGE_INDEX_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: PageIndexOffset"]
  pub unsafe fn set_page_index_offset(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PAGE_INDEX_OFFSET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFieldMarker {
  #[doc = "source-name: TooltipString"]
  pub const TOOLTIP_STRING_OFFSET: usize = 3184;
  #[doc = "source-name: TooltipString"]
  pub unsafe fn tooltip_string(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOOLTIP_STRING_OFFSET).cast())
  }
  #[doc = "source-name: TooltipString"]
  pub unsafe fn set_tooltip_string(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TOOLTIP_STRING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFieldMarker {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_field_marker_members::AgentFieldMarkerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_field_marker_members::AgentFieldMarkerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFieldMarker {
  #[doc = "source-name: _presetLabels"]
  pub const _PRESET_LABELS_OFFSET: usize = 64;
  #[doc = "source-name: _presetLabels"]
  pub unsafe fn _preset_labels(&self) -> [crate::native::client::system::string::Utf8String; 30] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PRESET_LABELS_OFFSET).cast())
  }
  #[doc = "source-name: _presetLabels"]
  pub unsafe fn set__preset_labels(&mut self, value: [crate::native::client::system::string::Utf8String; 30]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PRESET_LABELS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFieldMarker {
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
impl AgentFieldMarker {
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
impl AgentFieldMarker {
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
impl AgentFieldMarker {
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
impl AgentFieldMarker {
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
