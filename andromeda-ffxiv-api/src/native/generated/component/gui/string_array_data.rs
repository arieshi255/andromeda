// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct StringArrayData {
  #[doc = "source-name: AtkArrayData"]
  pub atk_array_data: crate::native::component::gui::AtkArrayData,
  #[doc = "source-name: StringArray"]
  pub string_array: *mut *const core::ffi::c_char,
  #[doc = "source-name: ManagedStringArray"]
  pub managed_string_array: *mut *const core::ffi::c_char
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayData {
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
impl StringArrayData {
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
impl StringArrayData {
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
impl StringArrayData {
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
impl StringArrayData {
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
impl StringArrayData {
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
impl StringArrayData {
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
impl crate::native::component::gui::StringArrayData {
  /// source-name: SetValueAndUpdateUtf8
  /// Generated native callable for SetValueAndUpdateUtf8.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_value_and_update_utf8_044257f42b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32,
    value: *mut crate::native::client::system::string::Utf8String,
    read_before_write: u8,
    managed: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_044257f42bf7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32,
        *mut crate::native::client::system::string::Utf8String,
        u8,
        u8
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, value, read_before_write, managed) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::StringArrayData {
  /// source-name: SetValueForced
  /// Generated native callable for SetValueForced.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_value_forced_563043a526<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32,
    value: *mut u8,
    read_before_write: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_563043a5268c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, *mut u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, value, read_before_write) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::StringArrayData {
  /// source-name: SetValueForcedUtf8
  /// Generated native callable for SetValueForcedUtf8.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_value_forced_utf8_955f4f50ea<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32,
    value: *mut crate::native::client::system::string::Utf8String,
    read_before_write: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_955f4f50eace>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32,
        *mut crate::native::client::system::string::Utf8String,
        u8
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, value, read_before_write) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::StringArrayData {
  /// source-name: SetValueIfDifferent
  /// Generated native callable for SetValueIfDifferent.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_value_if_different_4e05b13be5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32,
    value: *mut u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4e05b13be504>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, *mut u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, value) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::StringArrayData {
  /// source-name: SetValueIfDifferentUtf8
  /// Generated native callable for SetValueIfDifferentUtf8.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_value_if_different_utf8_087153154e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32,
    value: *mut crate::native::client::system::string::Utf8String
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_087153154eb4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32,
        *mut crate::native::client::system::string::Utf8String
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, value) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::StringArrayData {
  /// source-name: SetValueUtf8
  /// Generated native callable for SetValueUtf8.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_value_utf8_81caa0392a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32,
    value: *mut crate::native::client::system::string::Utf8String,
    read_before_write: u8,
    managed: u8,
    suppress_updates: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_81caa0392acd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32,
        *mut crate::native::client::system::string::Utf8String,
        u8,
        u8,
        u8
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          index,
          value,
          read_before_write,
          managed,
          suppress_updates
        )
      });
    }
  }
}