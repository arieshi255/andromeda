// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentFreeShop {
  pub __storage: [u8; 1584]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeShop {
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
impl AgentFreeShop {
  #[doc = "source-name: ClassJobMask"]
  pub const CLASS_JOB_MASK_OFFSET: usize = 1568;
  #[doc = "source-name: ClassJobMask"]
  pub unsafe fn class_job_mask(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_JOB_MASK_OFFSET).cast())
  }
  #[doc = "source-name: ClassJobMask"]
  pub unsafe fn set_class_job_mask(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CLASS_JOB_MASK_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeShop {
  #[doc = "source-name: IsInteractionBlocked"]
  pub const IS_INTERACTION_BLOCKED_OFFSET: usize = 1576;
  #[doc = "source-name: IsInteractionBlocked"]
  pub unsafe fn is_interaction_blocked(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_INTERACTION_BLOCKED_OFFSET).cast())
  }
  #[doc = "source-name: IsInteractionBlocked"]
  pub unsafe fn set_is_interaction_blocked(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_INTERACTION_BLOCKED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeShop {
  #[doc = "source-name: IsLoadingItems"]
  pub const IS_LOADING_ITEMS_OFFSET: usize = 1577;
  #[doc = "source-name: IsLoadingItems"]
  pub unsafe fn is_loading_items(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_LOADING_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: IsLoadingItems"]
  pub unsafe fn set_is_loading_items(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_LOADING_ITEMS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeShop {
  #[doc = "source-name: ItemCatalogContextEvent"]
  pub const ITEM_CATALOG_CONTEXT_EVENT_OFFSET: usize = 1504;
  #[doc = "source-name: ItemCatalogContextEvent"]
  pub unsafe fn item_catalog_context_event(&self) -> crate::native::client::ui::agent::ItemCatalogContextEvent {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ITEM_CATALOG_CONTEXT_EVENT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ItemCatalogContextEvent"]
  pub unsafe fn set_item_catalog_context_event(
    &mut self,
    value: crate::native::client::ui::agent::ItemCatalogContextEvent
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ITEM_CATALOG_CONTEXT_EVENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeShop {
  #[doc = "source-name: ItemCount"]
  pub const ITEM_COUNT_OFFSET: usize = 1560;
  #[doc = "source-name: ItemCount"]
  pub unsafe fn item_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ItemCount"]
  pub unsafe fn set_item_count(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeShop {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_free_shop_members::AgentFreeShopVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_free_shop_members::AgentFreeShopVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeShop {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 40;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(&self) -> [crate::native::client::ui::agent::agent_free_shop_members::Item; 61] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(&mut self, value: [crate::native::client::ui::agent::agent_free_shop_members::Item; 61]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFreeShop {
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
impl AgentFreeShop {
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
impl AgentFreeShop {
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
impl AgentFreeShop {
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
impl AgentFreeShop {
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
impl crate::native::client::ui::agent::AgentFreeShop {
  /// source-name: RefreshAddon
  /// Generated native callable for RefreshAddon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn refresh_addon_9eeb387fea<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9eeb387feafc>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}