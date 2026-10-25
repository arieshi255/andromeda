// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SchedulerResource {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Next"]
  pub next: *mut crate::native::client::system::scheduler::resource::SchedulerResource,
  #[doc = "source-name: Previous"]
  pub previous: *mut crate::native::client::system::scheduler::resource::SchedulerResource,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: Resource"]
  pub resource: *mut crate::native::client::system::resource::handle::ResourceHandle,
  pub __pad_2: [u8; 16],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::scheduler::resource::scheduler_resource_members::ResourceName,
  #[doc = "source-name: Unk1"]
  pub unk1: u32,
  #[doc = "source-name: Consumers"]
  pub consumers: u32,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::scheduler::resource::SchedulerResource {
  /// source-name: GetResourceData
  /// Generated native callable for GetResourceData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_resource_data_67b3d7a2ee<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    data_length: *mut u32
  ) -> Result<*mut u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_67b3d7a2ee67>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut u32) -> *mut u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, data_length) });
    }
  }
}