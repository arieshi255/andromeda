// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Task {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table: *mut crate::native::client::system::framework::task_members::TaskVirtualTable,
  #[doc = "source-name: Runner"]
  pub runner: *mut core::ffi::c_void,
  #[doc = "source-name: Framework"]
  pub framework: *mut crate::native::client::system::framework::Framework,
  #[doc = "source-name: Func"]
  pub func: *mut core::ffi::c_void,
  #[doc = "source-name: Name"]
  pub name: *mut u8,
  #[doc = "source-name: Previous"]
  pub previous: *mut crate::native::client::system::framework::Task,
  #[doc = "source-name: Next"]
  pub next: *mut crate::native::client::system::framework::Task
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::framework::Task {
  /// source-name: Execute
  /// Generated native callable for Execute.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn execute_666452b7ab<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    user_data: *mut core::ffi::c_void
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_666452b7abc9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut core::ffi::c_void) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, user_data) });
    }
  }
}