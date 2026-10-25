// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkTextureResourceManager {
    #[doc = "source-name: LoadedTextures"]
    pub loaded_textures: crate::native::std::StdLinkedList__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atktextureresource,
    #[doc = "source-name: DefaultTextureScale"]
    pub default_texture_scale: i32,
    pub __pad_0: [u8; 4],
    #[doc = "source-name: ExdModule"]
    pub exd_module: *mut crate::native::component::exd::ExdModule,
    #[doc = "source-name: IconLanguageSheetId"]
    pub icon_language_sheet_id: i32,
    #[doc = "source-name: IconLanguage"]
    pub icon_language: i32,
    #[doc = "source-name: _localizedIconRange"]
    pub _localized_icon_range: [crate::native::std::StdPair__uint__uint; 4],
    #[doc = "source-name: LocalizedIconRangeCount"]
    pub localized_icon_range_count: u32,
    pub __tail: [u8; 4],
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct IconSubFolder(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconSubFolder {
  #[doc = "source-name: ChineseSimplified"]
  pub const CHINESE_SIMPLIFIED: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconSubFolder {
  #[doc = "source-name: ChineseTraditional"]
  pub const CHINESE_TRADITIONAL: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconSubFolder {
  #[doc = "source-name: ChineseTraditional2"]
  pub const CHINESE_TRADITIONAL2: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconSubFolder {
  #[doc = "source-name: English"]
  pub const ENGLISH: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconSubFolder {
  #[doc = "source-name: French"]
  pub const FRENCH: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconSubFolder {
  #[doc = "source-name: German"]
  pub const GERMAN: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconSubFolder {
  #[doc = "source-name: HighQuality"]
  pub const HIGH_QUALITY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconSubFolder {
  #[doc = "source-name: Japanese"]
  pub const JAPANESE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconSubFolder {
  #[doc = "source-name: Korean"]
  pub const KOREAN: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconSubFolder {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconSubFolder {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkTextureResourceManager {
  /// source-name: UnloadTexture
  /// Generated native callable for UnloadTexture.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn unload_texture_62c32cbb55<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    texture_handle: *mut crate::native::client::system::resource::handle::TextureResourceHandle
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_62c32cbb556d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::resource::handle::TextureResourceHandle
      ) -> i32 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, texture_handle) });
    }
  }
}