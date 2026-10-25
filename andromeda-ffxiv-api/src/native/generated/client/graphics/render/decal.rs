// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Decal {
  pub __storage: [u8; 112]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: ReferencedClassBase"]
  pub const REFERENCED_CLASS_BASE_OFFSET: usize = 0;
  #[doc = "source-name: ReferencedClassBase"]
  pub unsafe fn referenced_class_base(&self) -> crate::native::client::graphics::ReferencedClassBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REFERENCED_CLASS_BASE_OFFSET).cast())
  }
  #[doc = "source-name: ReferencedClassBase"]
  pub unsafe fn set_referenced_class_base(&mut self, value: crate::native::client::graphics::ReferencedClassBase) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REFERENCED_CLASS_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: Transform"]
  pub const TRANSFORM_OFFSET: usize = 24;
  #[doc = "source-name: Transform"]
  pub unsafe fn transform(&self) -> *mut crate::native::client::graphics::Transform {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSFORM_OFFSET).cast())
  }
  #[doc = "source-name: Transform"]
  pub unsafe fn set_transform(&mut self, value: *mut crate::native::client::graphics::Transform) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TRANSFORM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::graphics::render::decal_members::DecalVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::render::decal_members::DecalVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: ReferencedClassBase.RefCount"]
  pub const BASE_REFERENCED_CLASS_BASE_REF_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: ReferencedClassBase.RefCount"]
  pub unsafe fn base_referenced_class_base_ref_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_REFERENCED_CLASS_BASE_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Decal {
  #[doc = "source-name: ReferencedClassBase.VirtualTable"]
  pub const BASE_REFERENCED_CLASS_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ReferencedClassBase.VirtualTable"]
  pub unsafe fn base_referenced_class_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::referenced_class_base_members::ReferencedClassBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_REFERENCED_CLASS_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
