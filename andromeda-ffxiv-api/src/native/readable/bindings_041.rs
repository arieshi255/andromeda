// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::system::resource::handle::ResourceHandle {
  /// Readable binding for `get_length_f9f287aa95`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_length<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u64, crate::native::support::CallError> {
    unsafe { Self::get_length_f9f287aa95::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::handle::ResourceHandle {
  /// Readable binding for `get_user_data_c1abad251b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_user_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_user_data_c1abad251b::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::handle::ResourceHandle {
  /// Readable binding for `inc_ref_65ba7cb507`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn inc_ref<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::system::resource::handle::ResourceHandle,
    crate::native::support::CallError
  > {
    unsafe { Self::inc_ref_65ba7cb507::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::handle::ResourceHandle {
  /// Readable binding for `load_bf7ef10376`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::load_bf7ef10376::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::resource::handle::ResourceHandle {
  /// Readable binding for `load_dependent_resources_dc16f46df2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_dependent_resources<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::load_dependent_resources_dc16f46df2::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::resource::handle::ResourceHandle {
  /// Readable binding for `load_into_kernel_0905103514`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_into_kernel<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::load_into_kernel_0905103514::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::handle::ResourceHandle {
  /// Readable binding for `read_8c4911c38d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn read<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::file::FileDescriptor,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::read_8c4911c38d::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::resource::handle::ResourceHandle {
  /// Readable binding for `reread_624670d70b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reread<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::file::FileDescriptor,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::reread_624670d70b::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::resource::handle::TerrainResourceHandle {
  /// Readable binding for `get_clip_distance_86550005a3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_clip_distance<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_clip_distance_86550005a3::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::handle::TerrainResourceHandle {
  /// Readable binding for `get_file_version_4b78f263fc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_file_version<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_file_version_4b78f263fc::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::handle::TerrainResourceHandle {
  /// Readable binding for `get_tile_coordinate_array_817adc0ab3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_tile_coordinate_array<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::system::resource::handle::TerrainGridCoordinates,
    crate::native::support::CallError
  > {
    unsafe { Self::get_tile_coordinate_array_817adc0ab3::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::handle::TerrainResourceHandle {
  /// Readable binding for `get_tile_count_d737f67035`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_tile_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_tile_count_d737f67035::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::handle::TerrainResourceHandle {
  /// Readable binding for `get_tile_width_ed8285619d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_tile_width<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_tile_width_ed8285619d::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::handle::TerrainResourceHandle {
  /// Readable binding for `get_unk10_d5db8166ec`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_unk10<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_unk10_d5db8166ec::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::ResourceEventListener {
  /// Readable binding for `dtor_c2605c2a5b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::system::resource::ResourceEventListener,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_c2605c2a5b::<P>(receiver, context) }
  }
}
impl crate::native::client::system::resource::ResourceEventListener {
  /// Readable binding for `load_9b01a17ceb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::resource::handle::ResourceHandle
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::load_9b01a17ceb::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::resource::ResourceGraph {
  /// Readable binding for `find_resource_handle_e57b19d2b2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn find_resource_handle<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::resource::ResourceCategory,
    arg1: *mut u32,
    arg2: *mut u32
  ) -> core::result::Result<
    *mut crate::native::client::system::resource::handle::ResourceHandle,
    crate::native::support::CallError
  > {
    unsafe { Self::find_resource_handle_e57b19d2b2::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::resource::ResourceManager {
  /// Readable binding for `instance_98b96b02d1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_98b96b02d1::<P>(context) }
  }
}
impl crate::native::client::system::scheduler::ActionTimelineManager {
  /// Readable binding for `add_layout_timeline_object_d90945417e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_layout_timeline_object<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut *mut crate::native::client::system::scheduler::SchedulerInstanceObject,
    arg1: *mut core::ffi::c_void,
    arg2: *mut core::ffi::c_void
  ) -> core::result::Result<
    *mut *mut crate::native::client::system::scheduler::SchedulerInstanceObject,
    crate::native::support::CallError
  > {
    unsafe { Self::add_layout_timeline_object_d90945417e::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::scheduler::ActionTimelineManager {
  /// Readable binding for `insert_timeline_group_2ec71e0495`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn insert_timeline_group<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<
    *mut crate::native::client::system::scheduler::TimelineGroup,
    crate::native::support::CallError
  > {
    unsafe { Self::insert_timeline_group_2ec71e0495::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::scheduler::ActionTimelineManager {
  /// Readable binding for `instance_ba80205443`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_ba80205443::<P>(context) }
  }
}
impl crate::native::client::system::scheduler::ActionTimelineManager {
  /// Readable binding for `preload_action_tmb_6f5cef5d5e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn preload_action_tmb<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::scheduler::action_timeline_manager_members::PreloadActionTmbInfo
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::preload_action_tmb_6f5cef5d5e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::scheduler::base::SchedulerState {
  /// Readable binding for `dtor_1991fecf5a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::system::scheduler::base::SchedulerState,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_1991fecf5a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::scheduler::base::SchedulerTimeline {
  /// Readable binding for `get_owning_game_object_index_4a828d0e4b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_owning_game_object_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_owning_game_object_index_4a828d0e4b::<P>(receiver, context) }
  }
}
impl crate::native::client::system::scheduler::base::SchedulerTimeline {
  /// Readable binding for `load_timeline_resources_dedd406cb2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_timeline_resources<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u64, crate::native::support::CallError> {
    unsafe { Self::load_timeline_resources_dedd406cb2::<P>(receiver, context) }
  }
}
impl crate::native::client::system::scheduler::base::SchedulerTimeline {
  /// Readable binding for `update_banner_7341184108`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_banner<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_banner_7341184108::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::scheduler::base::TimelineController {
  /// Readable binding for `process_all_f76c7c3060`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_all<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_all_f76c7c3060::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::scheduler::clip::BaseClip {
  /// Readable binding for `event10_dda2c04532`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn event10<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::event10_dda2c04532::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::scheduler::clip::BaseClip {
  /// Readable binding for `event15_2978af6b2e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn event15<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::event15_2978af6b2e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::scheduler::clip::BaseClip {
  /// Readable binding for `event16_d3d28aeaa6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn event16<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::event16_d3d28aeaa6::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::scheduler::clip::BaseClip {
  /// Readable binding for `is_finished_dffd6f696c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_finished<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_finished_dffd6f696c::<P>(receiver, context) }
  }
}
impl crate::native::client::system::scheduler::clip::BaseClip {
  /// Readable binding for `process_event_d76d760a6a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_event<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_event_d76d760a6a::<P>(receiver, context, arg0, arg1) }
  }
}
