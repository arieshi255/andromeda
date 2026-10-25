// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentShop {
  pub __storage: [u8; 288]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentShop {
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
impl AgentShop {
  #[doc = "source-name: DialogAddonId"]
  pub const DIALOG_ADDON_ID_OFFSET: usize = 172;
  #[doc = "source-name: DialogAddonId"]
  pub unsafe fn dialog_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIALOG_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: DialogAddonId"]
  pub unsafe fn set_dialog_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DIALOG_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentShop {
  #[doc = "source-name: EventReceiver"]
  pub const EVENT_RECEIVER_OFFSET: usize = 136;
  #[doc = "source-name: EventReceiver"]
  pub unsafe fn event_receiver(
    &self
  ) -> *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_RECEIVER_OFFSET).cast())
  }
  #[doc = "source-name: EventReceiver"]
  pub unsafe fn set_event_receiver(
    &mut self,
    value: *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_RECEIVER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentShop {
  #[doc = "source-name: ItemCost"]
  pub const ITEM_COST_OFFSET: usize = 192;
  #[doc = "source-name: ItemCost"]
  pub unsafe fn item_cost(&self) -> *mut crate::native::client::ui::agent::agent_shop_members::ShopItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_COST_OFFSET).cast())
  }
  #[doc = "source-name: ItemCost"]
  pub unsafe fn set_item_cost(&mut self, value: *mut crate::native::client::ui::agent::agent_shop_members::ShopItem) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_COST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentShop {
  #[doc = "source-name: ItemCostCount"]
  pub const ITEM_COST_COUNT_OFFSET: usize = 220;
  #[doc = "source-name: ItemCostCount"]
  pub unsafe fn item_cost_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_COST_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ItemCostCount"]
  pub unsafe fn set_item_cost_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ITEM_COST_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentShop {
  #[doc = "source-name: ItemReceive"]
  pub const ITEM_RECEIVE_OFFSET: usize = 184;
  #[doc = "source-name: ItemReceive"]
  pub unsafe fn item_receive(&self) -> *mut crate::native::client::ui::agent::agent_shop_members::ShopItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_RECEIVE_OFFSET).cast())
  }
  #[doc = "source-name: ItemReceive"]
  pub unsafe fn set_item_receive(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_shop_members::ShopItem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_RECEIVE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentShop {
  #[doc = "source-name: ItemReceiveCount"]
  pub const ITEM_RECEIVE_COUNT_OFFSET: usize = 208;
  #[doc = "source-name: ItemReceiveCount"]
  pub unsafe fn item_receive_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_RECEIVE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ItemReceiveCount"]
  pub unsafe fn set_item_receive_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ITEM_RECEIVE_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentShop {
  #[doc = "source-name: ItemRetainerBuyback"]
  pub const ITEM_RETAINER_BUYBACK_OFFSET: usize = 200;
  #[doc = "source-name: ItemRetainerBuyback"]
  pub unsafe fn item_retainer_buyback(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_shop_members::ShopRetainerBuybackItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_RETAINER_BUYBACK_OFFSET).cast())
  }
  #[doc = "source-name: ItemRetainerBuyback"]
  pub unsafe fn set_item_retainer_buyback(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_shop_members::ShopRetainerBuybackItem
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ITEM_RETAINER_BUYBACK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentShop {
  #[doc = "source-name: SelectedItemIndex"]
  pub const SELECTED_ITEM_INDEX_OFFSET: usize = 256;
  #[doc = "source-name: SelectedItemIndex"]
  pub unsafe fn selected_item_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_ITEM_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedItemIndex"]
  pub unsafe fn set_selected_item_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_ITEM_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentShop {
  #[doc = "source-name: SelectedItemStackSize"]
  pub const SELECTED_ITEM_STACK_SIZE_OFFSET: usize = 260;
  #[doc = "source-name: SelectedItemStackSize"]
  pub unsafe fn selected_item_stack_size(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_ITEM_STACK_SIZE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedItemStackSize"]
  pub unsafe fn set_selected_item_stack_size(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_ITEM_STACK_SIZE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentShop {
  #[doc = "source-name: ShopName"]
  pub const SHOP_NAME_OFFSET: usize = 152;
  #[doc = "source-name: ShopName"]
  pub unsafe fn shop_name(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOP_NAME_OFFSET).cast())
  }
  #[doc = "source-name: ShopName"]
  pub unsafe fn set_shop_name(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHOP_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentShop {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_shop_members::AgentShopVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_shop_members::AgentShopVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentShop {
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
impl AgentShop {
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
impl AgentShop {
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
impl AgentShop {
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
impl AgentShop {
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
