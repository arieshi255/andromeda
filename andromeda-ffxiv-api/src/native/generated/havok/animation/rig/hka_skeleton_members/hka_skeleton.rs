// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LocalFrameOnBone {
    #[doc = "source-name: LocalFrame"]
    pub local_frame: crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_base_types_geometry_localframe_hklocalframe,
    #[doc = "source-name: BoneIndex"]
    pub bone_index: i16,
    pub __tail: [u8; 6],
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Partition {
  #[doc = "source-name: Name"]
  pub name: crate::native::havok::common::base::container::string::hkStringPtr,
  #[doc = "source-name: StartBoneIndex"]
  pub start_bone_index: i16,
  #[doc = "source-name: NumBones"]
  pub num_bones: i16,
  pub __tail: [u8; 4]
}
