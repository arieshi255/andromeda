// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DrawFlags(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawFlags {
  #[doc = "source-name: Italic"]
  pub const ITALIC: Self = Self(134217728);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DrawFlags {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Font {
    #[doc = "source-name: _textureResourceHandles"]
    pub _texture_resource_handles: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_textureresourcehandle; 10],
    #[doc = "source-name: FontdataResourceHandle"]
    pub fontdata_resource_handle: *mut crate::native::client::system::resource::handle::ResourceHandle,
    #[doc = "source-name: _textures"]
    pub _textures: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 10],
    #[doc = "source-name: GlyphCount"]
    pub glyph_count: u32,
    #[doc = "source-name: KerningCount"]
    pub kerning_count: u32,
    pub __pad_0: [u8; 4],
    #[doc = "source-name: TextureWidth"]
    pub texture_width: u16,
    #[doc = "source-name: TextureHeight"]
    pub texture_height: u16,
    #[doc = "source-name: Size"]
    pub size: f32,
    #[doc = "source-name: LineHeight"]
    pub line_height: i32,
    #[doc = "source-name: Ascent"]
    pub ascent: i32,
    pub __pad_1: [u8; 4],
    #[doc = "source-name: Glyphs"]
    pub glyphs: *mut crate::native::component::gui::atk_font_manager_members::Glyph,
    #[doc = "source-name: GlyphMap"]
    pub glyph_map: *mut crate::native::std::StdUnorderedMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkfontmanager_glyph,
    #[doc = "source-name: Kerning"]
    pub kerning: *mut crate::native::component::gui::atk_font_manager_members::KerningEntry,
    #[doc = "source-name: Secondary"]
    pub secondary: *mut crate::native::component::gui::atk_font_manager_members::Font,
    #[doc = "source-name: SecondaryRatio"]
    pub secondary_ratio: f32,
    pub __pad_2: [u8; 4],
    #[doc = "source-name: TextureCount"]
    pub texture_count: u16,
    #[doc = "source-name: Flags"]
    pub flags: crate::native::component::gui::atk_font_manager_members::FontFlags,
    #[doc = "source-name: DirectIndexFirst"]
    pub direct_index_first: u8,
    #[doc = "source-name: ItalicCorrection"]
    pub italic_correction: i8,
    #[doc = "source-name: CjkSpacing"]
    pub cjk_spacing: i8,
    pub __tail: [u8; 2],
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FontFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FontFlags {
  #[doc = "source-name: Built"]
  pub const BUILT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FontFlags {
  #[doc = "source-name: DirectIndex"]
  pub const DIRECT_INDEX: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FontFlags {
  #[doc = "source-name: Ready"]
  pub const READY: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FontFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FontSet {
  pub __pad_0: [u8; 300],
  #[doc = "source-name: ScaledSizeY"]
  pub scaled_size_y: f32,
  #[doc = "source-name: NodeScaleX"]
  pub node_scale_x: f32,
  #[doc = "source-name: NodeScaleY"]
  pub node_scale_y: f32,
  pub __pad_1: [u8; 32],
  #[doc = "source-name: DrawFlags"]
  pub draw_flags: crate::native::component::gui::atk_font_manager_members::DrawFlags,
  pub __pad_2: [u8; 244],
  #[doc = "source-name: CurrentFont"]
  pub current_font: *mut crate::native::component::gui::atk_font_manager_members::Font,
  #[doc = "source-name: CurrentFontSize"]
  pub current_font_size: f32,
  pub __tail: [u8; 28]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FontTableEntry {
  #[doc = "source-name: TextureCount"]
  pub texture_count: u64,
  #[doc = "source-name: TextureNameFormat"]
  pub texture_name_format: *const core::ffi::c_char,
  #[doc = "source-name: FdtName"]
  pub fdt_name: *const core::ffi::c_char
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GfdFont {
  #[doc = "source-name: TextureResourceHandle"]
  pub texture_resource_handle: *mut crate::native::client::system::resource::handle::TextureResourceHandle,
  #[doc = "source-name: GfdResourceHandle"]
  pub gfd_resource_handle: *mut crate::native::client::system::resource::handle::ResourceHandle,
  #[doc = "source-name: Texture"]
  pub texture: *mut crate::native::client::graphics::kernel::Texture,
  pub __tail: [u8; 24]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Glyph {
  #[doc = "source-name: Utf8Value"]
  pub utf8_value: u32,
  #[doc = "source-name: _packed"]
  pub _packed: u32,
  #[doc = "source-name: Width"]
  pub width: u8,
  #[doc = "source-name: Height"]
  pub height: u8,
  #[doc = "source-name: OffsetX"]
  pub offset_x: i8,
  #[doc = "source-name: OffsetY"]
  pub offset_y: i8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Icon2RemapEntry {
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: RemappedIconId"]
  pub remapped_icon_id: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct KerningEntry {
  #[doc = "source-name: Left"]
  pub left: u32,
  #[doc = "source-name: Right"]
  pub right: u32,
  #[doc = "source-name: Adjustment"]
  pub adjustment: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::atk_font_manager_members::FontSet {
  /// source-name: GetGlyph
  /// Generated native callable for GetGlyph.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_glyph_c955a61cfc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    utf8_value: u32,
    font: *mut crate::native::component::gui::atk_font_manager_members::Font
  ) -> Result<*mut crate::native::component::gui::atk_font_manager_members::Glyph, crate::native::support::CallError>
  {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c955a61cfcd2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, *mut crate::native::component::gui::atk_font_manager_members::Font) -> *mut crate::native::component::gui::atk_font_manager_members::Glyph = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, utf8_value, font) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::atk_font_manager_members::FontSet {
  /// source-name: PickFont
  /// Generated native callable for PickFont.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn pick_font_291eb4d27a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    use_cache: u8
  ) -> Result<*mut crate::native::component::gui::atk_font_manager_members::Font, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_291eb4d27a70>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> *mut crate::native::component::gui::atk_font_manager_members::Font = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, use_cache) });
    }
  }
}