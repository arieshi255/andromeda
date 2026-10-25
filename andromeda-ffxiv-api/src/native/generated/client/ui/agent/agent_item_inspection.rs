// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentItemInspection {
  pub __storage: [u8; 104]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemInspection {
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
impl AgentItemInspection {
  #[doc = "source-name: InspectionData"]
  pub const INSPECTION_DATA_OFFSET: usize = 80;
  #[doc = "source-name: InspectionData"]
  pub unsafe fn inspection_data(&self) -> *mut crate::native::client::ui::agent::agent_item_inspection_members::Data {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INSPECTION_DATA_OFFSET).cast())
  }
  #[doc = "source-name: InspectionData"]
  pub unsafe fn set_inspection_data(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_item_inspection_members::Data
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INSPECTION_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemInspection {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_item_inspection_members::AgentItemInspectionVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_item_inspection_members::AgentItemInspectionVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentItemInspection {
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
impl AgentItemInspection {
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
impl AgentItemInspection {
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
impl AgentItemInspection {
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
impl AgentItemInspection {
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
impl crate::native::client::ui::agent::AgentItemInspection {
  /// source-name: OpenResult
  /// Generated native callable for OpenResult.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_result_f889181aca<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    a2: i32,
    item: *mut crate::native::client::game::InventoryItem
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f889181aca6a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32,
        *mut crate::native::client::game::InventoryItem
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, a2, item) });
    }
  }
}