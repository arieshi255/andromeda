//! Selected genuine emitted implementations; only the metadata namespace changes.
impl crate::native::client::ui::agent::AgentInterface {
  /// Generated OnGameEvent callable from the pinned source.
  /// # Safety
  /// Receiver must be exclusively accessible/live; native thread and ABI rules apply.
  pub unsafe fn on_game_event_a307cf4948<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    game_event: crate::native::client::ui::agent::AgentGameEvent
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context
        .prepare::<crate::native::lifecycle_bindings::metadata::Binding_a307cf494866>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared
        .adjusted_receiver()
        .ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      let __andromeda_result = unsafe {
        __andromeda_function(__andromeda_adjusted_receiver as *mut Self, unsafe {
          core::mem::transmute_copy(&game_event)
        })
      };
      return Ok(__andromeda_result);
    }
  }
}
impl crate::native::component::gui::AtkEventListener {
  /// Generated ReceiveEvent callable from the pinned source.
  /// # Safety
  /// Receiver/arguments must be live and exclusively accessible under native caller rules.
  pub unsafe fn receive_event_7d5cf48eaa<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    event_type: crate::native::component::gui::AtkEventType,
    event_param: i32,
    atk_event: *mut crate::native::component::gui::AtkEvent,
    atk_event_data: *mut crate::native::component::gui::AtkEventData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context
        .prepare::<crate::native::lifecycle_bindings::metadata::Binding_7d5cf48eaa6a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared
        .adjusted_receiver()
        .ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8,
        i32,
        *mut crate::native::component::gui::AtkEvent,
        *mut crate::native::component::gui::AtkEventData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      let __andromeda_result = unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          unsafe { core::mem::transmute_copy(&event_type) },
          event_param,
          atk_event,
          atk_event_data
        )
      };
      return Ok(__andromeda_result);
    }
  }
}
