//! Selected generated native methods.

impl crate::native::client::system::framework::Framework {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_5798e28e92<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    core::option::Option<crate::native::support::ValidatedDataAddress>,
    crate::native::support::ContextError
  > {
    let prepared = context.prepare_data::<crate::native::event_bindings::metadata::Binding_5798e28e9281>()?;
    prepared.revalidate(context)
  }
}

impl crate::native::client::system::framework::Framework {
  /// source-name: Tick
  /// Generated native callable for Tick.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn tick_bd062a6098<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context
        .prepare::<crate::native::event_bindings::metadata::Binding_bd062a609896>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared
        .adjusted_receiver()
        .ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      let __andromeda_result = unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) };
      return Ok(__andromeda_result);
    }
  }
}

impl crate::native::client::ui::agent::AgentModule {
  /// source-name: GetAgentByInternalId
  /// Generated native callable for GetAgentByInternalId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_agent_by_internal_id_21b1ff199e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    agent_id: crate::native::client::ui::agent::AgentId
  ) -> core::result::Result<*mut crate::native::client::ui::agent::AgentInterface, crate::native::support::CallError>
  {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context
        .prepare::<crate::native::event_bindings::metadata::Binding_21b1ff199ed6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      )
        -> *mut crate::native::client::ui::agent::AgentInterface =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      let __andromeda_result =
        unsafe { __andromeda_function(__andromeda_receiver, unsafe { core::mem::transmute_copy(&agent_id) }) };
      return Ok(__andromeda_result);
    }
  }
}
