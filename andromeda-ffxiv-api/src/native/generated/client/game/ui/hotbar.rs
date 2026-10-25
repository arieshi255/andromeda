// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Hotbar {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hotbar {
  #[doc = "source-name: ClearCallback"]
  pub const CLEAR_CALLBACK_OFFSET: usize = 0;
  #[doc = "source-name: ClearCallback"]
  pub unsafe fn clear_callback(&self) -> crate::native::client::ui::misc::rapture_hotbar_module_members::ClearCallback {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLEAR_CALLBACK_OFFSET).cast())
  }
  #[doc = "source-name: ClearCallback"]
  pub unsafe fn set_clear_callback(
    &mut self,
    value: crate::native::client::ui::misc::rapture_hotbar_module_members::ClearCallback
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CLEAR_CALLBACK_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hotbar {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::ui::hotbar_members::HotbarVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::ui::hotbar_members::HotbarVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Hotbar {
  #[doc = "source-name: ClearCallback.VirtualTable"]
  pub const BASE_CLEAR_CALLBACK_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ClearCallback.VirtualTable"]  pub unsafe fn base_clear_callback_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::misc::rapture_hotbar_module_members::clear_callback_members::ClearCallbackVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CLEAR_CALLBACK_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Hotbar {
  /// source-name: CancelCast
  /// Generated native callable for CancelCast.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn cancel_cast_d399b1d592<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d399b1d59242>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Hotbar {
  /// source-name: ResetPvEHotbarsForClassAtLevel
  /// Generated native callable for ResetPvEHotbarsForClassAtLevel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn reset_pv_e_hotbars_for_class_at_level_2a1f1083b9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    class_job_id: u32,
    class_level: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2a1f1083b92c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, class_job_id, class_level) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Hotbar {
  /// source-name: ResetPvPHotbarsForClassInner
  /// Generated native callable for ResetPvPHotbarsForClassInner.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn reset_pv_p_hotbars_for_class_inner_c8b4d80289<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    class_job_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c8b4d8028937>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, class_job_id) });
    }
  }
}