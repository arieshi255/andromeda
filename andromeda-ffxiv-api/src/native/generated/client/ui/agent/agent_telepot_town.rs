// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentTelepotTown {
  pub __storage: [u8; 144]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTelepotTown {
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
impl AgentTelepotTown {
  #[doc = "source-name: Data"]
  pub const DATA_OFFSET: usize = 40;
  #[doc = "source-name: Data"]
  pub unsafe fn data(&self) -> *mut crate::native::client::ui::agent::AgentTelepotTownData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_OFFSET).cast())
  }
  #[doc = "source-name: Data"]
  pub unsafe fn set_data(&mut self, value: *mut crate::native::client::ui::agent::AgentTelepotTownData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTelepotTown {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_telepot_town_members::AgentTelepotTownVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_telepot_town_members::AgentTelepotTownVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTelepotTown {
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
impl AgentTelepotTown {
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
impl AgentTelepotTown {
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
impl AgentTelepotTown {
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
impl AgentTelepotTown {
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
pub struct AgentTelepotTownData {
  pub __storage: [u8; 57264]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTelepotTownData {
  #[doc = "source-name: AetheryteCount"]
  pub const AETHERYTE_COUNT_OFFSET: usize = 9;
  #[doc = "source-name: AetheryteCount"]
  pub unsafe fn aetheryte_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AETHERYTE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: AetheryteCount"]
  pub unsafe fn set_aetheryte_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AETHERYTE_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTelepotTownData {
  #[doc = "source-name: CurrentAetheryte"]
  pub const CURRENT_AETHERYTE_OFFSET: usize = 8;
  #[doc = "source-name: CurrentAetheryte"]
  pub unsafe fn current_aetheryte(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_AETHERYTE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentAetheryte"]
  pub unsafe fn set_current_aetheryte(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_AETHERYTE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTelepotTownData {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 1808;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTelepotTownData {
  #[doc = "source-name: SelectedAetheryte"]
  pub const SELECTED_AETHERYTE_OFFSET: usize = 1806;
  #[doc = "source-name: SelectedAetheryte"]
  pub unsafe fn selected_aetheryte(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_AETHERYTE_OFFSET).cast())
  }
  #[doc = "source-name: SelectedAetheryte"]
  pub unsafe fn set_selected_aetheryte(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_AETHERYTE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentTelepotTownData {
  #[doc = "source-name: _entries"]
  pub const _ENTRIES_OFFSET: usize = 12;
  #[doc = "source-name: _entries"]
  pub unsafe fn _entries(
    &self
  ) -> [crate::native::client::ui::agent::agent_telepot_town_data_members::AetheryteEntry; 64] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: _entries"]
  pub unsafe fn set__entries(
    &mut self,
    value: [crate::native::client::ui::agent::agent_telepot_town_data_members::AetheryteEntry; 64]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ENTRIES_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentTelepotTown {
  /// source-name: TeleportToAetheryte
  /// Generated native callable for TeleportToAetheryte.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn teleport_to_aetheryte_177f77bd1d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_177f77bd1d56>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}