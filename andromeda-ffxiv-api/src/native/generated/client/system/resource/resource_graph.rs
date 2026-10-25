// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct ResourceGraph {
  #[doc = "source-name: _containers"]
  pub _containers: [crate::native::client::system::resource::resource_graph_members::CategoryContainer; 20]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::resource::ResourceGraph {
  /// source-name: FindResourceHandle
  /// Generated native callable for FindResourceHandle.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn find_resource_handle_e57b19d2b2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    category: *mut crate::native::client::system::resource::ResourceCategory,
    type_: *mut u32,
    hash: *mut u32
  ) -> Result<*mut crate::native::client::system::resource::handle::ResourceHandle, crate::native::support::CallError>
  {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e57b19d2b212>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut crate::native::client::system::resource::ResourceCategory, *mut u32, *mut u32) -> *mut crate::native::client::system::resource::handle::ResourceHandle = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, category, type_, hash) });
    }
  }
}