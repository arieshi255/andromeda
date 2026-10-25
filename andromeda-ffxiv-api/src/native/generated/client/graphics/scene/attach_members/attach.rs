// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Attachment {
  pub __pad_0: [u8; 2],
  #[doc = "source-name: BoneIndexMask"]
  pub bone_index_mask: crate::native::client::graphics::render::skeleton_members::BoneIndexMask,
  pub __pad_1: [u8; 12],
  #[doc = "source-name: ChildTransform"]
  pub child_transform: crate::native::havok::common::base::math::qs_transform::hkQsTransformf,
  pub __tail: [u8; 24]
}
