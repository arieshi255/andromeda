// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LuaThread {
  #[doc = "source-name: LuaState"]
  pub lua_state: crate::native::common::lua::LuaState
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaThread {
  #[doc = "source-name: LuaState.GCEnabled"]
  pub const BASE_LUA_STATE_GC_ENABLED_OFFSET: usize = 16;
  #[doc = "source-name: LuaState.GCEnabled"]
  pub unsafe fn base_lua_state_gc_enabled_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_STATE_GC_ENABLED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaThread {
  #[doc = "source-name: LuaState.LastGCRestart"]
  pub const BASE_LUA_STATE_LAST_GC_RESTART_OFFSET: usize = 24;
  #[doc = "source-name: LuaState.LastGCRestart"]
  pub unsafe fn base_lua_state_last_gc_restart_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_STATE_LAST_GC_RESTART_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaThread {
  #[doc = "source-name: LuaState.State"]
  pub const BASE_LUA_STATE_STATE_OFFSET: usize = 8;
  #[doc = "source-name: LuaState.State"]
  pub unsafe fn base_lua_state_state_ptr(&self) -> *const *mut crate::native::common::lua::lua_State {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_STATE_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaThread {
  #[doc = "source-name: LuaState.db_errorfb"]
  pub const BASE_LUA_STATE_DB_ERRORFB_OFFSET: usize = 32;
  #[doc = "source-name: LuaState.db_errorfb"]
  pub unsafe fn base_lua_state_db_errorfb_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_STATE_DB_ERRORFB_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::lua::LuaThread {
  /// source-name: ResumeWithBool
  /// Generated native callable for ResumeWithBool.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn resume_with_bool_b4c77b009b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    value: u8
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b4c77b009be0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, value) });
    }
  }
}