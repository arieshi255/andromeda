// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkFontManager {
  #[doc = "source-name: FontSets"]
  pub font_sets: *mut crate::native::component::gui::atk_font_manager_members::FontSet,
  #[doc = "source-name: Fonts"]
  pub fonts: *mut crate::native::component::gui::atk_font_manager_members::Font,
  #[doc = "source-name: FontCount"]
  pub font_count: u16,
  pub __pad_0: [u8; 6],
  #[doc = "source-name: Gfd"]
  pub gfd: *mut crate::native::component::gui::atk_font_manager_members::GfdFont,
  #[doc = "source-name: AtkFontCodeModule"]
  pub atk_font_code_module: *mut crate::native::component::gui::AtkFontCodeModule,
  #[doc = "source-name: TextChecker"]
  pub text_checker: *mut crate::native::component::text::TextChecker,
  #[doc = "source-name: AtkTextureResourceManager"]
  pub atk_texture_resource_manager: *mut crate::native::component::gui::AtkTextureResourceManager,
  #[doc = "source-name: AtkFontAnalyzer"]
  pub atk_font_analyzer: *mut crate::native::component::gui::AtkFontAnalyzer,
  #[doc = "source-name: Icon2RemapTable"]
  pub icon2_remap_table: *mut crate::native::component::gui::atk_font_manager_members::Icon2RemapEntry,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: SetupState"]
  pub setup_state: u32,
  pub __tail: [u8; 60]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkFontManager {
  /// source-name: BuildFont
  /// Generated native callable for BuildFont.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn build_font_71c2f3c9b2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u16
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_71c2f3c9b2b6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkFontManager {
  /// source-name: GameFontTable
  /// Generated static data accessor for GameFontTable.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn game_font_table_5cffd538c5<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_5cffd538c5d8>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkFontManager {
  /// source-name: LobbyFontTableHighResolution
  /// Generated static data accessor for LobbyFontTableHighResolution.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn lobby_font_table_high_resolution_76741cd3c8<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_76741cd3c81d>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkFontManager {
  /// source-name: LobbyFontTableStandardResolution
  /// Generated static data accessor for LobbyFontTableStandardResolution.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn lobby_font_table_standard_resolution_07ae4059cf<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_07ae4059cfc0>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkFontManager {
  /// source-name: UnloadFonts
  /// Generated native callable for UnloadFonts.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn unload_fonts_fb9b676ba8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fb9b676ba8bb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}