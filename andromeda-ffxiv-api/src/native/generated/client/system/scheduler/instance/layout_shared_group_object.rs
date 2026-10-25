// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LayoutSharedGroupObject {
  pub __storage: [u8; 160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutSharedGroupObject {
  #[doc = "source-name: Instance"]
  pub const INSTANCE_OFFSET: usize = 128;
  #[doc = "source-name: Instance"]
  pub unsafe fn instance(&self) -> *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INSTANCE_OFFSET).cast())
  }
  #[doc = "source-name: Instance"]
  pub unsafe fn set_instance(
    &mut self,
    value: *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INSTANCE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutSharedGroupObject {
  #[doc = "source-name: LayoutReferenceObject"]
  pub const LAYOUT_REFERENCE_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: LayoutReferenceObject"]
  pub unsafe fn layout_reference_object(
    &self
  ) -> crate::native::client::system::scheduler::instance::LayoutReferenceObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAYOUT_REFERENCE_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: LayoutReferenceObject"]
  pub unsafe fn set_layout_reference_object(
    &mut self,
    value: crate::native::client::system::scheduler::instance::LayoutReferenceObject
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LAYOUT_REFERENCE_OBJECT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutSharedGroupObject {
  #[doc = "source-name: SubIdToInstance"]
  pub const SUB_ID_TO_INSTANCE_OFFSET: usize = 136;
  #[doc = "source-name: SubIdToInstance"]
  pub unsafe fn sub_id_to_instance(&self) -> crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_scheduler_instance_layoutreferenceobject{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUB_ID_TO_INSTANCE_OFFSET).cast())
  }
  #[doc = "source-name: SubIdToInstance"]
  pub unsafe fn set_sub_id_to_instance(
    &mut self,
    value: crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_scheduler_instance_layoutreferenceobject
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SUB_ID_TO_INSTANCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutSharedGroupObject {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::system::scheduler::instance::layout_shared_group_object_members::LayoutSharedGroupObjectVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::scheduler::instance::layout_shared_group_object_members::LayoutSharedGroupObjectVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutSharedGroupObject {
  #[doc = "source-name: LayoutReferenceObject.SchedulerInstanceObject"]
  pub const BASE_LAYOUT_REFERENCE_OBJECT_SCHEDULER_INSTANCE_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: LayoutReferenceObject.SchedulerInstanceObject"]
  pub unsafe fn base_layout_reference_object_scheduler_instance_object_ptr(
    &self
  ) -> *const crate::native::client::system::scheduler::SchedulerInstanceObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_LAYOUT_REFERENCE_OBJECT_SCHEDULER_INSTANCE_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LayoutSharedGroupObject {
  #[doc = "source-name: LayoutReferenceObject.VirtualTable"]
  pub const BASE_LAYOUT_REFERENCE_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: LayoutReferenceObject.VirtualTable"]  pub unsafe fn base_layout_reference_object_virtual_table_ptr(&self) -> *const *mut crate::native::client::system::scheduler::instance::layout_reference_object_members::LayoutReferenceObjectVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_LAYOUT_REFERENCE_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::scheduler::instance::LayoutSharedGroupObject {
  /// source-name: InsertObject
  /// Generated native callable for InsertObject.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn insert_object_35e6e8cff0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    inst: *mut crate::native::client::layout_engine::ILayoutInstance
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_35e6e8cff0cb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::layout_engine::ILayoutInstance
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, inst) });
    }
  }
}