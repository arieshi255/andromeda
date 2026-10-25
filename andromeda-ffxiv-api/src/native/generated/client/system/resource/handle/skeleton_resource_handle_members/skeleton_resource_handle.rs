// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SkeletonHeader {
  #[doc = "source-name: SklbMagic"]
  pub sklb_magic: u32,
  #[doc = "source-name: SklbVersion"]
  pub sklb_version: u32,
  #[doc = "source-name: LayerOffset"]
  pub layer_offset: u32,
  #[doc = "source-name: SklbOffset"]
  pub sklb_offset: u32,
  #[doc = "source-name: ConnectBoneIndex"]
  pub connect_bone_index: u16,
  #[doc = "source-name: pad"]
  pub pad: u16,
  #[doc = "source-name: CharacterId"]
  pub character_id: u32,
  #[doc = "source-name: _skeletonMappers"]
  pub _skeleton_mappers: [u32; 4],
  #[doc = "source-name: _connectBoneIds"]
  pub _connect_bone_ids: [u16; 4]
}
