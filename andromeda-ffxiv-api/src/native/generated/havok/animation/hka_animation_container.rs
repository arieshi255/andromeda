// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkaAnimationContainer {
  pub __storage: [u8; 96]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationContainer {
  #[doc = "source-name: Animations"]
  pub const ANIMATIONS_OFFSET: usize = 32;
  #[doc = "source-name: Animations"]
  pub unsafe fn animations(&self) -> crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_animation_hkaanimation{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANIMATIONS_OFFSET).cast())
  }
  #[doc = "source-name: Animations"]
  pub unsafe fn set_animations(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_animation_hkaanimation
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ANIMATIONS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationContainer {
  #[doc = "source-name: Attachments"]
  pub const ATTACHMENTS_OFFSET: usize = 64;
  #[doc = "source-name: Attachments"]
  pub unsafe fn attachments(&self) -> crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_rig_hkaboneattachment{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTACHMENTS_OFFSET).cast())
  }
  #[doc = "source-name: Attachments"]
  pub unsafe fn set_attachments(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_rig_hkaboneattachment
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATTACHMENTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationContainer {
  #[doc = "source-name: Bindings"]
  pub const BINDINGS_OFFSET: usize = 48;
  #[doc = "source-name: Bindings"]
  pub unsafe fn bindings(&self) -> crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_animation_hkaanimationbinding{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BINDINGS_OFFSET).cast())
  }
  #[doc = "source-name: Bindings"]
  pub unsafe fn set_bindings(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_animation_hkaanimationbinding
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BINDINGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationContainer {
  #[doc = "source-name: Skeletons"]
  pub const SKELETONS_OFFSET: usize = 16;
  #[doc = "source-name: Skeletons"]
  pub unsafe fn skeletons(&self) -> crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_rig_hkaskeleton{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SKELETONS_OFFSET).cast())
  }
  #[doc = "source-name: Skeletons"]
  pub unsafe fn set_skeletons(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_rig_hkaskeleton
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SKELETONS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationContainer {
  #[doc = "source-name: Skins"]
  pub const SKINS_OFFSET: usize = 80;
  #[doc = "source-name: Skins"]
  pub unsafe fn skins(&self) -> crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SKINS_OFFSET).cast())
  }
  #[doc = "source-name: Skins"]
  pub unsafe fn set_skins(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_common_base_types_hkrefptr_ffxivclientstructs_havok_animation_deform_skinning_hkameshbinding
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SKINS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationContainer {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::havok::animation::hka_animation_container_members::hkaAnimationContainerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::havok::animation::hka_animation_container_members::hkaAnimationContainerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationContainer {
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
impl hkaAnimationContainer {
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
impl hkaAnimationContainer {
  #[doc = "source-name: hkReferencedObject.VirtualTable"]
  pub const BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: hkReferencedObject.VirtualTable"]  pub unsafe fn base_hk_referenced_object_virtual_table_ptr(&self) -> *const *mut crate::native::havok::common::base::object::hk_referenced_object_members::hkReferencedObjectVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimationContainer {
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
