// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkaMeshBinding {
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaMeshBinding {
  #[doc = "source-name: BoneFromSkinMeshTransforms"]
  pub const BONE_FROM_SKIN_MESH_TRANSFORMS_OFFSET: usize = 64;
  #[doc = "source-name: BoneFromSkinMeshTransforms"]
  pub unsafe fn bone_from_skin_mesh_transforms(&self) -> crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_matrix_hktransformf{
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::BONE_FROM_SKIN_MESH_TRANSFORMS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: BoneFromSkinMeshTransforms"]
  pub unsafe fn set_bone_from_skin_mesh_transforms(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_math_matrix_hktransformf
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BONE_FROM_SKIN_MESH_TRANSFORMS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaMeshBinding {
  #[doc = "source-name: Mappings"]
  pub const MAPPINGS_OFFSET: usize = 48;
  #[doc = "source-name: Mappings"]
  pub unsafe fn mappings(&self) -> crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding_mapping{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAPPINGS_OFFSET).cast())
  }
  #[doc = "source-name: Mappings"]
  pub unsafe fn set_mappings(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding_mapping
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAPPINGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaMeshBinding {
  #[doc = "source-name: Mesh"]
  pub const MESH_OFFSET: usize = 16;
  #[doc = "source-name: Mesh"]
  pub unsafe fn mesh(
    &self
  ) -> crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_scenedata_mesh_hkxmesh {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MESH_OFFSET).cast())
  }
  #[doc = "source-name: Mesh"]
  pub unsafe fn set_mesh(
    &mut self,
    value: crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_common_scenedata_mesh_hkxmesh
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MESH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaMeshBinding {
  #[doc = "source-name: Name"]
  pub const NAME_OFFSET: usize = 32;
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
impl hkaMeshBinding {
  #[doc = "source-name: OriginalSkeletonName"]
  pub const ORIGINAL_SKELETON_NAME_OFFSET: usize = 24;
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
impl hkaMeshBinding {
  #[doc = "source-name: Skeleton"]
  pub const SKELETON_OFFSET: usize = 40;
  #[doc = "source-name: Skeleton"]
  pub unsafe fn skeleton(
    &self
  ) -> crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_rig_hkaskeleton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SKELETON_OFFSET).cast())
  }
  #[doc = "source-name: Skeleton"]
  pub unsafe fn set_skeleton(
    &mut self,
    value: crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_rig_hkaskeleton
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SKELETON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaMeshBinding {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::havok::animation::deform::skinning::hka_mesh_binding_members::hkaMeshBindingVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::havok::animation::deform::skinning::hka_mesh_binding_members::hkaMeshBindingVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaMeshBinding {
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
impl hkaMeshBinding {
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
impl hkaMeshBinding {
  #[doc = "source-name: hkReferencedObject.VirtualTable"]
  pub const BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: hkReferencedObject.VirtualTable"]  pub unsafe fn base_hk_referenced_object_virtual_table_ptr(&self) -> *const *mut crate::native::havok::common::base::object::hk_referenced_object_members::hkReferencedObjectVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaMeshBinding {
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
