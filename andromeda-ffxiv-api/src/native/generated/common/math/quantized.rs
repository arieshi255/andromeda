// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct QuantizedRotation3 {
  #[doc = "source-name: Pitch"]
  pub pitch: crate::native::common::math::QuantizedValue,
  #[doc = "source-name: Yaw"]
  pub yaw: crate::native::common::math::QuantizedValue,
  #[doc = "source-name: Roll"]
  pub roll: crate::native::common::math::QuantizedValue
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct QuantizedTransform {
  #[doc = "source-name: Translation"]
  pub translation: crate::native::common::math::QuantizedVector3,
  #[doc = "source-name: Rotation"]
  pub rotation: crate::native::common::math::QuantizedRotation3,
  #[doc = "source-name: Scale"]
  pub scale: crate::native::common::math::QuantizedVector3
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct QuantizedValue {
  #[doc = "source-name: Value"]
  pub value: u16
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct QuantizedVector3 {
  #[doc = "source-name: X"]
  pub x: crate::native::common::math::QuantizedValue,
  #[doc = "source-name: Y"]
  pub y: crate::native::common::math::QuantizedValue,
  #[doc = "source-name: Z"]
  pub z: crate::native::common::math::QuantizedValue
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::math::QuantizedTransform {
  /// source-name: Dequantize
  /// Generated native callable for Dequantize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dequantize_57864fc409<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    source: *mut crate::native::common::math::QuantizedTransform,
    destination: *mut crate::native::client::graphics::Transform
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_57864fc40902>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut crate::native::common::math::QuantizedTransform,
        *mut crate::native::client::graphics::Transform
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(source, destination) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::math::QuantizedTransform {
  /// source-name: DequantizeRotation
  /// Generated native callable for DequantizeRotation.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dequantize_rotation_de5b79a434<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    source: *mut crate::native::common::math::QuantizedTransform,
    destination: *mut crate::native::common::math::Quaternion
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_de5b79a43438>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut crate::native::common::math::QuantizedTransform,
        *mut crate::native::common::math::Quaternion
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(source, destination) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::math::QuantizedTransform {
  /// source-name: Quantize
  /// Generated native callable for Quantize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn quantize_e48306f44b<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    destination: *mut crate::native::common::math::QuantizedTransform,
    source: *mut crate::native::client::graphics::Transform
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e48306f44b25>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut crate::native::common::math::QuantizedTransform,
        *mut crate::native::client::graphics::Transform
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(destination, source) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::math::QuantizedValue {
  /// source-name: DequantizeAngleValue
  /// Generated native callable for DequantizeAngleValue.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dequantize_angle_value_3858029aa8<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    value: u16
  ) -> Result<f32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3858029aa817>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u16) -> f32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(value) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::common::math::QuantizedValue {
  /// source-name: DequantizePositionValue
  /// Generated native callable for DequantizePositionValue.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dequantize_position_value_2a0b44376c<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    value: u16
  ) -> Result<f32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2a0b44376c50>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u16) -> f32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(value) });
    }
  }
}