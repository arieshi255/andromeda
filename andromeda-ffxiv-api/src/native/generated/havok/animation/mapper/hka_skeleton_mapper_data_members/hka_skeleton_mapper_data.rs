// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ChainMapping {
  #[doc = "source-name: StartBoneA"]
  pub start_bone_a: i16,
  #[doc = "source-name: EndBoneA"]
  pub end_bone_a: i16,
  #[doc = "source-name: StartBoneB"]
  pub start_bone_b: i16,
  #[doc = "source-name: EndBoneB"]
  pub end_bone_b: i16,
  #[doc = "source-name: StartAFromBTransform"]
  pub start_a_from_b_transform: crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  #[doc = "source-name: EndAFromBTransform"]
  pub end_a_from_b_transform: crate::native::havok::common::base::math::qs_transform::hkQsTransformf
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MappingType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MappingType {
  #[doc = "source-name: Ragdoll"]
  pub const RAGDOLL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MappingType {
  #[doc = "source-name: Retargeting"]
  pub const RETARGETING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MappingType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct PartitionMappingRange {
  #[doc = "source-name: StartMappingIndex"]
  pub start_mapping_index: i32,
  #[doc = "source-name: NumMappings"]
  pub num_mappings: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SimpleMapping {
  #[doc = "source-name: BoneA"]
  pub bone_a: i16,
  #[doc = "source-name: BoneB"]
  pub bone_b: i16,
  #[doc = "source-name: AFromBTransform"]
  pub a_from_b_transform: crate::native::havok::common::base::math::qs_transform::hkQsTransformf
}
