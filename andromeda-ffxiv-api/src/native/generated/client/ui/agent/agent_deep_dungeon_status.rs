// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentDeepDungeonStatus {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentDeepDungeonStatus {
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
impl AgentDeepDungeonStatus {
  #[doc = "source-name: Data"]
  pub const DATA_OFFSET: usize = 40;
  #[doc = "source-name: Data"]
  pub unsafe fn data(&self) -> *mut crate::native::client::ui::agent::DeepDungeonStatusData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_OFFSET).cast())
  }
  #[doc = "source-name: Data"]
  pub unsafe fn set_data(&mut self, value: *mut crate::native::client::ui::agent::DeepDungeonStatusData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentDeepDungeonStatus {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_deep_dungeon_status_members::AgentDeepDungeonStatusVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentDeepDungeonStatus {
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
impl AgentDeepDungeonStatus {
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
impl AgentDeepDungeonStatus {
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
impl AgentDeepDungeonStatus {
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
impl AgentDeepDungeonStatus {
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
#[repr(C, align(4))]
pub struct DeepDungeonStatusData {
  pub __storage: [u8; 2264]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DeepDungeonStatusData {
  #[doc = "source-name: ClassJobId"]
  pub const CLASS_JOB_ID_OFFSET: usize = 8;
  #[doc = "source-name: ClassJobId"]
  pub unsafe fn class_job_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_JOB_ID_OFFSET).cast())
  }
  #[doc = "source-name: ClassJobId"]
  pub unsafe fn set_class_job_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CLASS_JOB_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DeepDungeonStatusData {
  #[doc = "source-name: Level"]
  pub const LEVEL_OFFSET: usize = 0;
  #[doc = "source-name: Level"]
  pub unsafe fn level(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: Level"]
  pub unsafe fn set_level(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DeepDungeonStatusData {
  #[doc = "source-name: MaxLevel"]
  pub const MAX_LEVEL_OFFSET: usize = 4;
  #[doc = "source-name: MaxLevel"]
  pub unsafe fn max_level(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: MaxLevel"]
  pub unsafe fn set_max_level(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DeepDungeonStatusData {
  #[doc = "source-name: _magicite"]
  pub const _MAGICITE_OFFSET: usize = 1816;
  #[doc = "source-name: _magicite"]
  pub unsafe fn _magicite(&self) -> [crate::native::client::ui::agent::DeepDungeonStatusItem; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MAGICITE_OFFSET).cast())
  }
  #[doc = "source-name: _magicite"]
  pub unsafe fn set__magicite(&mut self, value: [crate::native::client::ui::agent::DeepDungeonStatusItem; 4]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MAGICITE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DeepDungeonStatusData {
  #[doc = "source-name: _pomander"]
  pub const _POMANDER_OFFSET: usize = 24;
  #[doc = "source-name: _pomander"]
  pub unsafe fn _pomander(&self) -> [crate::native::client::ui::agent::DeepDungeonStatusItem; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_POMANDER_OFFSET).cast())
  }
  #[doc = "source-name: _pomander"]
  pub unsafe fn set__pomander(&mut self, value: [crate::native::client::ui::agent::DeepDungeonStatusItem; 16]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_POMANDER_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DeepDungeonStatusItem {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Icon"]
  pub icon: u32,
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String
}
