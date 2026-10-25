// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ContextCallbackInfo {
  #[doc = "source-name: LabelId"]
  pub label_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Handler"]
  pub handler: *mut crate::native::client::ui::agent::agent_inventory_context_members::InventoryContextEvent,
  #[doc = "source-name: CallbackParam"]
  pub callback_param: u64,
  #[doc = "source-name: IsCustomItemContextMenu"]
  pub is_custom_item_context_menu: u8,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InventoryContextEvent {
    #[doc = "source-name: VirtualTable"]
    pub virtual_table: *mut crate::native::client::ui::agent::agent_inventory_context_members::inventory_context_event_members::InventoryContextEventVirtualTable,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::agent_inventory_context_members::InventoryContextEvent {
  /// source-name: HandleClose
  /// Generated native callable for HandleClose.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_close_00e0d44df7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_00e0d44df752>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}