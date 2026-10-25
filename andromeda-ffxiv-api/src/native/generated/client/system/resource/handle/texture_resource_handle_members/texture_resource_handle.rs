// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct TexFileHeader {
  #[doc = "source-name: Type"]
  pub type_: crate::native::client::graphics::kernel::TextureFlags,
  #[doc = "source-name: Format"]
  pub format: crate::native::client::graphics::kernel::TextureFormat,
  #[doc = "source-name: Width"]
  pub width: u16,
  #[doc = "source-name: Height"]
  pub height: u16,
  #[doc = "source-name: Depth"]
  pub depth: u16,
  #[doc = "source-name: MipCountAndFlag"]
  pub mip_count_and_flag: u8,
  #[doc = "source-name: ArraySize"]
  pub array_size: u8,
  #[doc = "source-name: _lodOffsets"]
  pub _lod_offsets: [u32; 3],
  #[doc = "source-name: _offsetsToSurfaces"]
  pub _offsets_to_surfaces: [u32; 13]
}
