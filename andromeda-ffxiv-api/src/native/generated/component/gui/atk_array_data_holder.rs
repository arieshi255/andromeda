// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkArrayDataHolder {
  #[doc = "source-name: NumberArrayCount"]
  pub number_array_count: i16,
  #[doc = "source-name: StringArrayCount"]
  pub string_array_count: i16,
  #[doc = "source-name: ExtendArrayCount"]
  pub extend_array_count: i16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: NumberArrayKeys"]
  pub number_array_keys: *mut i16,
  #[doc = "source-name: _NumberArrays"]
  pub _number_arrays: *mut *mut crate::native::component::gui::NumberArrayData,
  #[doc = "source-name: NumberArrays"]
  pub number_arrays: *mut *mut crate::native::component::gui::NumberArrayData,
  #[doc = "source-name: StringArrayKeys"]
  pub string_array_keys: *mut i16,
  #[doc = "source-name: _StringArrays"]
  pub _string_arrays: *mut *mut crate::native::component::gui::StringArrayData,
  #[doc = "source-name: StringArrays"]
  pub string_arrays: *mut *mut crate::native::component::gui::StringArrayData,
  #[doc = "source-name: ExtendArrayKeys"]
  pub extend_array_keys: *mut i16,
  #[doc = "source-name: _ExtendArrays"]
  pub _extend_arrays: *mut *mut crate::native::component::gui::ExtendArrayData,
  #[doc = "source-name: ExtendArrays"]
  pub extend_arrays: *mut *mut crate::native::component::gui::ExtendArrayData
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkArrayDataHolder {
  /// source-name: GetExtendArrayData
  /// Generated native callable for GetExtendArrayData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_extend_array_data_4235230633<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32
  ) -> Result<*mut crate::native::component::gui::ExtendArrayData, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_423523063359>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32
      ) -> *mut crate::native::component::gui::ExtendArrayData =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkArrayDataHolder {
  /// source-name: GetNumberArrayData
  /// Generated native callable for GetNumberArrayData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_number_array_data_a06392f2ad<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32
  ) -> Result<*mut crate::native::component::gui::NumberArrayData, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a06392f2ad5c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32
      ) -> *mut crate::native::component::gui::NumberArrayData =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkArrayDataHolder {
  /// source-name: GetStringArrayData
  /// Generated native callable for GetStringArrayData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_string_array_data_3c9bc44e0f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32
  ) -> Result<*mut crate::native::component::gui::StringArrayData, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3c9bc44e0f32>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32
      ) -> *mut crate::native::component::gui::StringArrayData =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}