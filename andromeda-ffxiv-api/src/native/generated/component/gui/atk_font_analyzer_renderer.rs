// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkFontAnalyzerRenderer {
  pub __storage: [u8; 1312]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkFontAnalyzerRenderer {
  #[doc = "source-name: AtkFontAnalyzerBase"]
  pub const ATK_FONT_ANALYZER_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AtkFontAnalyzerBase"]
  pub unsafe fn atk_font_analyzer_base(&self) -> crate::native::component::gui::AtkFontAnalyzerBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_FONT_ANALYZER_BASE_OFFSET).cast())
  }
  #[doc = "source-name: AtkFontAnalyzerBase"]
  pub unsafe fn set_atk_font_analyzer_base(&mut self, value: crate::native::component::gui::AtkFontAnalyzerBase) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_FONT_ANALYZER_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkFontAnalyzerRenderer {
  #[doc = "source-name: AtkFontAnalyzerRenderCount"]
  pub const ATK_FONT_ANALYZER_RENDER_COUNT_OFFSET: usize = 304;
  #[doc = "source-name: AtkFontAnalyzerRenderCount"]
  pub unsafe fn atk_font_analyzer_render_count(&self) -> crate::native::component::gui::AtkFontAnalyzerRenderCount {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ATK_FONT_ANALYZER_RENDER_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AtkFontAnalyzerRenderCount"]
  pub unsafe fn set_atk_font_analyzer_render_count(
    &mut self,
    value: crate::native::component::gui::AtkFontAnalyzerRenderCount
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_FONT_ANALYZER_RENDER_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkFontAnalyzerRenderer {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_font_analyzer_renderer_members::AtkFontAnalyzerRendererVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_font_analyzer_renderer_members::AtkFontAnalyzerRendererVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkFontAnalyzerRenderer {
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
impl AtkFontAnalyzerRenderer {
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
