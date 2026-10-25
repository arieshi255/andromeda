// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkFontCodeModule {
  #[doc = "source-name: MacroDecoder"]
  pub macro_decoder: crate::native::component::text::MacroDecoder,
  #[doc = "source-name: ExcelModule"]
  pub excel_module: *mut crate::native::common::component::excel::ExcelModule,
  pub __pad_0: [u8; 232],
  #[doc = "source-name: MaxUnits"]
  pub max_units: i32,
  #[doc = "source-name: UsedUnits"]
  pub used_units: i32,
  pub __pad_1: [u8; 5152],
  #[doc = "source-name: ConsumedUnits"]
  pub consumed_units: i32,
  pub __tail: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkFontCodeModule {
  #[doc = "source-name: MacroDecoder.DecoderFuncs"]
  pub const BASE_MACRO_DECODER_DECODER_FUNCS_OFFSET: usize = 8;
  #[doc = "source-name: MacroDecoder.DecoderFuncs"]
  pub unsafe fn base_macro_decoder_decoder_funcs_ptr(&self) -> *const crate::native::std::StdVector__nint {
    (self as *const Self as *const u8)
      .add(Self::BASE_MACRO_DECODER_DECODER_FUNCS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkFontCodeModule {
  #[doc = "source-name: MacroDecoder.GlobalParameters"]
  pub const BASE_MACRO_DECODER_GLOBAL_PARAMETERS_OFFSET: usize = 56;
  #[doc = "source-name: MacroDecoder.GlobalParameters"]
  pub unsafe fn base_macro_decoder_global_parameters_ptr(
    &self
  ) -> *const crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter {
    (self as *const Self as *const u8)
      .add(Self::BASE_MACRO_DECODER_GLOBAL_PARAMETERS_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkFontCodeModule {
  /// source-name: FitUnits
  /// Generated native callable for FitUnits.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn fit_units_e78157cb1d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    measured_word: *mut u8,
    width: i32,
    max_units: i32,
    bytes: *mut i32
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e78157cb1df3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut u8, i32, i32, *mut i32) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, measured_word, width, max_units, bytes) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkFontCodeModule {
  /// source-name: SplitWord
  /// Generated native callable for SplitWord.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn split_word_bb2ffa28bc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    width: i32,
    unused: i32,
    word: *mut u8,
    measured_word: *mut u8,
    line_start: u8
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_bb2ffa28bc75>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32, *mut u8, *mut u8, u8) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, width, unused, word, measured_word, line_start) });
    }
  }
}