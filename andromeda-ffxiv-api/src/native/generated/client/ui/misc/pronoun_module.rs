// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PronounModule {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table: *mut crate::native::client::ui::misc::pronoun_module_members::PronounModuleVirtualTable,
  #[doc = "source-name: ExcelModuleInterface"]
  pub excel_module_interface: *mut crate::native::component::excel::ExcelModuleInterface,
  #[doc = "source-name: RaptureTextModule"]
  pub rapture_text_module: *mut crate::native::client::ui::misc::RaptureTextModule,
  #[doc = "source-name: TextCommandParamSheet"]
  pub text_command_param_sheet: *mut crate::native::common::component::excel::ExcelSheet,
  #[doc = "source-name: DecodedResult"]
  pub decoded_result: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: MacroCodeResult"]
  pub macro_code_result: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: EncodedResult"]
  pub encoded_result: crate::native::client::system::string::Utf8String,
  pub __pad_0: [u8; 312],
  #[doc = "source-name: UiMouseOverTarget"]
  pub ui_mouse_over_target: *mut crate::native::client::game::object::GameObject,
  #[doc = "source-name: TextChecker"]
  pub text_checker: crate::native::component::text::TextChecker,
  #[doc = "source-name: UIModule"]
  pub ui_module: *mut crate::native::client::ui::UIModule,
  pub __tail: [u8; 24]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::PronounModule {
  /// source-name: ProcessString
  /// Generated native callable for ProcessString.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn process_string_ce39f94c75<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    input: *mut crate::native::client::system::string::Utf8String,
    encode: u8,
    max_length: i32
  ) -> Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ce39f94c75c1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String,
        u8,
        i32
      )
        -> *mut crate::native::client::system::string::Utf8String =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_adjusted_receiver as *mut Self, input, encode, max_length)
      });
    }
  }
}