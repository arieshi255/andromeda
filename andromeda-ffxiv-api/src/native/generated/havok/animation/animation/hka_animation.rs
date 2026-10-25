// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkaAnimation {
  pub __storage: [u8; 56]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimation {
  #[doc = "source-name: AnnotationTracks"]
  pub const ANNOTATION_TRACKS_OFFSET: usize = 40;
  #[doc = "source-name: AnnotationTracks"]
  pub unsafe fn annotation_tracks(&self) -> crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_animation_hkaannotationtrack{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANNOTATION_TRACKS_OFFSET).cast())
  }
  #[doc = "source-name: AnnotationTracks"]
  pub unsafe fn set_annotation_tracks(
    &mut self,
    value: crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_havok_animation_animation_hkaannotationtrack
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ANNOTATION_TRACKS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimation {
  #[doc = "source-name: Duration"]
  pub const DURATION_OFFSET: usize = 20;
  #[doc = "source-name: Duration"]
  pub unsafe fn duration(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DURATION_OFFSET).cast())
  }
  #[doc = "source-name: Duration"]
  pub unsafe fn set_duration(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DURATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimation {
  #[doc = "source-name: ExtractedMotion"]
  pub const EXTRACTED_MOTION_OFFSET: usize = 32;
  #[doc = "source-name: ExtractedMotion"]
  pub unsafe fn extracted_motion(&self) -> crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_motion_hkaanimatedreferenceframe{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXTRACTED_MOTION_OFFSET).cast())
  }
  #[doc = "source-name: ExtractedMotion"]
  pub unsafe fn set_extracted_motion(
    &mut self,
    value: crate::native::havok::common::base::types::hkRefPtr__ffxivclientstructs_havok_animation_motion_hkaanimatedreferenceframe
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXTRACTED_MOTION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimation {
  #[doc = "source-name: NumberOfFloatTracks"]
  pub const NUMBER_OF_FLOAT_TRACKS_OFFSET: usize = 28;
  #[doc = "source-name: NumberOfFloatTracks"]
  pub unsafe fn number_of_float_tracks(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUMBER_OF_FLOAT_TRACKS_OFFSET).cast())
  }
  #[doc = "source-name: NumberOfFloatTracks"]
  pub unsafe fn set_number_of_float_tracks(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NUMBER_OF_FLOAT_TRACKS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimation {
  #[doc = "source-name: NumberOfTransformTracks"]
  pub const NUMBER_OF_TRANSFORM_TRACKS_OFFSET: usize = 24;
  #[doc = "source-name: NumberOfTransformTracks"]
  pub unsafe fn number_of_transform_tracks(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::NUMBER_OF_TRANSFORM_TRACKS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: NumberOfTransformTracks"]
  pub unsafe fn set_number_of_transform_tracks(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NUMBER_OF_TRANSFORM_TRACKS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimation {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 16;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(&self) -> crate::native::havok::animation::animation::hka_animation_members::AnimationType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(
    &mut self,
    value: crate::native::havok::animation::animation::hka_animation_members::AnimationType
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimation {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::havok::animation::animation::hka_animation_members::hkaAnimationVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::havok::animation::animation::hka_animation_members::hkaAnimationVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimation {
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
impl hkaAnimation {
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
impl hkaAnimation {
  #[doc = "source-name: hkReferencedObject.VirtualTable"]
  pub const BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: hkReferencedObject.VirtualTable"]  pub unsafe fn base_hk_referenced_object_virtual_table_ptr(&self) -> *const *mut crate::native::havok::common::base::object::hk_referenced_object_members::hkReferencedObjectVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_REFERENCED_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaAnimation {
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
