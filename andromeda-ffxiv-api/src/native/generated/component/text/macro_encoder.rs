// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MacroEncoder {
    pub __pad_0: [u8; 8],
    #[doc = "source-name: MacroCodeMap"]
    pub macro_code_map: crate::native::std::StdMap__ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_ffxiv_component_text_macroencoder_macrocode_c7626026,
    #[doc = "source-name: ClientLanguage"]
    pub client_language: i32,
    pub __pad_1: [u8; 4],
    #[doc = "source-name: EncoderError"]
    pub encoder_error: crate::native::client::system::string::Utf8String,
    #[doc = "source-name: Str2"]
    pub str2: crate::native::client::system::string::Utf8String,
    #[doc = "source-name: Str3"]
    pub str3: crate::native::client::system::string::Utf8String,
    #[doc = "source-name: MacroTokens"]
    pub macro_tokens: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_string_utf8string,
    #[doc = "source-name: Str4"]
    pub str4: crate::native::client::system::string::Utf8String,
    #[doc = "source-name: ConditionalOp"]
    pub conditional_op: crate::native::client::system::string::Utf8String,
    #[doc = "source-name: Str6"]
    pub str6: crate::native::client::system::string::Utf8String,
    #[doc = "source-name: Str7"]
    pub str7: crate::native::client::system::string::Utf8String,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::text::MacroEncoder {
  /// source-name: EncodeParameter
  /// Generated native callable for EncodeParameter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn encode_parameter_7bd5515290<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    output: *mut crate::native::client::system::string::Utf8String,
    param: *mut crate::native::client::system::string::Utf8String,
    type_: u8,
    out_extra_params: *mut i32
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7bd551529050>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String,
        *mut crate::native::client::system::string::Utf8String,
        u8,
        *mut i32
      ) -> i32 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, output, param, type_, out_extra_params) });
    }
  }
}