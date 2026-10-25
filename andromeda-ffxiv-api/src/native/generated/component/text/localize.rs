// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Localize {
    #[doc = "source-name: ExcelLanguageEvent"]
    pub excel_language_event: crate::native::component::excel::ExcelLanguageEvent,
    #[doc = "source-name: ExcelModuleInterface"]
    pub excel_module_interface: *mut crate::native::component::excel::ExcelModuleInterface,
    #[doc = "source-name: ExcelSheet"]
    pub excel_sheet: *mut crate::native::common::component::excel::ExcelSheet,
    #[doc = "source-name: NounCache"]
    pub noun_cache: crate::native::std::StdMap__ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_co_ee692423,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::text::Localize {
  /// source-name: ProcessNoun
  /// Generated native callable for ProcessNoun.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn process_noun_46c9f85388<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    noun_params: *mut crate::native::component::text::localize_members::NounParams,
    out_string: *mut crate::native::client::system::string::Utf8String
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_46c9f8538817>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::text::localize_members::NounParams,
        *mut crate::native::client::system::string::Utf8String
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, noun_params, out_string) });
    }
  }
}