// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SpectatorSystem {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: _spectatorSpots"]
  pub _spectator_spots: [crate::native::client::game::control::spectator_system_members::SpectatorSpot; 8],
  pub __pad_1: [u8; 4],
  #[doc = "source-name: FocusObjectId"]
  pub focus_object_id: u32,
  #[doc = "source-name: FocusSpotIndex"]
  pub focus_spot_index: u32,
  #[doc = "source-name: FocusX"]
  pub focus_x: f32,
  #[doc = "source-name: FocusY"]
  pub focus_y: f32,
  #[doc = "source-name: FocusZ"]
  pub focus_z: f32,
  #[doc = "source-name: FocusDirH"]
  pub focus_dir_h: f32,
  #[doc = "source-name: FocusDirV"]
  pub focus_dir_v: f32,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::control::SpectatorSystem {
  /// source-name: FocusOnObject
  /// Generated native callable for FocusOnObject.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn focus_on_object_6904204176<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    object_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_690420417676>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, object_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::control::SpectatorSystem {
  /// source-name: FocusOnSpot
  /// Generated native callable for FocusOnSpot.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn focus_on_spot_1025229f0d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32,
    a3: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1025229f0d80>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, a3) });
    }
  }
}