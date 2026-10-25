// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentFateProgress {
  pub __storage: [u8; 6336]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFateProgress {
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
impl AgentFateProgress {
  #[doc = "source-name: TabIndex"]
  pub const TAB_INDEX_OFFSET: usize = 42;
  #[doc = "source-name: TabIndex"]
  pub unsafe fn tab_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TAB_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: TabIndex"]
  pub unsafe fn set_tab_index(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TAB_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFateProgress {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_fate_progress_members::AgentFateProgressVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_fate_progress_members::AgentFateProgressVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFateProgress {
  #[doc = "source-name: _tabs"]
  pub const _TABS_OFFSET: usize = 48;
  #[doc = "source-name: _tabs"]
  pub unsafe fn _tabs(&self) -> [crate::native::client::ui::agent::FateProgressTab; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TABS_OFFSET).cast())
  }
  #[doc = "source-name: _tabs"]
  pub unsafe fn set__tabs(&mut self, value: [crate::native::client::ui::agent::FateProgressTab; 3]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_TABS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFateProgress {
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
impl AgentFateProgress {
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
impl AgentFateProgress {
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
impl AgentFateProgress {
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
impl AgentFateProgress {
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

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FateProgressTab {
  pub __storage: [u8; 2024]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateProgressTab {
  #[doc = "source-name: TabIndex"]
  pub const TAB_INDEX_OFFSET: usize = 2016;
  #[doc = "source-name: TabIndex"]
  pub unsafe fn tab_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TAB_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: TabIndex"]
  pub unsafe fn set_tab_index(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TAB_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateProgressTab {
  #[doc = "source-name: _zones"]
  pub const _ZONES_OFFSET: usize = 0;
  #[doc = "source-name: _zones"]
  pub unsafe fn _zones(&self) -> [crate::native::client::ui::agent::FateProgressZone; 6] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ZONES_OFFSET).cast())
  }
  #[doc = "source-name: _zones"]
  pub unsafe fn set__zones(&mut self, value: [crate::native::client::ui::agent::FateProgressZone; 6]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ZONES_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FateProgressZone {
  #[doc = "source-name: TerritoryTypeId"]
  pub territory_type_id: u32,
  #[doc = "source-name: DisplayOrder"]
  pub display_order: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: ZoneName"]
  pub zone_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: CurrentRank"]
  pub current_rank: u8,
  #[doc = "source-name: MaxRank"]
  pub max_rank: u8,
  #[doc = "source-name: FateProgress"]
  pub fate_progress: u16,
  #[doc = "source-name: NeededFates"]
  pub needed_fates: u16,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: RankText"]
  pub rank_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ProgressText"]
  pub progress_text: crate::native::client::system::string::Utf8String,
  pub __tail: [u8; 8]
}
