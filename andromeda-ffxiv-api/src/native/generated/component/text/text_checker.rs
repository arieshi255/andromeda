// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TextChecker {
  #[doc = "source-name: MacroDecoder"]
  pub macro_decoder: crate::native::component::text::MacroDecoder,
  pub __pad_0: [u8; 48],
  #[doc = "source-name: Unk90"]
  pub unk90: crate::native::client::system::string::Utf8String
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextChecker {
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
impl TextChecker {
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
