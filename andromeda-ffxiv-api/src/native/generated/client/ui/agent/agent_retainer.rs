// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentRetainer {
  pub __storage: [u8; 26832]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainer {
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
impl AgentRetainer {
  #[doc = "source-name: ContextMenuIndex"]
  pub const CONTEXT_MENU_INDEX_OFFSET: usize = 19332;
  #[doc = "source-name: ContextMenuIndex"]
  pub unsafe fn context_menu_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_MENU_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ContextMenuIndex"]
  pub unsafe fn set_context_menu_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_MENU_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainer {
  #[doc = "source-name: InventoryContextEvent"]
  pub const INVENTORY_CONTEXT_EVENT_OFFSET: usize = 40;
  #[doc = "source-name: InventoryContextEvent"]
  pub unsafe fn inventory_context_event(
    &self
  ) -> crate::native::client::ui::agent::agent_inventory_context_members::InventoryContextEvent {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVENTORY_CONTEXT_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: InventoryContextEvent"]
  pub unsafe fn set_inventory_context_event(
    &mut self,
    value: crate::native::client::ui::agent::agent_inventory_context_members::InventoryContextEvent
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INVENTORY_CONTEXT_EVENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainer {
  #[doc = "source-name: RetainerSellAddonId"]
  pub const RETAINER_SELL_ADDON_ID_OFFSET: usize = 26768;
  #[doc = "source-name: RetainerSellAddonId"]
  pub unsafe fn retainer_sell_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RETAINER_SELL_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: RetainerSellAddonId"]
  pub unsafe fn set_retainer_sell_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RETAINER_SELL_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainer {
  #[doc = "source-name: RetainerSellListAddonId"]
  pub const RETAINER_SELL_LIST_ADDON_ID_OFFSET: usize = 26764;
  #[doc = "source-name: RetainerSellListAddonId"]
  pub unsafe fn retainer_sell_list_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RETAINER_SELL_LIST_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RetainerSellListAddonId"]
  pub unsafe fn set_retainer_sell_list_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RETAINER_SELL_LIST_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainer {
  #[doc = "source-name: SellItemInventorySlot"]
  pub const SELL_ITEM_INVENTORY_SLOT_OFFSET: usize = 92;
  #[doc = "source-name: SellItemInventorySlot"]
  pub unsafe fn sell_item_inventory_slot(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELL_ITEM_INVENTORY_SLOT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SellItemInventorySlot"]
  pub unsafe fn set_sell_item_inventory_slot(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELL_ITEM_INVENTORY_SLOT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainer {
  #[doc = "source-name: SellItemInventoryType"]
  pub const SELL_ITEM_INVENTORY_TYPE_OFFSET: usize = 88;
  #[doc = "source-name: SellItemInventoryType"]
  pub unsafe fn sell_item_inventory_type(&self) -> crate::native::client::game::InventoryType {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELL_ITEM_INVENTORY_TYPE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SellItemInventoryType"]
  pub unsafe fn set_sell_item_inventory_type(&mut self, value: crate::native::client::game::InventoryType) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELL_ITEM_INVENTORY_TYPE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainer {
  #[doc = "source-name: SellItemPriceLimit"]
  pub const SELL_ITEM_PRICE_LIMIT_OFFSET: usize = 19320;
  #[doc = "source-name: SellItemPriceLimit"]
  pub unsafe fn sell_item_price_limit(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELL_ITEM_PRICE_LIMIT_OFFSET).cast())
  }
  #[doc = "source-name: SellItemPriceLimit"]
  pub unsafe fn set_sell_item_price_limit(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELL_ITEM_PRICE_LIMIT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainer {
  #[doc = "source-name: SellItemQuantity"]
  pub const SELL_ITEM_QUANTITY_OFFSET: usize = 19328;
  #[doc = "source-name: SellItemQuantity"]
  pub unsafe fn sell_item_quantity(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELL_ITEM_QUANTITY_OFFSET).cast())
  }
  #[doc = "source-name: SellItemQuantity"]
  pub unsafe fn set_sell_item_quantity(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELL_ITEM_QUANTITY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainer {
  #[doc = "source-name: SellItemTotalPrice"]
  pub const SELL_ITEM_TOTAL_PRICE_OFFSET: usize = 19316;
  #[doc = "source-name: SellItemTotalPrice"]
  pub unsafe fn sell_item_total_price(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELL_ITEM_TOTAL_PRICE_OFFSET).cast())
  }
  #[doc = "source-name: SellItemTotalPrice"]
  pub unsafe fn set_sell_item_total_price(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELL_ITEM_TOTAL_PRICE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainer {
  #[doc = "source-name: SellItemUnitPrice"]
  pub const SELL_ITEM_UNIT_PRICE_OFFSET: usize = 19324;
  #[doc = "source-name: SellItemUnitPrice"]
  pub unsafe fn sell_item_unit_price(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELL_ITEM_UNIT_PRICE_OFFSET).cast())
  }
  #[doc = "source-name: SellItemUnitPrice"]
  pub unsafe fn set_sell_item_unit_price(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELL_ITEM_UNIT_PRICE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainer {
  #[doc = "source-name: SellListEntryCount"]
  pub const SELL_LIST_ENTRY_COUNT_OFFSET: usize = 19336;
  #[doc = "source-name: SellListEntryCount"]
  pub unsafe fn sell_list_entry_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELL_LIST_ENTRY_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: SellListEntryCount"]
  pub unsafe fn set_sell_list_entry_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELL_LIST_ENTRY_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainer {
  #[doc = "source-name: ShopEventHandler"]
  pub const SHOP_EVENT_HANDLER_OFFSET: usize = 26800;
  #[doc = "source-name: ShopEventHandler"]
  pub unsafe fn shop_event_handler(&self) -> *mut crate::native::client::game::event::ShopEventHandler {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOP_EVENT_HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: ShopEventHandler"]
  pub unsafe fn set_shop_event_handler(&mut self, value: *mut crate::native::client::game::event::ShopEventHandler) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHOP_EVENT_HANDLER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainer {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_retainer_members::AgentRetainerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_retainer_members::AgentRetainerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainer {
  #[doc = "source-name: _sellListEntries"]
  pub const _SELL_LIST_ENTRIES_OFFSET: usize = 19344;
  #[doc = "source-name: _sellListEntries"]
  pub unsafe fn _sell_list_entries(
    &self
  ) -> [crate::native::client::ui::agent::agent_retainer_members::SellListEntry; 20] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SELL_LIST_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: _sellListEntries"]
  pub unsafe fn set__sell_list_entries(
    &mut self,
    value: [crate::native::client::ui::agent::agent_retainer_members::SellListEntry; 20]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_SELL_LIST_ENTRIES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRetainer {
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
impl AgentRetainer {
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
impl AgentRetainer {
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
impl AgentRetainer {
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
impl AgentRetainer {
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
impl AgentRetainer {
  #[doc = "source-name: InventoryContextEvent.VirtualTable"]
  pub const BASE_INVENTORY_CONTEXT_EVENT_VIRTUAL_TABLE_OFFSET: usize = 40;
  #[doc = "source-name: InventoryContextEvent.VirtualTable"]  pub unsafe fn base_inventory_context_event_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::agent::agent_inventory_context_members::inventory_context_event_members::InventoryContextEventVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_CONTEXT_EVENT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
