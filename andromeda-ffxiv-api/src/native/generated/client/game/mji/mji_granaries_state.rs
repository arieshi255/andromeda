// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct MJIGranariesState {
  pub __storage: [u8; 152]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIGranariesState {
  #[doc = "source-name: _granary"]
  pub const _GRANARY_OFFSET: usize = 0;
  #[doc = "source-name: _granary"]
  pub unsafe fn _granary(&self) -> [crate::native::client::game::mji::MJIGranaryState; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_GRANARY_OFFSET).cast())
  }
  #[doc = "source-name: _granary"]
  pub unsafe fn set__granary(&mut self, value: [crate::native::client::game::mji::MJIGranaryState; 2]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_GRANARY_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct MJIGranaryState {
  #[doc = "source-name: ActiveExpeditionId"]
  pub active_expedition_id: u8,
  #[doc = "source-name: RemainingDays"]
  pub remaining_days: u8,
  #[doc = "source-name: RareResourcePouchId"]
  pub rare_resource_pouch_id: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: RareResourceCount"]
  pub rare_resource_count: i16,
  #[doc = "source-name: _normalResourcePouchIds"]
  pub _normal_resource_pouch_ids: [u8; 20],
  #[doc = "source-name: _normalResourceCounts"]
  pub _normal_resource_counts: [u8; 20],
  pub __pad_1: [u8; 22],
  #[doc = "source-name: FinishTime"]
  pub finish_time: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::mji::MJIGranariesState {
  /// source-name: CollectResources
  /// Generated native callable for CollectResources.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn collect_resources_9fd1402a36<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    granary_index: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9fd1402a36c2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, granary_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::mji::MJIGranariesState {
  /// source-name: SelectExpeditionCommit
  /// Generated native callable for SelectExpeditionCommit.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn select_expedition_commit_471a76821a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    granary_index: u8,
    expedition_id: u8,
    num_days: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_471a76821a16>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, granary_index, expedition_id, num_days) });
    }
  }
}