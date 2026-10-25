// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentHousingPlant {
  pub __storage: [u8; 2384]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingPlant {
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
impl AgentHousingPlant {
  #[doc = "source-name: ContextAddonId"]
  pub const CONTEXT_ADDON_ID_OFFSET: usize = 64;
  #[doc = "source-name: ContextAddonId"]
  pub unsafe fn context_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: ContextAddonId"]
  pub unsafe fn set_context_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingPlant {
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
impl AgentHousingPlant {
  #[doc = "source-name: PlotType"]
  pub const PLOT_TYPE_OFFSET: usize = 68;
  #[doc = "source-name: PlotType"]
  pub unsafe fn plot_type(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLOT_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: PlotType"]
  pub unsafe fn set_plot_type(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PLOT_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingPlant {
  #[doc = "source-name: SelectableItemCount"]
  pub const SELECTABLE_ITEM_COUNT_OFFSET: usize = 2376;
  #[doc = "source-name: SelectableItemCount"]
  pub unsafe fn selectable_item_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTABLE_ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: SelectableItemCount"]
  pub unsafe fn set_selectable_item_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTABLE_ITEM_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingPlant {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_housing_plant_members::AgentHousingPlantVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_housing_plant_members::AgentHousingPlantVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingPlant {
  #[doc = "source-name: _selectableItems"]
  pub const _SELECTABLE_ITEMS_OFFSET: usize = 136;
  #[doc = "source-name: _selectableItems"]
  pub unsafe fn _selectable_items(
    &self
  ) -> [crate::native::client::ui::agent::agent_housing_plant_members::SelectableItem; 140] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SELECTABLE_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _selectableItems"]
  pub unsafe fn set__selectable_items(
    &mut self,
    value: [crate::native::client::ui::agent::agent_housing_plant_members::SelectableItem; 140]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_SELECTABLE_ITEMS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingPlant {
  #[doc = "source-name: _selectedItems"]
  pub const _SELECTED_ITEMS_OFFSET: usize = 72;
  #[doc = "source-name: _selectedItems"]
  pub unsafe fn _selected_items(
    &self
  ) -> [crate::native::client::ui::agent::agent_housing_plant_members::SelectedItem; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SELECTED_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _selectedItems"]
  pub unsafe fn set__selected_items(
    &mut self,
    value: [crate::native::client::ui::agent::agent_housing_plant_members::SelectedItem; 2]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_SELECTED_ITEMS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingPlant {
  #[doc = "source-name: _selectedItems2"]
  pub const _SELECTED_ITEMS2_OFFSET: usize = 104;
  #[doc = "source-name: _selectedItems2"]
  pub unsafe fn _selected_items2(
    &self
  ) -> [crate::native::client::ui::agent::agent_housing_plant_members::SelectedItem; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SELECTED_ITEMS2_OFFSET).cast())
  }
  #[doc = "source-name: _selectedItems2"]
  pub unsafe fn set__selected_items2(
    &mut self,
    value: [crate::native::client::ui::agent::agent_housing_plant_members::SelectedItem; 2]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_SELECTED_ITEMS2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHousingPlant {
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
impl AgentHousingPlant {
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
impl AgentHousingPlant {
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
impl AgentHousingPlant {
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
impl AgentHousingPlant {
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
impl AgentHousingPlant {
  #[doc = "source-name: InventoryContextEvent.VirtualTable"]
  pub const BASE_INVENTORY_CONTEXT_EVENT_VIRTUAL_TABLE_OFFSET: usize = 40;
  #[doc = "source-name: InventoryContextEvent.VirtualTable"]  pub unsafe fn base_inventory_context_event_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::agent::agent_inventory_context_members::inventory_context_event_members::InventoryContextEventVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_INVENTORY_CONTEXT_EVENT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentHousingPlant {
  /// source-name: ConfirmSeedAndSoilSelection
  /// Generated native callable for ConfirmSeedAndSoilSelection.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn confirm_seed_and_soil_selection_f6de144210<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f6de144210fd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}