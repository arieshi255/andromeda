// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct BattleLog {
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::BattleLog {
  /// source-name: AddLogMessage
  /// Generated native callable for AddLogMessage.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_log_message_2535b25e6f<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    log_message_id: u32,
    source: *mut crate::native::client::game::character::BattleChara,
    value1: i32,
    value2: i32,
    value3: i32,
    value4: i32,
    max_distance: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2535b25e6fe5>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        u32,
        *mut crate::native::client::game::character::BattleChara,
        i32,
        i32,
        i32,
        i32,
        f32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(log_message_id, source, value1, value2, value3, value4, max_distance) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::BattleLog {
  /// source-name: AddLogMessage3Params
  /// Generated native callable for AddLogMessage3Params.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_log_message3_params_7d0afdafd9<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    log_message_id: u32,
    source: *mut crate::native::client::game::character::BattleChara,
    value1: i32,
    value2: i32,
    value3: i32,
    max_distance: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7d0afdafd9a5>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        u32,
        *mut crate::native::client::game::character::BattleChara,
        i32,
        i32,
        i32,
        f32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(log_message_id, source, value1, value2, value3, max_distance) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::BattleLog {
  /// source-name: AddToScreenLogWithLogMessageId
  /// Generated native callable for AddToScreenLogWithLogMessageId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_to_screen_log_with_log_message_id_b4db93c8d1<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    target: *mut crate::native::client::game::character::BattleChara,
    source: *mut crate::native::client::game::character::BattleChara,
    log_message_id: i32,
    action_kind: u8,
    action_id: u32,
    value1: i32,
    value2: i32,
    value3: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b4db93c8d1ea>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut crate::native::client::game::character::BattleChara,
        *mut crate::native::client::game::character::BattleChara,
        i32,
        u8,
        u32,
        i32,
        i32,
        i32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          target,
          source,
          log_message_id,
          action_kind,
          action_id,
          value1,
          value2,
          value3
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::BattleLog {
  /// source-name: AddToScreenLogWithScreenLogKind
  /// Generated native callable for AddToScreenLogWithScreenLogKind.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_to_screen_log_with_screen_log_kind_b037f005f6<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    target: *mut crate::native::client::game::character::BattleChara,
    source: *mut crate::native::client::game::character::BattleChara,
    screen_log_kind: i32,
    option: u8,
    action_kind: u8,
    action_id: u32,
    value1: i32,
    value2: i32,
    value3: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b037f005f6c6>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut crate::native::client::game::character::BattleChara,
        *mut crate::native::client::game::character::BattleChara,
        i32,
        u8,
        u8,
        u32,
        i32,
        i32,
        i32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          target,
          source,
          screen_log_kind,
          option,
          action_kind,
          action_id,
          value1,
          value2,
          value3
        )
      });
    }
  }
}