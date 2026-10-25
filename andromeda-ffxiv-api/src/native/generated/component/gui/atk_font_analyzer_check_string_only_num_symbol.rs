// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkFontAnalyzerCheckStringOnlyNumSymbol {
  #[doc = "source-name: AtkFontAnalyzerBase"]
  pub atk_font_analyzer_base: crate::native::component::gui::AtkFontAnalyzerBase,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkFontAnalyzerCheckStringOnlyNumSymbol {
  #[doc = "source-name: AtkFontAnalyzerBase.Font"]
  pub const BASE_ATK_FONT_ANALYZER_BASE_FONT_OFFSET: usize = 64;
  #[doc = "source-name: AtkFontAnalyzerBase.Font"]
  pub unsafe fn base_atk_font_analyzer_base_font_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_font_manager_members::Font {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_FONT_ANALYZER_BASE_FONT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkFontAnalyzerCheckStringOnlyNumSymbol {
  #[doc = "source-name: AtkFontAnalyzerBase.FontSet"]
  pub const BASE_ATK_FONT_ANALYZER_BASE_FONT_SET_OFFSET: usize = 56;
  #[doc = "source-name: AtkFontAnalyzerBase.FontSet"]
  pub unsafe fn base_atk_font_analyzer_base_font_set_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_font_manager_members::FontSet {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_FONT_ANALYZER_BASE_FONT_SET_OFFSET)
      .cast()
  }
}
