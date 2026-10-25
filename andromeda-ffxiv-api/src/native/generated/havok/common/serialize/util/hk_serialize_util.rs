// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct hkSerializeUtil {
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::common::serialize::util::hkSerializeUtil {
  /// source-name: Load
  /// Generated native callable for Load.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_19142839ae<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    stream_reader: *mut crate::native::havok::common::base::system::io::reader::hkStreamReader,
    error_result: *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::ErrorDetails,
    load_options: *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::LoadOptions
  ) -> Result<*mut crate::native::havok::common::serialize::resource::hkResource, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_19142839aed8>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut crate::native::havok::common::base::system::io::reader::hkStreamReader, *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::ErrorDetails, *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::LoadOptions) -> *mut crate::native::havok::common::serialize::resource::hkResource = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(stream_reader, error_result, load_options) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::havok::common::serialize::util::hkSerializeUtil {
  /// source-name: LoadFromBuffer
  /// Generated native callable for LoadFromBuffer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_from_buffer_d4b3fd93a1<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    buf: *mut core::ffi::c_void,
    buf_len: i32,
    error_result: *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::ErrorDetails,
    load_options: *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::LoadOptions
  ) -> Result<*mut crate::native::havok::common::serialize::resource::hkResource, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d4b3fd93a1e9>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut core::ffi::c_void, i32, *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::ErrorDetails, *mut crate::native::havok::common::serialize::util::hk_serialize_util_members::LoadOptions) -> *mut crate::native::havok::common::serialize::resource::hkResource = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(buf, buf_len, error_result, load_options) });
    }
  }
}