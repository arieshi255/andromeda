// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkEventInterface {
    #[doc = "source-name: VirtualTable"]
    pub virtual_table: *mut crate::native::component::gui::atk_module_interface_members::atk_event_interface_members::AtkEventInterfaceVirtualTable,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
  /// source-name: ReceiveEvent
  /// Generated native callable for ReceiveEvent.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn receive_event_ddb6b8b77b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    return_value: *mut crate::native::component::gui::AtkValue,
    values: *mut crate::native::component::gui::AtkValue,
    value_count: u32,
    event_kind: u64
  ) -> Result<*mut crate::native::component::gui::AtkValue, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ddb6b8b77bf0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkValue,
        *mut crate::native::component::gui::AtkValue,
        u32,
        u64
      ) -> *mut crate::native::component::gui::AtkValue = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          return_value,
          values,
          value_count,
          event_kind
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
  /// source-name: ReceiveEventWithResult
  /// Generated native callable for ReceiveEventWithResult.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn receive_event_with_result_f4558cc479<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    return_value: *mut crate::native::component::gui::AtkValue,
    values: *mut crate::native::component::gui::AtkValue,
    value_count: u32,
    event_kind: u64
  ) -> Result<*mut crate::native::component::gui::AtkValue, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f4558cc479a0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkValue,
        *mut crate::native::component::gui::AtkValue,
        u32,
        u64
      ) -> *mut crate::native::component::gui::AtkValue = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          return_value,
          values,
          value_count,
          event_kind
        )
      });
    }
  }
}