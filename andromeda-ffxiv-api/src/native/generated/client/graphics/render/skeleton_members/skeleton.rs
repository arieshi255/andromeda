// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Bone {
  #[doc = "source-name: BoneName"]
  pub bone_name: crate::native::std::StdString,
  #[doc = "source-name: BoneIndex"]
  pub bone_index: u32,
  pub __tail: [u8; 28]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct BoneIndexMask {
  #[doc = "source-name: SkeletonIdxBoneIdx"]
  pub skeleton_idx_bone_idx: u16
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SortedSkeleton {
  #[doc = "source-name: Skeleton"]
  pub skeleton: *mut crate::native::client::graphics::render::Skeleton,
  #[doc = "source-name: Depth"]
  pub depth: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct SortedSkeletonList {
  pub __storage: [u8; 34816]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SortedSkeletonList {
  #[doc = "source-name: _depthChanged"]
  pub const _DEPTH_CHANGED_OFFSET: usize = 32768;
  #[doc = "source-name: _depthChanged"]
  pub unsafe fn _depth_changed(&self) -> [u8; 2048] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DEPTH_CHANGED_OFFSET).cast())
  }
  #[doc = "source-name: _depthChanged"]
  pub unsafe fn set__depth_changed(&mut self, value: [u8; 2048]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_DEPTH_CHANGED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SortedSkeletonList {
  #[doc = "source-name: _entries"]
  pub const _ENTRIES_OFFSET: usize = 0;
  #[doc = "source-name: _entries"]
  pub unsafe fn _entries(&self) -> [crate::native::client::graphics::render::skeleton_members::SortedSkeleton; 2048] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: _entries"]
  pub unsafe fn set__entries(
    &mut self,
    value: [crate::native::client::graphics::render::skeleton_members::SortedSkeleton; 2048]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ENTRIES_OFFSET).cast(), value);
  }
}
