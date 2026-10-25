// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkFontAnalyzerBase {
  pub __pad_0: [u8; 56],
  #[doc = "source-name: FontSet"]
  pub font_set: *mut crate::native::component::gui::atk_font_manager_members::FontSet,
  #[doc = "source-name: Font"]
  pub font: *mut crate::native::component::gui::atk_font_manager_members::Font,
  pub __tail: [u8; 24]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AtkFontAnalyzerState {
  pub __pad_0: [u8; 56],
  #[doc = "source-name: Flags"]
  pub flags: crate::native::component::gui::atk_font_manager_members::DrawFlags,
  pub __tail: [u8; 292]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkFontAnalyzerBase {
  /// source-name: LayOutCharacter
  /// Generated native callable for LayOutCharacter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn lay_out_character_48202c9ae8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    text: *mut *mut u8,
    state: *mut crate::native::component::gui::AtkFontAnalyzerState
  ) -> Result<*mut u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_48202c9ae893>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut *mut u8,
        *mut crate::native::component::gui::AtkFontAnalyzerState
      ) -> *mut u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, text, state) });
    }
  }
}