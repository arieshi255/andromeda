// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MacroDecoder {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: DecoderFuncs"]
  pub decoder_funcs: crate::native::std::StdVector__nint,
  pub __pad_1: [u8; 24],
  #[doc = "source-name: GlobalParameters"]
  pub global_parameters: crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::text::MacroDecoder {
  /// source-name: GetMacroTime
  /// Generated static data accessor for GetMacroTime.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn get_macro_time_e061c7b55e<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_e061c7b55ead>()?;
    __andromeda_prepared.revalidate(context)
  }
}