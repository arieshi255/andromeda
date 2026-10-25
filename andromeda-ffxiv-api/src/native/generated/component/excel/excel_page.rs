// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ExcelPage {
  #[doc = "source-name: Base"]
  pub base: crate::native::common::component::excel::LinkList__ffxivclientstructs_ffxiv_component_excel_excelpage,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Sheet"]
  pub sheet: *mut crate::native::common::component::excel::ExcelSheet,
  #[doc = "source-name: SheetNameVar"]
  pub sheet_name_var: crate::native::common::component::excel::ExcelSheetNameVar,
  #[doc = "source-name: StartRowId"]
  pub start_row_id: u32,
  #[doc = "source-name: EndRowId"]
  pub end_row_id: u32,
  #[doc = "source-name: RowCount"]
  pub row_count: u32,
  pub __tail: [u8; 636]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::excel::ExcelPage {
  /// source-name: ContainsRowId
  /// Generated native callable for ContainsRowId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn contains_row_id_f97fcfced0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    descriptor: *mut crate::native::component::excel::ExcelRowDescriptor
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f97fcfced008>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::excel::ExcelRowDescriptor
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, descriptor) });
    }
  }
}