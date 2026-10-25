// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct hkReferencedObject {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkReferencedObject {
  #[doc = "source-name: MemSizeAndRefCount"]
  pub const MEM_SIZE_AND_REF_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: MemSizeAndRefCount"]
  pub unsafe fn mem_size_and_ref_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MEM_SIZE_AND_REF_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: MemSizeAndRefCount"]
  pub unsafe fn set_mem_size_and_ref_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MEM_SIZE_AND_REF_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkReferencedObject {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::havok::common::base::object::hk_referenced_object_members::hkReferencedObjectVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::havok::common::base::object::hk_referenced_object_members::hkReferencedObjectVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkReferencedObject {
  #[doc = "source-name: hkBaseObject"]
  pub const HK_BASE_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: hkBaseObject"]
  pub unsafe fn hk_base_object(&self) -> crate::native::havok::common::base::object::hkBaseObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HK_BASE_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: hkBaseObject"]
  pub unsafe fn set_hk_base_object(&mut self, value: crate::native::havok::common::base::object::hkBaseObject) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HK_BASE_OBJECT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkReferencedObject {
  #[doc = "source-name: hkBaseObject.VirtualTable"]
  pub const BASE_HK_BASE_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: hkBaseObject.VirtualTable"]
  pub unsafe fn base_hk_base_object_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::havok::common::base::object::hk_base_object_members::hkBaseObjectVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_HK_BASE_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::common::base::object::hkReferencedObject {
  /// source-name: RemoveReference
  /// Generated native callable for RemoveReference.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn remove_reference_45e46b7907<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_45e46b790743>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}