// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ConstraintAttract {
  pub __storage: [u8; 96]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConstraintAttract {
  #[doc = "source-name: ConstraintBase"]
  pub const CONSTRAINT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: ConstraintBase"]
  pub unsafe fn constraint_base(&self) -> crate::native::client::graphics::physics::ConstraintBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONSTRAINT_BASE_OFFSET).cast())
  }
  #[doc = "source-name: ConstraintBase"]
  pub unsafe fn set_constraint_base(&mut self, value: crate::native::client::graphics::physics::ConstraintBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONSTRAINT_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConstraintAttract {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::physics::constraint_attract_members::ConstraintAttractVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::physics::constraint_attract_members::ConstraintAttractVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConstraintAttract {
  #[doc = "source-name: ConstraintBase.Skeleton"]
  pub const BASE_CONSTRAINT_BASE_SKELETON_OFFSET: usize = 8;
  #[doc = "source-name: ConstraintBase.Skeleton"]
  pub unsafe fn base_constraint_base_skeleton_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::render::Skeleton {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONSTRAINT_BASE_SKELETON_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConstraintAttract {
  #[doc = "source-name: ConstraintBase.Type"]
  pub const BASE_CONSTRAINT_BASE_TYPE__OFFSET: usize = 16;
  #[doc = "source-name: ConstraintBase.Type"]
  pub unsafe fn base_constraint_base_type__ptr(
    &self
  ) -> *const crate::native::client::graphics::physics::ConstraintType {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONSTRAINT_BASE_TYPE__OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ConstraintAttract {
  #[doc = "source-name: ConstraintBase.VirtualTable"]
  pub const BASE_CONSTRAINT_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ConstraintBase.VirtualTable"]
  pub unsafe fn base_constraint_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::physics::constraint_base_members::ConstraintBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONSTRAINT_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::physics::ConstraintAttract {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_d3a033d168<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::graphics::physics::ConstraintAttract, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d3a033d1682f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::client::graphics::physics::ConstraintAttract = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}