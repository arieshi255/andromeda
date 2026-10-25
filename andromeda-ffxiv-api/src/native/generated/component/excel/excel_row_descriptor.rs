// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ExcelRowDescriptor {
  #[doc = "source-name: RowId"]
  pub row_id: u32,
  #[doc = "source-name: LowerRowIdPart"]
  pub lower_row_id_part: u16,
  #[doc = "source-name: SubRowCount"]
  pub sub_row_count: u16,
  #[doc = "source-name: _subRowIds"]
  pub _sub_row_ids: [u16; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::excel::ExcelRowDescriptor {
  /// source-name: AssignIndividual
  /// Generated native callable for AssignIndividual.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn assign_individual_f9ae726c70<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    n_row_id: i32,
    p_sub_row_ids: *mut i16,
    n_sub_row_count: i16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f9ae726c708f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, *mut i16, i16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, n_row_id, p_sub_row_ids, n_sub_row_count) });
    }
  }
}