// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkaSkeleton {
  pub __storage: [u8; 136]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaSkeleton {
  #[doc = "source-name: Bones"]
  pub const BONES_OFFSET: usize = 40;
  #[doc = "source-name: Bones"]
  pub unsafe fn bones(
    &self
  ) -> crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkabone {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BONES_OFFSET).cast())
  }
  #[doc = "source-name: Bones"]
  pub unsafe fn set_bones(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkabone
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BONES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaSkeleton {
  #[doc = "source-name: FloatSlots"]
  pub const FLOAT_SLOTS_OFFSET: usize = 88;
  #[doc = "source-name: FloatSlots"]
  pub unsafe fn float_slots(&self) -> crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_container_string_hkstringptr{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLOAT_SLOTS_OFFSET).cast())
  }
  #[doc = "source-name: FloatSlots"]
  pub unsafe fn set_float_slots(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_container_string_hkstringptr
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLOAT_SLOTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaSkeleton {
  #[doc = "source-name: LocalFrames"]
  pub const LOCAL_FRAMES_OFFSET: usize = 104;
  #[doc = "source-name: LocalFrames"]
  pub unsafe fn local_frames(&self) -> crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkaskeleton_localframeonbone{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOCAL_FRAMES_OFFSET).cast())
  }
  #[doc = "source-name: LocalFrames"]
  pub unsafe fn set_local_frames(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkaskeleton_localframeonbone
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOCAL_FRAMES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaSkeleton {
  #[doc = "source-name: Name"]
  pub const NAME_OFFSET: usize = 16;
  #[doc = "source-name: Name"]
  pub unsafe fn name(&self) -> crate::native::havok::common::base::container::string::hkStringPtr {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAME_OFFSET).cast())
  }
  #[doc = "source-name: Name"]
  pub unsafe fn set_name(&mut self, value: crate::native::havok::common::base::container::string::hkStringPtr) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaSkeleton {
  #[doc = "source-name: ParentIndices"]
  pub const PARENT_INDICES_OFFSET: usize = 24;
  #[doc = "source-name: ParentIndices"]
  pub unsafe fn parent_indices(&self) -> crate::native::havok::common::base::container::array::hkArray__short {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARENT_INDICES_OFFSET).cast())
  }
  #[doc = "source-name: ParentIndices"]
  pub unsafe fn set_parent_indices(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__short
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PARENT_INDICES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaSkeleton {
  #[doc = "source-name: Partitions"]
  pub const PARTITIONS_OFFSET: usize = 120;
  #[doc = "source-name: Partitions"]
  pub unsafe fn partitions(&self) -> crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkaskeleton_partition{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARTITIONS_OFFSET).cast())
  }
  #[doc = "source-name: Partitions"]
  pub unsafe fn set_partitions(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_rig_hkaskeleton_partition
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PARTITIONS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaSkeleton {
  #[doc = "source-name: ReferenceFloats"]
  pub const REFERENCE_FLOATS_OFFSET: usize = 72;
  #[doc = "source-name: ReferenceFloats"]
  pub unsafe fn reference_floats(&self) -> crate::native::havok::common::base::container::array::hkArray__float {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REFERENCE_FLOATS_OFFSET).cast())
  }
  #[doc = "source-name: ReferenceFloats"]
  pub unsafe fn set_reference_floats(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__float
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REFERENCE_FLOATS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaSkeleton {
  #[doc = "source-name: ReferencePose"]
  pub const REFERENCE_POSE_OFFSET: usize = 56;
  #[doc = "source-name: ReferencePose"]
  pub unsafe fn reference_pose(&self) -> crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REFERENCE_POSE_OFFSET).cast())
  }
  #[doc = "source-name: ReferencePose"]
  pub unsafe fn set_reference_pose(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_qstransform_hkqstransformf
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REFERENCE_POSE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaSkeleton {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::havok::animation::rig::hka_skeleton_members::hkaSkeletonVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::havok::animation::rig::hka_skeleton_members::hkaSkeletonVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaSkeleton {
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
impl hkaSkeleton {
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
impl hkaSkeleton {
  #[doc = "source-name: hkReferencedObject.VirtualTable"]
  pub const BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: hkReferencedObject.VirtualTable"]  pub unsafe fn base_hk_referenced_object_virtual_table_ptr(&self) -> *const *mut crate::native::havok::common::base::object::hk_referenced_object_members::hkReferencedObjectVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaSkeleton {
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
