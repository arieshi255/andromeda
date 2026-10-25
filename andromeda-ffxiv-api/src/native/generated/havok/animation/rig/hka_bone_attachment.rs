// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkaBoneAttachment {
  pub __storage: [u8; 112]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaBoneAttachment {
  #[doc = "source-name: Attachment"]
  pub const ATTACHMENT_OFFSET: usize = 88;
  #[doc = "source-name: Attachment"]
  pub unsafe fn attachment(&self) -> crate::native::havok::common::base::types::hkRefVariant {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTACHMENT_OFFSET).cast())
  }
  #[doc = "source-name: Attachment"]
  pub unsafe fn set_attachment(&mut self, value: crate::native::havok::common::base::types::hkRefVariant) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATTACHMENT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaBoneAttachment {
  #[doc = "source-name: BoneFromAttachment"]
  pub const BONE_FROM_ATTACHMENT_OFFSET: usize = 24;
  #[doc = "source-name: BoneFromAttachment"]
  pub unsafe fn bone_from_attachment(&self) -> crate::native::havok::common::base::math::matrix::hkMatrix4f {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BONE_FROM_ATTACHMENT_OFFSET).cast())
  }
  #[doc = "source-name: BoneFromAttachment"]
  pub unsafe fn set_bone_from_attachment(
    &mut self,
    value: crate::native::havok::common::base::math::matrix::hkMatrix4f
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BONE_FROM_ATTACHMENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaBoneAttachment {
  #[doc = "source-name: BoneIndex"]
  pub const BONE_INDEX_OFFSET: usize = 104;
  #[doc = "source-name: BoneIndex"]
  pub unsafe fn bone_index(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BONE_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: BoneIndex"]
  pub unsafe fn set_bone_index(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BONE_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaBoneAttachment {
  #[doc = "source-name: Name"]
  pub const NAME_OFFSET: usize = 96;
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
impl hkaBoneAttachment {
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
impl hkaBoneAttachment {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::havok::animation::rig::hka_bone_attachment_members::hkaBoneAttachmentVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::havok::animation::rig::hka_bone_attachment_members::hkaBoneAttachmentVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaBoneAttachment {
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
impl hkaBoneAttachment {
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
impl hkaBoneAttachment {
  #[doc = "source-name: hkReferencedObject.VirtualTable"]
  pub const BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: hkReferencedObject.VirtualTable"]  pub unsafe fn base_hk_referenced_object_virtual_table_ptr(&self) -> *const *mut crate::native::havok::common::base::object::hk_referenced_object_members::hkReferencedObjectVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaBoneAttachment {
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
