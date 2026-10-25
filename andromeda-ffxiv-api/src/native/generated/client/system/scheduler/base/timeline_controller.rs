// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TimelineController {
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TimelineController {
  #[doc = "source-name: CurrentTimestamp"]
  pub const CURRENT_TIMESTAMP_OFFSET: usize = 52;
  #[doc = "source-name: CurrentTimestamp"]
  pub unsafe fn current_timestamp(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_TIMESTAMP_OFFSET).cast())
  }
  #[doc = "source-name: CurrentTimestamp"]
  pub unsafe fn set_current_timestamp(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_TIMESTAMP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TimelineController {
  #[doc = "source-name: SchedulerState"]
  pub const SCHEDULER_STATE_OFFSET: usize = 0;
  #[doc = "source-name: SchedulerState"]
  pub unsafe fn scheduler_state(&self) -> crate::native::client::system::scheduler::base::SchedulerState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCHEDULER_STATE_OFFSET).cast())
  }
  #[doc = "source-name: SchedulerState"]
  pub unsafe fn set_scheduler_state(&mut self, value: crate::native::client::system::scheduler::base::SchedulerState) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCHEDULER_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TimelineController {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::system::scheduler::base::timeline_controller_members::TimelineControllerVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::scheduler::base::timeline_controller_members::TimelineControllerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TimelineController {
  #[doc = "source-name: SchedulerState.VirtualTable"]
  pub const BASE_SCHEDULER_STATE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: SchedulerState.VirtualTable"]
  pub unsafe fn base_scheduler_state_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::scheduler::base::scheduler_state_members::SchedulerStateVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_SCHEDULER_STATE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::scheduler::base::TimelineController {
  /// source-name: ProcessAll
  /// Generated native callable for ProcessAll.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn process_all_f76c7c3060<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    event_type: i32,
    data: *mut u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f76c7c306059>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, *mut u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, event_type, data) });
    }
  }
}