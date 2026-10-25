// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BoneKineDriverModule {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Skeleton"]
  pub skeleton: *mut crate::native::client::graphics::render::Skeleton,
  pub __pad_1: [u8; 16],
  #[doc = "source-name: _partialSkeletonEntries"]
  pub _partial_skeleton_entries:
    [crate::native::client::graphics::physics::bone_kine_driver_module_members::PartialSkeletonEntry; 5],
  pub __tail: [u8; 8]
}
