// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentInventoryContext {
  pub __storage: [u8; 1944]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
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
impl AgentInventoryContext {
  #[doc = "source-name: BlockedInventoryId"]
  pub const BLOCKED_INVENTORY_ID_OFFSET: usize = 1848;
  #[doc = "source-name: BlockedInventoryId"]
  pub unsafe fn blocked_inventory_id(&self) -> crate::native::client::game::InventoryType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BLOCKED_INVENTORY_ID_OFFSET).cast())
  }
  #[doc = "source-name: BlockedInventoryId"]
  pub unsafe fn set_blocked_inventory_id(&mut self, value: crate::native::client::game::InventoryType) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BLOCKED_INVENTORY_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: BlockedInventorySlotId"]
  pub const BLOCKED_INVENTORY_SLOT_ID_OFFSET: usize = 1852;
  #[doc = "source-name: BlockedInventorySlotId"]
  pub unsafe fn blocked_inventory_slot_id(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::BLOCKED_INVENTORY_SLOT_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: BlockedInventorySlotId"]
  pub unsafe fn set_blocked_inventory_slot_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BLOCKED_INVENTORY_SLOT_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: BlockingAddonId"]
  pub const BLOCKING_ADDON_ID_OFFSET: usize = 40;
  #[doc = "source-name: BlockingAddonId"]
  pub unsafe fn blocking_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BLOCKING_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: BlockingAddonId"]
  pub unsafe fn set_blocking_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BLOCKING_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: ContexItemStartIndex"]
  pub const CONTEX_ITEM_START_INDEX_OFFSET: usize = 44;
  #[doc = "source-name: ContexItemStartIndex"]
  pub unsafe fn contex_item_start_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEX_ITEM_START_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ContexItemStartIndex"]
  pub unsafe fn set_contex_item_start_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEX_ITEM_START_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: ContextCallbackInfos"]
  pub const CONTEXT_CALLBACK_INFOS_OFFSET: usize = 1728;
  #[doc = "source-name: ContextCallbackInfos"]
  pub unsafe fn context_callback_infos(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_inventory_context_members::ContextCallbackInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_CALLBACK_INFOS_OFFSET).cast())
  }
  #[doc = "source-name: ContextCallbackInfos"]
  pub unsafe fn set_context_callback_infos(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_inventory_context_members::ContextCallbackInfo
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEXT_CALLBACK_INFOS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: ContextItemCount"]
  pub const CONTEXT_ITEM_COUNT_OFFSET: usize = 48;
  #[doc = "source-name: ContextItemCount"]
  pub unsafe fn context_item_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ContextItemCount"]
  pub unsafe fn set_context_item_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_ITEM_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: ContextItemDisabledMask"]
  pub const CONTEXT_ITEM_DISABLED_MASK_OFFSET: usize = 1708;
  #[doc = "source-name: ContextItemDisabledMask"]
  pub unsafe fn context_item_disabled_mask(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTEXT_ITEM_DISABLED_MASK_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContextItemDisabledMask"]
  pub unsafe fn set_context_item_disabled_mask(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEXT_ITEM_DISABLED_MASK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: ContextItemSubmenuMask"]
  pub const CONTEXT_ITEM_SUBMENU_MASK_OFFSET: usize = 1712;
  #[doc = "source-name: ContextItemSubmenuMask"]
  pub unsafe fn context_item_submenu_mask(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTEXT_ITEM_SUBMENU_MASK_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContextItemSubmenuMask"]
  pub unsafe fn set_context_item_submenu_mask(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEXT_ITEM_SUBMENU_MASK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: DialogType"]
  pub const DIALOG_TYPE_OFFSET: usize = 1936;
  #[doc = "source-name: DialogType"]
  pub unsafe fn dialog_type(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIALOG_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: DialogType"]
  pub unsafe fn set_dialog_type(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DIALOG_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: DiscardDummyItem"]
  pub const DISCARD_DUMMY_ITEM_OFFSET: usize = 1864;
  #[doc = "source-name: DiscardDummyItem"]
  pub unsafe fn discard_dummy_item(&self) -> crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISCARD_DUMMY_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: DiscardDummyItem"]
  pub unsafe fn set_discard_dummy_item(&mut self, value: crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DISCARD_DUMMY_ITEM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: DummyInventoryId"]
  pub const DUMMY_INVENTORY_ID_OFFSET: usize = 1756;
  #[doc = "source-name: DummyInventoryId"]
  pub unsafe fn dummy_inventory_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DUMMY_INVENTORY_ID_OFFSET).cast())
  }
  #[doc = "source-name: DummyInventoryId"]
  pub unsafe fn set_dummy_inventory_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DUMMY_INVENTORY_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: OwnerAddonId"]
  pub const OWNER_ADDON_ID_OFFSET: usize = 1736;
  #[doc = "source-name: OwnerAddonId"]
  pub unsafe fn owner_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWNER_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: OwnerAddonId"]
  pub unsafe fn set_owner_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OWNER_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: PositionX"]
  pub const POSITION_X_OFFSET: usize = 1716;
  #[doc = "source-name: PositionX"]
  pub unsafe fn position_x(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POSITION_X_OFFSET).cast())
  }
  #[doc = "source-name: PositionX"]
  pub unsafe fn set_position_x(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POSITION_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: PositionY"]
  pub const POSITION_Y_OFFSET: usize = 1720;
  #[doc = "source-name: PositionY"]
  pub unsafe fn position_y(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POSITION_Y_OFFSET).cast())
  }
  #[doc = "source-name: PositionY"]
  pub unsafe fn set_position_y(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POSITION_Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: TargetDummyItem"]
  pub const TARGET_DUMMY_ITEM_OFFSET: usize = 1776;
  #[doc = "source-name: TargetDummyItem"]
  pub unsafe fn target_dummy_item(&self) -> crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_DUMMY_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: TargetDummyItem"]
  pub unsafe fn set_target_dummy_item(&mut self, value: crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_DUMMY_ITEM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: TargetInventoryFlags"]
  pub const TARGET_INVENTORY_FLAGS_OFFSET: usize = 1752;
  #[doc = "source-name: TargetInventoryFlags"]
  pub unsafe fn target_inventory_flags(&self) -> crate::native::client::ui::agent::InventoryContextFlag {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_INVENTORY_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: TargetInventoryFlags"]
  pub unsafe fn set_target_inventory_flags(&mut self, value: crate::native::client::ui::agent::InventoryContextFlag) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_INVENTORY_FLAGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: TargetInventoryId"]
  pub const TARGET_INVENTORY_ID_OFFSET: usize = 1744;
  #[doc = "source-name: TargetInventoryId"]
  pub unsafe fn target_inventory_id(&self) -> crate::native::client::game::InventoryType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_INVENTORY_ID_OFFSET).cast())
  }
  #[doc = "source-name: TargetInventoryId"]
  pub unsafe fn set_target_inventory_id(&mut self, value: crate::native::client::game::InventoryType) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_INVENTORY_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: TargetInventorySlot"]
  pub const TARGET_INVENTORY_SLOT_OFFSET: usize = 1768;
  #[doc = "source-name: TargetInventorySlot"]
  pub unsafe fn target_inventory_slot(&self) -> *mut crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_INVENTORY_SLOT_OFFSET).cast())
  }
  #[doc = "source-name: TargetInventorySlot"]
  pub unsafe fn set_target_inventory_slot(&mut self, value: *mut crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_INVENTORY_SLOT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: TargetInventorySlotId"]
  pub const TARGET_INVENTORY_SLOT_ID_OFFSET: usize = 1748;
  #[doc = "source-name: TargetInventorySlotId"]
  pub unsafe fn target_inventory_slot_id(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TARGET_INVENTORY_SLOT_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TargetInventorySlotId"]
  pub unsafe fn set_target_inventory_slot_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_INVENTORY_SLOT_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_inventory_context_members::AgentInventoryContextVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_inventory_context_members::AgentInventoryContextVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: YesNoPosition"]
  pub const YES_NO_POSITION_OFFSET: usize = 1740;
  #[doc = "source-name: YesNoPosition"]
  pub unsafe fn yes_no_position(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::YES_NO_POSITION_OFFSET).cast())
  }
  #[doc = "source-name: YesNoPosition"]
  pub unsafe fn set_yes_no_position(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::YES_NO_POSITION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: YesNoX"]
  pub const YES_NO_X_OFFSET: usize = 1740;
  #[doc = "source-name: YesNoX"]
  pub unsafe fn yes_no_x(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::YES_NO_X_OFFSET).cast())
  }
  #[doc = "source-name: YesNoX"]
  pub unsafe fn set_yes_no_x(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::YES_NO_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: YesNoY"]
  pub const YES_NO_Y_OFFSET: usize = 1742;
  #[doc = "source-name: YesNoY"]
  pub unsafe fn yes_no_y(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::YES_NO_Y_OFFSET).cast())
  }
  #[doc = "source-name: YesNoY"]
  pub unsafe fn set_yes_no_y(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::YES_NO_Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: _eventIds"]
  pub const _EVENT_IDS_OFFSET: usize = 1624;
  #[doc = "source-name: _eventIds"]
  pub unsafe fn _event_ids(&self) -> [u8; 84] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_EVENT_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _eventIds"]
  pub unsafe fn set__event_ids(&mut self, value: [u8; 84]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_EVENT_IDS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
  #[doc = "source-name: _eventParams"]
  pub const _EVENT_PARAMS_OFFSET: usize = 56;
  #[doc = "source-name: _eventParams"]
  pub unsafe fn _event_params(&self) -> [crate::native::component::gui::AtkValue; 98] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_EVENT_PARAMS_OFFSET).cast())
  }
  #[doc = "source-name: _eventParams"]
  pub unsafe fn set__event_params(&mut self, value: [crate::native::component::gui::AtkValue; 98]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_EVENT_PARAMS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInventoryContext {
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
impl AgentInventoryContext {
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
impl AgentInventoryContext {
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
impl AgentInventoryContext {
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
impl AgentInventoryContext {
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
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct InventoryContextFlag(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryContextFlag {
  #[doc = "source-name: HeldCtrlKey"]
  pub const HELD_CTRL_KEY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryContextFlag {
  #[doc = "source-name: IsPadModeEnabled"]
  pub const IS_PAD_MODE_ENABLED: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InventoryContextFlag {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
