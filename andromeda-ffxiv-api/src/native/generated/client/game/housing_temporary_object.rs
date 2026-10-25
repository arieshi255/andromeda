// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HousingTemporaryObject {
  #[doc = "source-name: HousingEventListener"]
  pub housing_event_listener: crate::native::client::layout_engine::housing::HousingEventListener,
  #[doc = "source-name: Data"]
  pub data: crate::native::client::game::housing_temporary_object_members::HousingTemporaryObjectData,
  #[doc = "source-name: InventoryItem"]
  pub inventory_item: *mut crate::native::client::game::InventoryItem,
  pub __tail: [u8; 16]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::HousingTemporaryObject {
  /// source-name: SetData
  /// Generated native callable for SetData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_data_32eab424a1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    kind: u8,
    model_key: u16,
    housing_item_category: u8,
    stain_id: u8,
    is_pad_mode_enabled: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_32eab424a136>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u16, u8, u8, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          kind,
          model_key,
          housing_item_category,
          stain_id,
          is_pad_mode_enabled
        )
      });
    }
  }
}