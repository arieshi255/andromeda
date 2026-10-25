// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkClassNameRegistry {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkClassNameRegistry {
  #[doc = "source-name: ClassVersion"]
  pub const CLASS_VERSION_OFFSET: usize = 32;
  #[doc = "source-name: ClassVersion"]
  pub unsafe fn class_version(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_VERSION_OFFSET).cast())
  }
  #[doc = "source-name: ClassVersion"]
  pub unsafe fn set_class_version(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CLASS_VERSION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkClassNameRegistry {
  #[doc = "source-name: Classes"]
  pub const CLASSES_OFFSET: usize = 24;
  #[doc = "source-name: Classes"]
  pub unsafe fn classes(&self) -> *mut crate::native::havok::common::base::reflection::hkClass {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASSES_OFFSET).cast())
  }
  #[doc = "source-name: Classes"]
  pub unsafe fn set_classes(&mut self, value: *mut crate::native::havok::common::base::reflection::hkClass) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CLASSES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkClassNameRegistry {
  #[doc = "source-name: Name"]
  pub const NAME_OFFSET: usize = 16;
  #[doc = "source-name: Name"]
  pub unsafe fn name(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAME_OFFSET).cast())
  }
  #[doc = "source-name: Name"]
  pub unsafe fn set_name(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkClassNameRegistry {
  #[doc = "source-name: Ready"]
  pub const READY_OFFSET: usize = 36;
  #[doc = "source-name: Ready"]
  pub unsafe fn ready(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::READY_OFFSET).cast())
  }
  #[doc = "source-name: Ready"]
  pub unsafe fn set_ready(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::READY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkClassNameRegistry {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::havok::common::base::reflection::registry::hk_class_name_registry_members::hkClassNameRegistryVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::havok::common::base::reflection::registry::hk_class_name_registry_members::hkClassNameRegistryVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkClassNameRegistry {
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
impl hkClassNameRegistry {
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
impl hkClassNameRegistry {
  #[doc = "source-name: hkReferencedObject.VirtualTable"]
  pub const BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: hkReferencedObject.VirtualTable"]  pub unsafe fn base_hk_referenced_object_virtual_table_ptr(&self) -> *const *mut crate::native::havok::common::base::object::hk_referenced_object_members::hkReferencedObjectVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkClassNameRegistry {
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
