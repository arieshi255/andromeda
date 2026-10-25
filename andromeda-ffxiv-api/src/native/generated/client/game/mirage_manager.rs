// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct MirageManager {
  #[doc = "source-name: IsApplyingGlamourPlate"]
  pub is_applying_glamour_plate: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: _prismBoxItemIds"]
  pub _prism_box_item_ids: [u32; 800],
  #[doc = "source-name: _prismBoxStain0Ids"]
  pub _prism_box_stain0_ids: [u8; 800],
  #[doc = "source-name: _prismBoxStain1Ids"]
  pub _prism_box_stain1_ids: [u8; 800],
  #[doc = "source-name: PrismBoxRequested"]
  pub prism_box_requested: u8,
  #[doc = "source-name: PrismBoxLoaded"]
  pub prism_box_loaded: u8,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: _glamourPlates"]
  pub _glamour_plates: [crate::native::client::game::mirage_manager_members::GlamourPlate; 20],
  #[doc = "source-name: GlamourPlatesRequested"]
  pub glamour_plates_requested: u8,
  #[doc = "source-name: GlamourPlatesLoaded"]
  pub glamour_plates_loaded: u8,
  pub __tail: [u8; 30]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::MirageManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_4da708f30b<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_4da708f30bb6>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::MirageManager {
  /// source-name: IsSetSlotUnlocked
  /// Generated native callable for IsSetSlotUnlocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_set_slot_unlocked_27e684e44e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item_index: u32,
    slot: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_27e684e44e81>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, item_index, slot) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::MirageManager {
  /// source-name: RestorePrismBoxItem
  /// Generated native callable for RestorePrismBoxItem.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn restore_prism_box_item_54c108165b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item_index: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_54c108165b22>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, item_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::MirageManager {
  /// source-name: RestorePrismBoxSetItem
  /// Generated native callable for RestorePrismBoxSetItem.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn restore_prism_box_set_item_772ce70b00<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item_index: u32,
    restore_bits: *mut u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_772ce70b0099>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, *mut u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, item_index, restore_bits) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::MirageManager {
  /// source-name: StoreExistingOutfit
  /// Generated native callable for StoreExistingOutfit.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn store_existing_outfit_14cd3a5c93<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    prism_box_index: u32,
    containers: *mut crate::native::client::game::InventoryType,
    slots: *mut u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_14cd3a5c93b3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::client::game::InventoryType,
        *mut u16
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, prism_box_index, containers, slots) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::MirageManager {
  /// source-name: StoreNewOutfit
  /// Generated native callable for StoreNewOutfit.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn store_new_outfit_3868eab44e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    set_item_id: u32,
    containers: *mut crate::native::client::game::InventoryType,
    slots: *mut u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3868eab44ea6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::client::game::InventoryType,
        *mut u16
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, set_item_id, containers, slots) });
    }
  }
}