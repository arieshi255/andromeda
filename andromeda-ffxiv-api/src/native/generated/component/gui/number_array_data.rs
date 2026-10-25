// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NumberArrayData {
  #[doc = "source-name: AtkArrayData"]
  pub atk_array_data: crate::native::component::gui::AtkArrayData,
  #[doc = "source-name: IntArray"]
  pub int_array: *mut i32
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayData {
  #[doc = "source-name: AtkArrayData.RefCount"]
  pub const BASE_ATK_ARRAY_DATA_REF_COUNT_OFFSET: usize = 32;
  #[doc = "source-name: AtkArrayData.RefCount"]
  pub unsafe fn base_atk_array_data_ref_count_ptr(&self) -> *const i8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ARRAY_DATA_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayData {
  #[doc = "source-name: AtkArrayData.Size"]
  pub const BASE_ATK_ARRAY_DATA_SIZE_OFFSET: usize = 8;
  #[doc = "source-name: AtkArrayData.Size"]
  pub unsafe fn base_atk_array_data_size_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ARRAY_DATA_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayData {
  #[doc = "source-name: AtkArrayData.SubscribedAddonsCount"]
  pub const BASE_ATK_ARRAY_DATA_SUBSCRIBED_ADDONS_COUNT_OFFSET: usize = 30;
  #[doc = "source-name: AtkArrayData.SubscribedAddonsCount"]
  pub unsafe fn base_atk_array_data_subscribed_addons_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ARRAY_DATA_SUBSCRIBED_ADDONS_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayData {
  #[doc = "source-name: AtkArrayData.Unk1C"]
  pub const BASE_ATK_ARRAY_DATA_UNK1C_OFFSET: usize = 28;
  #[doc = "source-name: AtkArrayData.Unk1C"]
  pub unsafe fn base_atk_array_data_unk1c_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ARRAY_DATA_UNK1C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayData {
  #[doc = "source-name: AtkArrayData.Unk1D"]
  pub const BASE_ATK_ARRAY_DATA_UNK1D_OFFSET: usize = 29;
  #[doc = "source-name: AtkArrayData.Unk1D"]
  pub unsafe fn base_atk_array_data_unk1d_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ARRAY_DATA_UNK1D_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayData {
  #[doc = "source-name: AtkArrayData.UpdateState"]
  pub const BASE_ATK_ARRAY_DATA_UPDATE_STATE_OFFSET: usize = 31;
  #[doc = "source-name: AtkArrayData.UpdateState"]
  pub unsafe fn base_atk_array_data_update_state_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ARRAY_DATA_UPDATE_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayData {
  #[doc = "source-name: AtkArrayData._subscribedAddons"]
  pub const BASE_ATK_ARRAY_DATA__SUBSCRIBED_ADDONS_OFFSET: usize = 12;
  #[doc = "source-name: AtkArrayData._subscribedAddons"]
  pub unsafe fn base_atk_array_data__subscribed_addons_ptr(&self) -> *const [u8; 16] {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ARRAY_DATA__SUBSCRIBED_ADDONS_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::NumberArrayData {
  /// source-name: Initialize
  /// Generated native callable for Initialize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn initialize_5e2eaa3423<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5e2eaa342387>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::NumberArrayData {
  /// source-name: SetValue
  /// Generated native callable for SetValue.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_value_6dbad5dcd8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32,
    value: i32,
    force: u8,
    suppress_updates: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6dbad5dcd8d8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, value, force, suppress_updates) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::NumberArrayData {
  /// source-name: SetValueForced
  /// Generated native callable for SetValueForced.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_value_forced_403d4ff282<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32,
    value: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_403d4ff28278>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, value) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::NumberArrayData {
  /// source-name: SetValueIfDifferent
  /// Generated native callable for SetValueIfDifferent.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_value_if_different_0b827149bf<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32,
    value: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0b827149bfd3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, value) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::NumberArrayData {
  /// source-name: SetValueUnsuppressable
  /// Generated native callable for SetValueUnsuppressable.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_value_unsuppressable_e6cd4f85a8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32,
    value: i32,
    force: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e6cd4f85a8a5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, value, force) });
    }
  }
}