// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FileHandle {
  #[doc = "source-name: IsInUse"]
  pub is_in_use: u8,
  #[doc = "source-name: LastIOResult"]
  pub last_io_result: u8,
  #[doc = "source-name: State2"]
  pub state2: u8,
  #[doc = "source-name: HasAllocatedBuffer"]
  pub has_allocated_buffer: u8,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: AllocatedBuffer"]
  pub allocated_buffer: *mut core::ffi::c_void,
  #[doc = "source-name: ResultLength"]
  pub result_length: u64,
  #[doc = "source-name: NextFree"]
  pub next_free: *mut crate::native::client::system::file::FileHandle
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::file::FileHandle {
  /// source-name: Reset
  /// Generated native callable for Reset.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn reset_d5602496c0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    open_file_result: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d5602496c08d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, open_file_result) });
    }
  }
}