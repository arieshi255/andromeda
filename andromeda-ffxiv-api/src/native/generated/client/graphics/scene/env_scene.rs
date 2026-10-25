// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EnvScene {
  pub __pad_0: [u8; 48],
  #[doc = "source-name: _weatherIds"]
  pub _weather_ids: [u8; 32],
  pub __pad_1: [u8; 160],
  #[doc = "source-name: _envSpaces"]
  pub _env_spaces: [crate::native::client::graphics::scene::EnvSpace; 8],
  pub __pad_2: [u8; 16],
  #[doc = "source-name: Locations"]
  pub locations: *mut *mut crate::native::client::graphics::scene::EnvLocation,
  #[doc = "source-name: LocationCount"]
  pub location_count: u32,
  pub __pad_3: [u8; 68],
  #[doc = "source-name: CubemapArray"]
  pub cubemap_array: *mut crate::native::client::graphics::kernel::Texture,
  #[doc = "source-name: ConstantBuffer"]
  pub constant_buffer: *mut crate::native::client::graphics::kernel::ConstantBuffer,
  pub __tail: [u8; 16]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::EnvScene {
  /// source-name: AddLocation
  /// Generated native callable for AddLocation.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_location_0a8d1066f9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    location: *mut crate::native::client::graphics::scene::EnvLocation
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0a8d1066f907>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::scene::EnvLocation
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, location) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::EnvScene {
  /// source-name: RemoveLocation
  /// Generated native callable for RemoveLocation.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn remove_location_9ef034582c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    location: *mut crate::native::client::graphics::scene::EnvLocation
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9ef034582c65>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::graphics::scene::EnvLocation
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, location) });
    }
  }
}