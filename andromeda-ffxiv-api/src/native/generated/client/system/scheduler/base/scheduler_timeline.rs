// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SchedulerTimeline {
  pub __storage: [u8; 640]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SchedulerTimeline {
  #[doc = "source-name: ActionTimelineKey"]
  pub const ACTION_TIMELINE_KEY_OFFSET: usize = 168;
  #[doc = "source-name: ActionTimelineKey"]
  pub unsafe fn action_timeline_key(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTION_TIMELINE_KEY_OFFSET).cast())
  }
  #[doc = "source-name: ActionTimelineKey"]
  pub unsafe fn set_action_timeline_key(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTION_TIMELINE_KEY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SchedulerTimeline {
  #[doc = "source-name: FaceLibraryPath"]
  pub const FACE_LIBRARY_PATH_OFFSET: usize = 176;
  #[doc = "source-name: FaceLibraryPath"]
  pub unsafe fn face_library_path(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FACE_LIBRARY_PATH_OFFSET).cast())
  }
  #[doc = "source-name: FaceLibraryPath"]
  pub unsafe fn set_face_library_path(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FACE_LIBRARY_PATH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SchedulerTimeline {
  #[doc = "source-name: List"]
  pub const LIST_OFFSET: usize = 128;
  #[doc = "source-name: List"]
  pub unsafe fn list(&self) -> crate::native::client::system::scheduler::base::LinkedList__ffxivclientstructs_ffxiv_client_system_scheduler_base_schedulertimeline{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIST_OFFSET).cast())
  }
  #[doc = "source-name: List"]
  pub unsafe fn set_list(
    &mut self,
    value: crate::native::client::system::scheduler::base::LinkedList__ffxivclientstructs_ffxiv_client_system_scheduler_base_schedulertimeline
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LIST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SchedulerTimeline {
  #[doc = "source-name: OwningGameObjectIndex"]
  pub const OWNING_GAME_OBJECT_INDEX_OFFSET: usize = 396;
  #[doc = "source-name: OwningGameObjectIndex"]
  pub unsafe fn owning_game_object_index(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::OWNING_GAME_OBJECT_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: OwningGameObjectIndex"]
  pub unsafe fn set_owning_game_object_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::OWNING_GAME_OBJECT_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SchedulerTimeline {
  #[doc = "source-name: OwningGroup"]
  pub const OWNING_GROUP_OFFSET: usize = 144;
  #[doc = "source-name: OwningGroup"]
  pub unsafe fn owning_group(&self) -> *mut crate::native::client::system::scheduler::TimelineGroup {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWNING_GROUP_OFFSET).cast())
  }
  #[doc = "source-name: OwningGroup"]
  pub unsafe fn set_owning_group(&mut self, value: *mut crate::native::client::system::scheduler::TimelineGroup) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OWNING_GROUP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SchedulerTimeline {
  #[doc = "source-name: SchedulerResource"]
  pub const SCHEDULER_RESOURCE_OFFSET: usize = 152;
  #[doc = "source-name: SchedulerResource"]
  pub unsafe fn scheduler_resource(
    &self
  ) -> *mut crate::native::client::system::scheduler::resource::SchedulerResource {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCHEDULER_RESOURCE_OFFSET).cast())
  }
  #[doc = "source-name: SchedulerResource"]
  pub unsafe fn set_scheduler_resource(
    &mut self,
    value: *mut crate::native::client::system::scheduler::resource::SchedulerResource
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCHEDULER_RESOURCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SchedulerTimeline {
  #[doc = "source-name: TimelineController"]
  pub const TIMELINE_CONTROLLER_OFFSET: usize = 0;
  #[doc = "source-name: TimelineController"]
  pub unsafe fn timeline_controller(&self) -> crate::native::client::system::scheduler::base::TimelineController {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIMELINE_CONTROLLER_OFFSET).cast())
  }
  #[doc = "source-name: TimelineController"]
  pub unsafe fn set_timeline_controller(
    &mut self,
    value: crate::native::client::system::scheduler::base::TimelineController
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TIMELINE_CONTROLLER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SchedulerTimeline {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::system::scheduler::base::scheduler_timeline_members::SchedulerTimelineVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::scheduler::base::scheduler_timeline_members::SchedulerTimelineVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SchedulerTimeline {
  #[doc = "source-name: TimelineController.CurrentTimestamp"]
  pub const BASE_TIMELINE_CONTROLLER_CURRENT_TIMESTAMP_OFFSET: usize = 52;
  #[doc = "source-name: TimelineController.CurrentTimestamp"]
  pub unsafe fn base_timeline_controller_current_timestamp_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_TIMELINE_CONTROLLER_CURRENT_TIMESTAMP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SchedulerTimeline {
  #[doc = "source-name: TimelineController.SchedulerState"]
  pub const BASE_TIMELINE_CONTROLLER_SCHEDULER_STATE_OFFSET: usize = 0;
  #[doc = "source-name: TimelineController.SchedulerState"]
  pub unsafe fn base_timeline_controller_scheduler_state_ptr(
    &self
  ) -> *const crate::native::client::system::scheduler::base::SchedulerState {
    (self as *const Self as *const u8)
      .add(Self::BASE_TIMELINE_CONTROLLER_SCHEDULER_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SchedulerTimeline {
  #[doc = "source-name: TimelineController.VirtualTable"]
  pub const BASE_TIMELINE_CONTROLLER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: TimelineController.VirtualTable"]  pub unsafe fn base_timeline_controller_virtual_table_ptr(&self) -> *const *mut crate::native::client::system::scheduler::base::timeline_controller_members::TimelineControllerVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_TIMELINE_CONTROLLER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::scheduler::base::SchedulerTimeline {
  /// source-name: GetOwningGameObjectIndex
  /// Generated native callable for GetOwningGameObjectIndex.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_owning_game_object_index_4a828d0e4b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4a828d0e4ba9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::scheduler::base::SchedulerTimeline {
  /// source-name: LoadTimelineResources
  /// Generated native callable for LoadTimelineResources.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_timeline_resources_dedd406cb2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u64, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_dedd406cb2f0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u64 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::scheduler::base::SchedulerTimeline {
  /// source-name: UpdateBanner
  /// Generated native callable for UpdateBanner.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_banner_7341184108<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    delta: f32,
    a3: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_734118410874>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, delta, a3) });
    }
  }
}