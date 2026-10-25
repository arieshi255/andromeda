// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ContentInventoryManager {
    pub __pad_0: [u8; 8],
    #[doc = "source-name: InventoryProviders"]
    pub inventory_providers: crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_contentinventoryprovider,
    #[doc = "source-name: WKSInventoryProvider"]
    pub wks_inventory_provider: crate::native::client::game::wks::WKSContentInventoryProvider,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ContentInventoryManager {
  /// source-name: HasItemId
  /// Generated native callable for HasItemId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn has_item_id_3da7c0e142<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3da7c0e142f6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, item_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ContentInventoryManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_22e2dbe7bb<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_22e2dbe7bbdf>()?;
    __andromeda_prepared.revalidate(context)
  }
}