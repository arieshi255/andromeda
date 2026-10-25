// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkModuleEvent {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table: *mut crate::native::component::gui::atk_module_event_members::AtkModuleEventVirtualTable
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkModuleEvent {
  /// source-name: CallHandler
  /// Generated native callable for CallHandler.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn call_handler_b0b2b16ba2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    return_value: *mut crate::native::component::gui::AtkValue,
    handler_index: u32,
    values: *mut crate::native::component::gui::AtkValue,
    value_count: u32
  ) -> Result<*mut crate::native::component::gui::AtkValue, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b0b2b16ba211>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkValue,
        u32,
        *mut crate::native::component::gui::AtkValue,
        u32
      ) -> *mut crate::native::component::gui::AtkValue = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          return_value,
          handler_index,
          values,
          value_count
        )
      });
    }
  }
}