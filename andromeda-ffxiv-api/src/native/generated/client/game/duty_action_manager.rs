// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DutyActionManager {
  #[doc = "source-name: PendingContentExActionRowId"]
  pub pending_content_ex_action_row_id: u8,
  #[doc = "source-name: CurrentContentExActionRowId"]
  pub current_content_ex_action_row_id: u8,
  pub __pad_0: [u8; 6],
  #[doc = "source-name: ContentExActionSheet"]
  pub content_ex_action_sheet: *mut crate::native::common::component::excel::ExcelSheet,
  #[doc = "source-name: RowReader"]
  pub row_reader: isize,
  #[doc = "source-name: NumValidSlots"]
  pub num_valid_slots: u8,
  #[doc = "source-name: ActionsPresent"]
  pub actions_present: u8,
  #[doc = "source-name: _actionActive"]
  pub _action_active: [u8; 5],
  pub __pad_1: [u8; 1],
  #[doc = "source-name: _actionId"]
  pub _action_id: [u32; 5],
  #[doc = "source-name: _recast"]
  pub _recast: [crate::native::client::game::RecastDetail; 5],
  #[doc = "source-name: _maxCharges"]
  pub _max_charges: [u8; 2],
  #[doc = "source-name: _curCharges"]
  pub _cur_charges: [u8; 2],
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::DutyActionManager {
  /// source-name: GetDutyActionId
  /// Generated native callable for GetDutyActionId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_duty_action_id_c72a51fb20<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    duty_action_slot: u16
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c72a51fb20e7>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u16) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(duty_action_slot) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::DutyActionManager {
  /// source-name: GetInstanceIfReady
  /// Generated native callable for GetInstanceIfReady.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_instance_if_ready_cf474e84e8<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::game::DutyActionManager, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cf474e84e8a8>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> *mut crate::native::client::game::DutyActionManager =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}