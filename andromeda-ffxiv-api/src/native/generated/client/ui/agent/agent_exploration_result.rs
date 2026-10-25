// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentAirshipExplorationResult {
  pub __storage: [u8; 56]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAirshipExplorationResult {
  #[doc = "source-name: AgentExplorationResultInterface"]
  pub const AGENT_EXPLORATION_RESULT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentExplorationResultInterface"]
  pub unsafe fn agent_exploration_result_interface(
    &self
  ) -> crate::native::client::ui::agent::AgentExplorationResultInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::AGENT_EXPLORATION_RESULT_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AgentExplorationResultInterface"]
  pub unsafe fn set_agent_exploration_result_interface(
    &mut self,
    value: crate::native::client::ui::agent::AgentExplorationResultInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AGENT_EXPLORATION_RESULT_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAirshipExplorationResult {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_airship_exploration_result_members::AgentAirshipExplorationResultVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAirshipExplorationResult {
  #[doc = "source-name: AgentExplorationResultInterface.AddonId"]
  pub const BASE_AGENT_EXPLORATION_RESULT_INTERFACE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentExplorationResultInterface.AddonId"]
  pub unsafe fn base_agent_exploration_result_interface_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_RESULT_INTERFACE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAirshipExplorationResult {
  #[doc = "source-name: AgentExplorationResultInterface.AgentInterface"]
  pub const BASE_AGENT_EXPLORATION_RESULT_INTERFACE_AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentExplorationResultInterface.AgentInterface"]
  pub unsafe fn base_agent_exploration_result_interface_agent_interface_ptr(
    &self
  ) -> *const crate::native::client::ui::agent::AgentInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_RESULT_INTERFACE_AGENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAirshipExplorationResult {
  #[doc = "source-name: AgentExplorationResultInterface.Data"]
  pub const BASE_AGENT_EXPLORATION_RESULT_INTERFACE_DATA_OFFSET: usize = 48;
  #[doc = "source-name: AgentExplorationResultInterface.Data"]
  pub unsafe fn base_agent_exploration_result_interface_data_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::ExplorationResultData {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_RESULT_INTERFACE_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAirshipExplorationResult {
  #[doc = "source-name: AgentExplorationResultInterface.ItemId"]
  pub const BASE_AGENT_EXPLORATION_RESULT_INTERFACE_ITEM_ID_OFFSET: usize = 40;
  #[doc = "source-name: AgentExplorationResultInterface.ItemId"]
  pub unsafe fn base_agent_exploration_result_interface_item_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_RESULT_INTERFACE_ITEM_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAirshipExplorationResult {
  #[doc = "source-name: AgentExplorationResultInterface.OpenerEventInterface"]
  pub const BASE_AGENT_EXPLORATION_RESULT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentExplorationResultInterface.OpenerEventInterface"]
  pub unsafe fn base_agent_exploration_result_interface_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_RESULT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAirshipExplorationResult {
  #[doc = "source-name: AgentExplorationResultInterface.UIModuleInterface"]
  pub const BASE_AGENT_EXPLORATION_RESULT_INTERFACE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentExplorationResultInterface.UIModuleInterface"]
  pub unsafe fn base_agent_exploration_result_interface_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_RESULT_INTERFACE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentAirshipExplorationResult {
  #[doc = "source-name: AgentExplorationResultInterface.VirtualTable"]
  pub const BASE_AGENT_EXPLORATION_RESULT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentExplorationResultInterface.VirtualTable"]  pub unsafe fn base_agent_exploration_result_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_RESULT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentExplorationResultInterface {
  pub __storage: [u8; 56]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentExplorationResultInterface {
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
impl AgentExplorationResultInterface {
  #[doc = "source-name: Data"]
  pub const DATA_OFFSET: usize = 48;
  #[doc = "source-name: Data"]
  pub unsafe fn data(&self) -> *mut crate::native::client::ui::agent::ExplorationResultData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_OFFSET).cast())
  }
  #[doc = "source-name: Data"]
  pub unsafe fn set_data(&mut self, value: *mut crate::native::client::ui::agent::ExplorationResultData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentExplorationResultInterface {
  #[doc = "source-name: ItemId"]
  pub const ITEM_ID_OFFSET: usize = 40;
  #[doc = "source-name: ItemId"]
  pub unsafe fn item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: ItemId"]
  pub unsafe fn set_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentExplorationResultInterface {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentExplorationResultInterface {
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
impl AgentExplorationResultInterface {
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
impl AgentExplorationResultInterface {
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
impl AgentExplorationResultInterface {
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
impl AgentExplorationResultInterface {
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
pub struct AgentSubmersibleExplorationResult {
  pub __storage: [u8; 56]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExplorationResult {
  #[doc = "source-name: AgentExplorationResultInterface"]
  pub const AGENT_EXPLORATION_RESULT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentExplorationResultInterface"]
  pub unsafe fn agent_exploration_result_interface(
    &self
  ) -> crate::native::client::ui::agent::AgentExplorationResultInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::AGENT_EXPLORATION_RESULT_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AgentExplorationResultInterface"]
  pub unsafe fn set_agent_exploration_result_interface(
    &mut self,
    value: crate::native::client::ui::agent::AgentExplorationResultInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AGENT_EXPLORATION_RESULT_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExplorationResult {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_submersible_exploration_result_members::AgentSubmersibleExplorationResultVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_submersible_exploration_result_members::AgentSubmersibleExplorationResultVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExplorationResult {
  #[doc = "source-name: AgentExplorationResultInterface.AddonId"]
  pub const BASE_AGENT_EXPLORATION_RESULT_INTERFACE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentExplorationResultInterface.AddonId"]
  pub unsafe fn base_agent_exploration_result_interface_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_RESULT_INTERFACE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExplorationResult {
  #[doc = "source-name: AgentExplorationResultInterface.AgentInterface"]
  pub const BASE_AGENT_EXPLORATION_RESULT_INTERFACE_AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentExplorationResultInterface.AgentInterface"]
  pub unsafe fn base_agent_exploration_result_interface_agent_interface_ptr(
    &self
  ) -> *const crate::native::client::ui::agent::AgentInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_RESULT_INTERFACE_AGENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExplorationResult {
  #[doc = "source-name: AgentExplorationResultInterface.Data"]
  pub const BASE_AGENT_EXPLORATION_RESULT_INTERFACE_DATA_OFFSET: usize = 48;
  #[doc = "source-name: AgentExplorationResultInterface.Data"]
  pub unsafe fn base_agent_exploration_result_interface_data_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::ExplorationResultData {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_RESULT_INTERFACE_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExplorationResult {
  #[doc = "source-name: AgentExplorationResultInterface.ItemId"]
  pub const BASE_AGENT_EXPLORATION_RESULT_INTERFACE_ITEM_ID_OFFSET: usize = 40;
  #[doc = "source-name: AgentExplorationResultInterface.ItemId"]
  pub unsafe fn base_agent_exploration_result_interface_item_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_RESULT_INTERFACE_ITEM_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExplorationResult {
  #[doc = "source-name: AgentExplorationResultInterface.OpenerEventInterface"]
  pub const BASE_AGENT_EXPLORATION_RESULT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentExplorationResultInterface.OpenerEventInterface"]
  pub unsafe fn base_agent_exploration_result_interface_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_RESULT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExplorationResult {
  #[doc = "source-name: AgentExplorationResultInterface.UIModuleInterface"]
  pub const BASE_AGENT_EXPLORATION_RESULT_INTERFACE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentExplorationResultInterface.UIModuleInterface"]
  pub unsafe fn base_agent_exploration_result_interface_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_RESULT_INTERFACE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSubmersibleExplorationResult {
  #[doc = "source-name: AgentExplorationResultInterface.VirtualTable"]
  pub const BASE_AGENT_EXPLORATION_RESULT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentExplorationResultInterface.VirtualTable"]  pub unsafe fn base_agent_exploration_result_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::agent::agent_exploration_result_interface_members::AgentExplorationResultInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_EXPLORATION_RESULT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ExplorationResultData {
  #[doc = "source-name: _values"]
  pub _values: [crate::native::component::gui::AtkValue; 151],
  pub __pad_0: [u8; 24],
  #[doc = "source-name: Rating"]
  pub rating: crate::native::client::system::string::Utf8String,
  pub __pad_1: [u8; 16],
  #[doc = "source-name: _itemReturn"]
  pub _item_return: [crate::native::client::ui::agent::ExplorationResultDataItemReturn; 10],
  #[doc = "source-name: ItemReturnListCount"]
  pub item_return_list_count: u8,
  pub __pad_2: [u8; 7],
  #[doc = "source-name: _strings"]
  pub _strings: [crate::native::client::system::string::Utf8String; 100],
  #[doc = "source-name: _stringPointers"]
  pub _string_pointers:
    [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_string_utf8string; 100],
  #[doc = "source-name: StringPointerListCount"]
  pub string_pointer_list_count: u8,
  pub __tail: [u8; 4807]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ExplorationResultDataItemReturn {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Quantity"]
  pub quantity: u32,
  pub __tail: [u8; 168]
}
