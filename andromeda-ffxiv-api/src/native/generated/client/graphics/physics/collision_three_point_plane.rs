// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CollisionThreePointPlane {
  pub __storage: [u8; 288]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionThreePointPlane {
  #[doc = "source-name: CollisionPlane"]
  pub const COLLISION_PLANE_OFFSET: usize = 0;
  #[doc = "source-name: CollisionPlane"]
  pub unsafe fn collision_plane(&self) -> crate::native::client::graphics::physics::CollisionPlane {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLLISION_PLANE_OFFSET).cast())
  }
  #[doc = "source-name: CollisionPlane"]
  pub unsafe fn set_collision_plane(&mut self, value: crate::native::client::graphics::physics::CollisionPlane) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COLLISION_PLANE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionThreePointPlane {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::graphics::physics::collision_three_point_plane_members::CollisionThreePointPlaneVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::physics::collision_three_point_plane_members::CollisionThreePointPlaneVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionThreePointPlane {
  #[doc = "source-name: CollisionPlane.CollisionBase"]
  pub const BASE_COLLISION_PLANE_COLLISION_BASE_OFFSET: usize = 0;
  #[doc = "source-name: CollisionPlane.CollisionBase"]
  pub unsafe fn base_collision_plane_collision_base_ptr(
    &self
  ) -> *const crate::native::client::graphics::physics::CollisionBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_COLLISION_PLANE_COLLISION_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionThreePointPlane {
  #[doc = "source-name: CollisionPlane.RefCount"]
  pub const BASE_COLLISION_PLANE_REF_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: CollisionPlane.RefCount"]
  pub unsafe fn base_collision_plane_ref_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_COLLISION_PLANE_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionThreePointPlane {
  #[doc = "source-name: CollisionPlane.Shape"]
  pub const BASE_COLLISION_PLANE_SHAPE_OFFSET: usize = 128;
  #[doc = "source-name: CollisionPlane.Shape"]
  pub unsafe fn base_collision_plane_shape_ptr(
    &self
  ) -> *const crate::native::client::graphics::physics::CollisionShape {
    (self as *const Self as *const u8)
      .add(Self::BASE_COLLISION_PLANE_SHAPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionThreePointPlane {
  #[doc = "source-name: CollisionPlane.VirtualTable"]
  pub const BASE_COLLISION_PLANE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: CollisionPlane.VirtualTable"]
  pub unsafe fn base_collision_plane_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::physics::collision_plane_members::CollisionPlaneVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_COLLISION_PLANE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::physics::CollisionThreePointPlane {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_14d878abd8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::graphics::physics::CollisionThreePointPlane, crate::native::support::CallError>
  {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_14d878abd843>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::client::graphics::physics::CollisionThreePointPlane = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}