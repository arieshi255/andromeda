// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct TeraFileHeader {
  #[doc = "source-name: Version"]
  pub version: u32,
  #[doc = "source-name: TileCount"]
  pub tile_count: u32,
  #[doc = "source-name: GridSize"]
  pub grid_size: u32,
  #[doc = "source-name: ClipDistance"]
  pub clip_distance: f32,
  #[doc = "source-name: Unk10"]
  pub unk10: f32,
  #[doc = "source-name: Flags"]
  pub flags: u32,
  pub __tail: [u8; 28]
}
