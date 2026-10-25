// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SoundController {
  #[doc = "source-name: SdMemoryAllocator"]
  pub sd_memory_allocator: crate::native::sqex::c_dev::engine::sd::SdMemoryAllocator,
  #[doc = "source-name: Unk08"]
  pub unk08: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Unk10"]
  pub unk10: isize,
  #[doc = "source-name: SharedMutex"]
  pub shared_mutex: isize
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::sqex::c_dev::engine::sd::driver::SoundController {
  /// source-name: SetIsNonPositional
  /// Generated native callable for SetIsNonPositional.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_is_non_positional_c7646d0d29<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    is_non_positional: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c7646d0d29eb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, is_non_positional) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::sqex::c_dev::engine::sd::driver::SoundController {
  /// source-name: SetPosition
  /// Generated native callable for SetPosition.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_position_2a22fb2be8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    position: *mut crate::native::common::math::Vector4
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2a22fb2be863>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut crate::native::common::math::Vector4) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, position) });
    }
  }
}