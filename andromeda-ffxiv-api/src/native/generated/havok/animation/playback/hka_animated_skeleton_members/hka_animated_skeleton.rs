// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BoneAnnotation {
  #[doc = "source-name: BoneId"]
  pub bone_id: u16,
  pub __pad_0: [u8; 6],
  #[doc = "source-name: Annotation"]
  pub annotation: crate::native::havok::animation::animation::hka_annotation_track_members::Annotation
}
