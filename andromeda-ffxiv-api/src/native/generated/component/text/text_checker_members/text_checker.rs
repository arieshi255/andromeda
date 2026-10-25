// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ExecNonMacroFunc {
    #[doc = "source-name: VirtualTable"]
    pub virtual_table: *mut crate::native::component::text::text_checker_members::exec_non_macro_func_members::ExecNonMacroFuncVirtualTable,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::text::text_checker_members::ExecNonMacroFunc {
  /// source-name: ProcessString
  /// Generated native callable for ProcessString.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn process_string_abca9d271b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    value: *mut crate::native::client::system::string::Utf8String
  ) -> Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_abca9d271be8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String
      )
        -> *mut crate::native::client::system::string::Utf8String =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, value) });
    }
  }
}