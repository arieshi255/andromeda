// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkaAnimationBinding {
  pub __storage: [u8; 88]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationBinding {
  #[doc = "source-name: Animation"]
  pub const ANIMATION_OFFSET: usize = 24;
  #[doc = "source-name: Animation"]
  pub unsafe fn animation(
    &self
  ) -> crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_animation_hkaanimation
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANIMATION_OFFSET).cast())
  }
  #[doc = "source-name: Animation"]
  pub unsafe fn set_animation(
    &mut self,
    value: crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_animation_hkaanimation
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ANIMATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationBinding {
  #[doc = "source-name: BlendHint"]
  pub const BLEND_HINT_OFFSET: usize = 80;
  #[doc = "source-name: BlendHint"]
  pub unsafe fn blend_hint(&self) -> crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_animation_animation_hkaanimationbinding_blendhintenum__sbyte{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BLEND_HINT_OFFSET).cast())
  }
  #[doc = "source-name: BlendHint"]
  pub unsafe fn set_blend_hint(
    &mut self,
    value: crate::native::havok::common::base::types::hkEnum__ffxivclientstructs_havok_animation_animation_hkaanimationbinding_blendhintenum__sbyte
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BLEND_HINT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationBinding {
  #[doc = "source-name: FloatTrackToFloatSlotIndices"]
  pub const FLOAT_TRACK_TO_FLOAT_SLOT_INDICES_OFFSET: usize = 48;
  #[doc = "source-name: FloatTrackToFloatSlotIndices"]
  pub unsafe fn float_track_to_float_slot_indices(
    &self
  ) -> crate::native::havok::common::base::container::array::hkArray__short {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FLOAT_TRACK_TO_FLOAT_SLOT_INDICES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FloatTrackToFloatSlotIndices"]
  pub unsafe fn set_float_track_to_float_slot_indices(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__short
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FLOAT_TRACK_TO_FLOAT_SLOT_INDICES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationBinding {
  #[doc = "source-name: OriginalSkeletonName"]
  pub const ORIGINAL_SKELETON_NAME_OFFSET: usize = 16;
  #[doc = "source-name: OriginalSkeletonName"]
  pub unsafe fn original_skeleton_name(&self) -> crate::native::havok::common::base::container::string::hkStringPtr {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORIGINAL_SKELETON_NAME_OFFSET).cast())
  }
  #[doc = "source-name: OriginalSkeletonName"]
  pub unsafe fn set_original_skeleton_name(
    &mut self,
    value: crate::native::havok::common::base::container::string::hkStringPtr
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ORIGINAL_SKELETON_NAME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationBinding {
  #[doc = "source-name: PartitionIndices"]
  pub const PARTITION_INDICES_OFFSET: usize = 64;
  #[doc = "source-name: PartitionIndices"]
  pub unsafe fn partition_indices(&self) -> crate::native::havok::common::base::container::array::hkArray__short {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARTITION_INDICES_OFFSET).cast())
  }
  #[doc = "source-name: PartitionIndices"]
  pub unsafe fn set_partition_indices(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__short
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PARTITION_INDICES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationBinding {
  #[doc = "source-name: TransformTrackToBoneIndices"]
  pub const TRANSFORM_TRACK_TO_BONE_INDICES_OFFSET: usize = 32;
  #[doc = "source-name: TransformTrackToBoneIndices"]
  pub unsafe fn transform_track_to_bone_indices(
    &self
  ) -> crate::native::havok::common::base::container::array::hkArray__short {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TRANSFORM_TRACK_TO_BONE_INDICES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TransformTrackToBoneIndices"]
  pub unsafe fn set_transform_track_to_bone_indices(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__short
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TRANSFORM_TRACK_TO_BONE_INDICES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationBinding {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::havok::animation::animation::hka_animation_binding_members::hkaAnimationBindingVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::havok::animation::animation::hka_animation_binding_members::hkaAnimationBindingVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationBinding {
  #[doc = "source-name: hkReferencedObject"]
  pub const HK_REFERENCED_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: hkReferencedObject"]
  pub unsafe fn hk_referenced_object(&self) -> crate::native::havok::common::base::object::hkReferencedObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HK_REFERENCED_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: hkReferencedObject"]
  pub unsafe fn set_hk_referenced_object(
    &mut self,
    value: crate::native::havok::common::base::object::hkReferencedObject
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HK_REFERENCED_OBJECT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationBinding {
  #[doc = "source-name: hkReferencedObject.MemSizeAndRefCount"]
  pub const BASE_HK_REFERENCED_OBJECT_MEM_SIZE_AND_REF_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: hkReferencedObject.MemSizeAndRefCount"]
  pub unsafe fn base_hk_referenced_object_mem_size_and_ref_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_REFERENCED_OBJECT_MEM_SIZE_AND_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationBinding {
  #[doc = "source-name: hkReferencedObject.VirtualTable"]
  pub const BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: hkReferencedObject.VirtualTable"]  pub unsafe fn base_hk_referenced_object_virtual_table_ptr(&self) -> *const *mut crate::native::havok::common::base::object::hk_referenced_object_members::hkReferencedObjectVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationBinding {
  #[doc = "source-name: hkReferencedObject.hkBaseObject"]
  pub const BASE_HK_REFERENCED_OBJECT_HK_BASE_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: hkReferencedObject.hkBaseObject"]
  pub unsafe fn base_hk_referenced_object_hk_base_object_ptr(
    &self
  ) -> *const crate::native::havok::common::base::object::hkBaseObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_REFERENCED_OBJECT_HK_BASE_OBJECT_OFFSET)
      .cast()
  }
}
