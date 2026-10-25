// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Common.Component.Excel.LinkList`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum LinkList_2ce53c4d {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LinkList__ffxivclientstructs_ffxiv_common_component_excel_excelsheet {
  #[doc = "source-name: Base"]
  pub base: crate::native::common::component::excel::LinkList_ee793e6c,
  #[doc = "source-name: Previous"]
  pub previous: *mut crate::native::common::component::excel::ExcelSheet,
  #[doc = "source-name: Next"]
  pub next: *mut crate::native::common::component::excel::ExcelSheet
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LinkList__ffxivclientstructs_ffxiv_common_component_excel_excelsheet_waitercontainer_waiterentry {
  #[doc = "source-name: Base"]
  pub base: crate::native::common::component::excel::LinkList_ee793e6c,
  #[doc = "source-name: Previous"]
  pub previous:
    *mut crate::native::common::component::excel::excel_sheet_members::waiter_container_members::WaiterEntry,
  #[doc = "source-name: Next"]
  pub next: *mut crate::native::common::component::excel::excel_sheet_members::waiter_container_members::WaiterEntry
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LinkList__ffxivclientstructs_ffxiv_component_excel_excelpage {
  #[doc = "source-name: Base"]
  pub base: crate::native::common::component::excel::LinkList_ee793e6c,
  #[doc = "source-name: Previous"]
  pub previous: *mut crate::native::component::excel::ExcelPage,
  #[doc = "source-name: Next"]
  pub next: *mut crate::native::component::excel::ExcelPage
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LinkList__ffxivclientstructs_ffxiv_component_excel_ringbufferexcelpagerowresolver_rowwrapperlist {
  #[doc = "source-name: Base"]
  pub base: crate::native::common::component::excel::LinkList_ee793e6c,
  #[doc = "source-name: Previous"]
  pub previous: *mut crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RowWrapperList,
  #[doc = "source-name: Next"]
  pub next: *mut crate::native::component::excel::ring_buffer_excel_page_row_resolver_members::RowWrapperList
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LinkList__ffxivclientstructs_ffxiv_component_exd_exdmoduleresourcehandle {
  #[doc = "source-name: Base"]
  pub base: crate::native::common::component::excel::LinkList_ee793e6c,
  #[doc = "source-name: Previous"]
  pub previous: *mut crate::native::component::exd::ExdModuleResourceHandle,
  #[doc = "source-name: Next"]
  pub next: *mut crate::native::component::exd::ExdModuleResourceHandle
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LinkList_ee793e6c {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table: *mut crate::native::common::component::excel::link_list_members::LinkListVirtualTable
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::component::excel::LinkList_ee793e6c {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_1b10b7acc8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::common::component::excel::LinkList_ee793e6c, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1b10b7acc882>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> *mut crate::native::common::component::excel::LinkList_ee793e6c = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}