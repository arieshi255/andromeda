// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentTradeMultiple {
  pub __storage: [u8; 176]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTradeMultiple {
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
impl AgentTradeMultiple {
  #[doc = "source-name: Handler"]
  pub const HANDLER_OFFSET: usize = 48;
  #[doc = "source-name: Handler"]
  pub unsafe fn handler(&self) -> *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: Handler"]
  pub unsafe fn set_handler(
    &mut self,
    value: *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HANDLER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTradeMultiple {
  #[doc = "source-name: InputNumericAddonId"]
  pub const INPUT_NUMERIC_ADDON_ID_OFFSET: usize = 56;
  #[doc = "source-name: InputNumericAddonId"]
  pub unsafe fn input_numeric_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INPUT_NUMERIC_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: InputNumericAddonId"]
  pub unsafe fn set_input_numeric_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INPUT_NUMERIC_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTradeMultiple {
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
impl AgentTradeMultiple {
  #[doc = "source-name: InventoryFilterIndex"]
  pub const INVENTORY_FILTER_INDEX_OFFSET: usize = 76;
  #[doc = "source-name: InventoryFilterIndex"]
  pub unsafe fn inventory_filter_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVENTORY_FILTER_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: InventoryFilterIndex"]
  pub unsafe fn set_inventory_filter_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INVENTORY_FILTER_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTradeMultiple {
  #[doc = "source-name: MaxQuantity"]
  pub const MAX_QUANTITY_OFFSET: usize = 72;
  #[doc = "source-name: MaxQuantity"]
  pub unsafe fn max_quantity(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_QUANTITY_OFFSET).cast())
  }
  #[doc = "source-name: MaxQuantity"]
  pub unsafe fn set_max_quantity(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_QUANTITY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTradeMultiple {
  #[doc = "source-name: PendingAdd"]
  pub const PENDING_ADD_OFFSET: usize = 64;
  #[doc = "source-name: PendingAdd"]
  pub unsafe fn pending_add(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PENDING_ADD_OFFSET).cast())
  }
  #[doc = "source-name: PendingAdd"]
  pub unsafe fn set_pending_add(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PENDING_ADD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTradeMultiple {
  #[doc = "source-name: PendingItem"]
  pub const PENDING_ITEM_OFFSET: usize = 160;
  #[doc = "source-name: PendingItem"]
  pub unsafe fn pending_item(&self) -> crate::native::client::game::InventoryItemRef {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PENDING_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: PendingItem"]
  pub unsafe fn set_pending_item(&mut self, value: crate::native::client::game::InventoryItemRef) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PENDING_ITEM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTradeMultiple {
  #[doc = "source-name: SelectYesnoAddonId"]
  pub const SELECT_YESNO_ADDON_ID_OFFSET: usize = 60;
  #[doc = "source-name: SelectYesnoAddonId"]
  pub unsafe fn select_yesno_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECT_YESNO_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: SelectYesnoAddonId"]
  pub unsafe fn set_select_yesno_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECT_YESNO_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTradeMultiple {
  #[doc = "source-name: ShowErrorMessages"]
  pub const SHOW_ERROR_MESSAGES_OFFSET: usize = 68;
  #[doc = "source-name: ShowErrorMessages"]
  pub unsafe fn show_error_messages(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOW_ERROR_MESSAGES_OFFSET).cast())
  }
  #[doc = "source-name: ShowErrorMessages"]
  pub unsafe fn set_show_error_messages(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHOW_ERROR_MESSAGES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTradeMultiple {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_trade_multiple_members::AgentTradeMultipleVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_trade_multiple_members::AgentTradeMultipleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTradeMultiple {
  #[doc = "source-name: _slots"]
  pub const _SLOTS_OFFSET: usize = 80;
  #[doc = "source-name: _slots"]
  pub unsafe fn _slots(&self) -> [crate::native::client::game::InventoryItemRef; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SLOTS_OFFSET).cast())
  }
  #[doc = "source-name: _slots"]
  pub unsafe fn set__slots(&mut self, value: [crate::native::client::game::InventoryItemRef; 5]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SLOTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTradeMultiple {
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
impl AgentTradeMultiple {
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
impl AgentTradeMultiple {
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
impl AgentTradeMultiple {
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
impl AgentTradeMultiple {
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
impl AgentTradeMultiple {
  #[doc = "source-name: InventoryContextEvent.VirtualTable"]
  pub const BASE_INVENTORY_CONTEXT_EVENT_VIRTUAL_TABLE_OFFSET: usize = 40;
  #[doc = "source-name: InventoryContextEvent.VirtualTable"]  pub unsafe fn base_inventory_context_event_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::agent::agent_inventory_context_members::inventory_context_event_members::InventoryContextEventVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_CONTEXT_EVENT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentTradeMultiple {
  /// source-name: AddItemQuantity
  /// Generated native callable for AddItemQuantity.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_item_quantity_9809b2d8af<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item: *mut crate::native::client::game::InventoryItem,
    quantity: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9809b2d8af30>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::InventoryItem,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, item, quantity) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentTradeMultiple {
  /// source-name: Confirm
  /// Generated native callable for Confirm.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn confirm_32607ca43d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_32607ca43d91>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentTradeMultiple {
  /// source-name: GetSlotsRemaining
  /// Generated native callable for GetSlotsRemaining.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_slots_remaining_90a7b73d06<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_90a7b73d06fd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentTradeMultiple {
  /// source-name: Open
  /// Generated native callable for Open.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_cb64d6ae59<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    show_error_messages: u8,
    max_quantity: u32,
    handler: *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cb64d6ae5948>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8,
        u32,
        *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, show_error_messages, max_quantity, handler) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentTradeMultiple {
  /// source-name: RefreshAddon
  /// Generated native callable for RefreshAddon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn refresh_addon_9e0130a14d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9e0130a14dfe>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentTradeMultiple {
  /// source-name: RemoveSlot
  /// Generated native callable for RemoveSlot.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn remove_slot_6f4c9f5f20<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    slot_index: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6f4c9f5f207a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, slot_index) });
    }
  }
}