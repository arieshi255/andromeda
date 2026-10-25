// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CollisionPlane {
  pub __storage: [u8; 224]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionPlane {
  #[doc = "source-name: CollisionBase"]
  pub const COLLISION_BASE_OFFSET: usize = 0;
  #[doc = "source-name: CollisionBase"]
  pub unsafe fn collision_base(&self) -> crate::native::client::graphics::physics::CollisionBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLLISION_BASE_OFFSET).cast())
  }
  #[doc = "source-name: CollisionBase"]
  pub unsafe fn set_collision_base(&mut self, value: crate::native::client::graphics::physics::CollisionBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COLLISION_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionPlane {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::physics::collision_plane_members::CollisionPlaneVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::physics::collision_plane_members::CollisionPlaneVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionPlane {
  #[doc = "source-name: CollisionBase.RefCount"]
  pub const BASE_COLLISION_BASE_REF_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: CollisionBase.RefCount"]
  pub unsafe fn base_collision_base_ref_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_COLLISION_BASE_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionPlane {
  #[doc = "source-name: CollisionBase.ReferencedClassBase"]
  pub const BASE_COLLISION_BASE_REFERENCED_CLASS_BASE_OFFSET: usize = 0;
  #[doc = "source-name: CollisionBase.ReferencedClassBase"]
  pub unsafe fn base_collision_base_referenced_class_base_ptr(
    &self
  ) -> *const crate::native::client::graphics::ReferencedClassBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_COLLISION_BASE_REFERENCED_CLASS_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionPlane {
  #[doc = "source-name: CollisionBase.Shape"]
  pub const BASE_COLLISION_BASE_SHAPE_OFFSET: usize = 128;
  #[doc = "source-name: CollisionBase.Shape"]
  pub unsafe fn base_collision_base_shape_ptr(
    &self
  ) -> *const crate::native::client::graphics::physics::CollisionShape {
    (self as *const Self as *const u8)
      .add(Self::BASE_COLLISION_BASE_SHAPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionPlane {
  #[doc = "source-name: CollisionBase.VirtualTable"]
  pub const BASE_COLLISION_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: CollisionBase.VirtualTable"]
  pub unsafe fn base_collision_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::physics::collision_base_members::CollisionBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_COLLISION_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
