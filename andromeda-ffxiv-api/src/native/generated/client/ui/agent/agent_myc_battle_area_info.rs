// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentMycBattleAreaInfo {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMycBattleAreaInfo {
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
impl AgentMycBattleAreaInfo {
  #[doc = "source-name: MycDynamicEventData"]
  pub const MYC_DYNAMIC_EVENT_DATA_OFFSET: usize = 40;
  #[doc = "source-name: MycDynamicEventData"]
  pub unsafe fn myc_dynamic_event_data(&self) -> *mut crate::native::client::ui::agent::MycDynamicEventData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MYC_DYNAMIC_EVENT_DATA_OFFSET).cast())
  }
  #[doc = "source-name: MycDynamicEventData"]
  pub unsafe fn set_myc_dynamic_event_data(
    &mut self,
    value: *mut crate::native::client::ui::agent::MycDynamicEventData
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MYC_DYNAMIC_EVENT_DATA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMycBattleAreaInfo {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_myc_battle_area_info_members::AgentMycBattleAreaInfoVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_myc_battle_area_info_members::AgentMycBattleAreaInfoVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentMycBattleAreaInfo {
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
impl AgentMycBattleAreaInfo {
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
impl AgentMycBattleAreaInfo {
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
impl AgentMycBattleAreaInfo {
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
impl AgentMycBattleAreaInfo {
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
#[repr(C, align(8))]
pub struct MycDynamicEvent {
  #[doc = "source-name: TimeLeft"]
  pub time_left: u32,
  #[doc = "source-name: Id"]
  pub id: u16,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: State"]
  pub state: crate::native::client::ui::agent::MycDynamicEventState,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: ParticipantCount"]
  pub participant_count: u16,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct MycDynamicEventData {
  pub __storage: [u8; 376]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MycDynamicEventData {
  #[doc = "source-name: Count"]
  pub const COUNT_OFFSET: usize = 12;
  #[doc = "source-name: Count"]
  pub unsafe fn count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COUNT_OFFSET).cast())
  }
  #[doc = "source-name: Count"]
  pub unsafe fn set_count(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MycDynamicEventData {
  #[doc = "source-name: _array"]
  pub const _ARRAY_OFFSET: usize = 16;
  #[doc = "source-name: _array"]
  pub unsafe fn _array(&self) -> [crate::native::client::ui::agent::MycDynamicEvent; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ARRAY_OFFSET).cast())
  }
  #[doc = "source-name: _array"]
  pub unsafe fn set__array(&mut self, value: [crate::native::client::ui::agent::MycDynamicEvent; 3]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ARRAY_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MycDynamicEventState(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MycDynamicEventState {
  #[doc = "source-name: Commence"]
  pub const COMMENCE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MycDynamicEventState {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MycDynamicEventState {
  #[doc = "source-name: Register"]
  pub const REGISTER: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MycDynamicEventState {
  #[doc = "source-name: Underway"]
  pub const UNDERWAY: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MycDynamicEventState {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
