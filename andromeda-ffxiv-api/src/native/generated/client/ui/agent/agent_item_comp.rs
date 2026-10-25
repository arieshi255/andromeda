// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentItemComp {
  pub __storage: [u8; 96]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemComp {
  #[doc = "source-name: AgentItemDetailBase"]
  pub const AGENT_ITEM_DETAIL_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AgentItemDetailBase"]
  pub unsafe fn agent_item_detail_base(&self) -> crate::native::client::ui::agent::AgentItemDetailBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_ITEM_DETAIL_BASE_OFFSET).cast())
  }
  #[doc = "source-name: AgentItemDetailBase"]
  pub unsafe fn set_agent_item_detail_base(&mut self, value: crate::native::client::ui::agent::AgentItemDetailBase) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AGENT_ITEM_DETAIL_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemComp {
  #[doc = "source-name: ItemData"]
  pub const ITEM_DATA_OFFSET: usize = 80;
  #[doc = "source-name: ItemData"]
  pub unsafe fn item_data(&self) -> *mut crate::native::client::ui::agent::agent_item_comp_members::ComparedItemData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_DATA_OFFSET).cast())
  }
  #[doc = "source-name: ItemData"]
  pub unsafe fn set_item_data(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_item_comp_members::ComparedItemData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemComp {
  #[doc = "source-name: ShowLeftRing"]
  pub const SHOW_LEFT_RING_OFFSET: usize = 88;
  #[doc = "source-name: ShowLeftRing"]
  pub unsafe fn show_left_ring(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOW_LEFT_RING_OFFSET).cast())
  }
  #[doc = "source-name: ShowLeftRing"]
  pub unsafe fn set_show_left_ring(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHOW_LEFT_RING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemComp {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_item_comp_members::AgentItemCompVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_item_comp_members::AgentItemCompVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemComp {
  #[doc = "source-name: AgentItemDetailBase.AddonId"]
  pub const BASE_AGENT_ITEM_DETAIL_BASE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentItemDetailBase.AddonId"]
  pub unsafe fn base_agent_item_detail_base_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_ITEM_DETAIL_BASE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemComp {
  #[doc = "source-name: AgentItemDetailBase.AgentInterface"]
  pub const BASE_AGENT_ITEM_DETAIL_BASE_AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentItemDetailBase.AgentInterface"]
  pub unsafe fn base_agent_item_detail_base_agent_interface_ptr(
    &self
  ) -> *const crate::native::client::ui::agent::AgentInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_ITEM_DETAIL_BASE_AGENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemComp {
  #[doc = "source-name: AgentItemDetailBase.OpenerEventInterface"]
  pub const BASE_AGENT_ITEM_DETAIL_BASE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentItemDetailBase.OpenerEventInterface"]
  pub unsafe fn base_agent_item_detail_base_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_ITEM_DETAIL_BASE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemComp {
  #[doc = "source-name: AgentItemDetailBase.UIModuleInterface"]
  pub const BASE_AGENT_ITEM_DETAIL_BASE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentItemDetailBase.UIModuleInterface"]
  pub unsafe fn base_agent_item_detail_base_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_ITEM_DETAIL_BASE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemComp {
  #[doc = "source-name: AgentItemDetailBase.VirtualTable"]
  pub const BASE_AGENT_ITEM_DETAIL_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentItemDetailBase.VirtualTable"]
  pub unsafe fn base_agent_item_detail_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_item_detail_base_members::AgentItemDetailBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_ITEM_DETAIL_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentItemComp {
  /// source-name: CompareItem
  /// Generated native callable for CompareItem.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn compare_item_e53be4d12b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    parent_addon_id: u16,
    item_id: u32,
    stain0_id: u8,
    stain1_id: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e53be4d12bee>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16, u32, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, parent_addon_id, item_id, stain0_id, stain1_id) });
    }
  }
}