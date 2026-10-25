// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct EnvColorFilterParameters {
  #[doc = "source-name: Curve"]
  pub curve: crate::native::common::math::Vector4,
  #[doc = "source-name: Hue"]
  pub hue: f32,
  #[doc = "source-name: Saturation"]
  pub saturation: f32,
  #[doc = "source-name: Brightness"]
  pub brightness: f32,
  #[doc = "source-name: Contrast"]
  pub contrast: f32,
  #[doc = "source-name: TintColor"]
  pub tint_color: crate::native::interop::framework::Vector3,
  #[doc = "source-name: TintStrength"]
  pub tint_strength: f32,
  #[doc = "source-name: Sepia"]
  pub sepia: f32,
  #[doc = "source-name: Monochrome"]
  pub monochrome: f32,
  #[doc = "source-name: Invert"]
  pub invert: f32,
  #[doc = "source-name: DarkSaturation"]
  pub dark_saturation: f32,
  #[doc = "source-name: DarkTintColor"]
  pub dark_tint_color: crate::native::interop::framework::Vector3,
  #[doc = "source-name: DarkThreshold"]
  pub dark_threshold: f32,
  #[doc = "source-name: DarkRange"]
  pub dark_range: f32,
  #[doc = "source-name: DarkTintStrength"]
  pub dark_tint_strength: f32,
  #[doc = "source-name: Strength"]
  pub strength: f32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::environment::EnvColorFilterParameters {
  /// source-name: BuildMatrix
  /// Generated native callable for BuildMatrix.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn build_matrix_180d003aae<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    output: *mut crate::native::common::math::Matrix4x4
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_180d003aae82>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut crate::native::common::math::Matrix4x4) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, output) });
    }
  }
}