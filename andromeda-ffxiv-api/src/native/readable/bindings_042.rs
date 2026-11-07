// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::system::scheduler::clip::BaseClip {
  /// Readable binding for `publish_0c4af3039a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn publish<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::publish_0c4af3039a::<P>(receiver, context) }
  }
}
impl crate::native::client::system::scheduler::clip::BaseClip {
  /// Readable binding for `resolve_text_6025031643`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn resolve_text<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::resolve_text_6025031643::<P>(receiver, context) }
  }
}
impl crate::native::client::system::scheduler::clip::InstanceContentTextClip {
  /// Readable binding for `open_or_update_talk_subtitle_80f5ce202c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_or_update_talk_subtitle<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: *mut crate::native::component::gui::AtkValue,
    arg2: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_or_update_talk_subtitle_80f5ce202c::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::scheduler::clip::InstanceContentTextClip {
  /// Readable binding for `update_talk_subtitle_layout_7c7900729d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_talk_subtitle_layout<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut f32,
    arg1: *mut f32,
    arg2: *mut f32,
    arg3: *mut f32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::update_talk_subtitle_layout_7c7900729d::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::system::scheduler::instance::LayoutReferenceObject {
  /// Readable binding for `get_layout_instance1_4fb94b3c14`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_layout_instance1<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::layout_engine::ILayoutInstance, crate::native::support::CallError>
  {
    unsafe { Self::get_layout_instance1_4fb94b3c14::<P>(receiver, context) }
  }
}
impl crate::native::client::system::scheduler::instance::LayoutReferenceObject {
  /// Readable binding for `get_layout_instance2_de7b0fbbe8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_layout_instance2<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::layout_engine::ILayoutInstance, crate::native::support::CallError>
  {
    unsafe { Self::get_layout_instance2_de7b0fbbe8::<P>(receiver, context) }
  }
}
impl crate::native::client::system::scheduler::instance::LayoutReferenceObject {
  /// Readable binding for `get_parent_instance1_affb00c4f0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_parent_instance1<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance,
    crate::native::support::CallError
  > {
    unsafe { Self::get_parent_instance1_affb00c4f0::<P>(receiver, context) }
  }
}
impl crate::native::client::system::scheduler::instance::LayoutReferenceObject {
  /// Readable binding for `get_parent_instance2_9cabd4f5f3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_parent_instance2<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::layout_engine::group::SharedGroupLayoutInstance,
    crate::native::support::CallError
  > {
    unsafe { Self::get_parent_instance2_9cabd4f5f3::<P>(receiver, context) }
  }
}
impl crate::native::client::system::scheduler::instance::LayoutSharedGroupObject {
  /// Readable binding for `insert_object_35e6e8cff0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn insert_object<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::layout_engine::ILayoutInstance
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::insert_object_35e6e8cff0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::scheduler::resource::SchedulerResource {
  /// Readable binding for `get_resource_data_67b3d7a2ee`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_resource_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u32
  ) -> core::result::Result<*mut u8, crate::native::support::CallError> {
    unsafe { Self::get_resource_data_67b3d7a2ee::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::scheduler::resource::SchedulerResourceManagement {
  /// Readable binding for `instance_f90e635c9e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_f90e635c9e::<P>(context) }
  }
}
impl crate::native::client::system::scheduler::ScheduleManagement {
  /// Readable binding for `create_cut_scene_controller_d40a22d08e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_cut_scene_controller<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u8,
    arg1: u32,
    arg2: u8
  ) -> core::result::Result<
    *mut crate::native::client::system::scheduler::base::CutSceneController,
    crate::native::support::CallError
  > {
    unsafe { Self::create_cut_scene_controller_d40a22d08e::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::scheduler::ScheduleManagement {
  /// Readable binding for `instance_2ee570db3d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_2ee570db3d::<P>(context) }
  }
}
impl crate::native::client::system::scheduler::ScheduleManagement {
  /// Readable binding for `is_cut_scene_playing_743bb7732e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_cut_scene_playing<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_cut_scene_playing_743bb7732e::<P>(receiver, context) }
  }
}
impl crate::native::client::system::streaming::StreamingPlayer {
  /// Readable binding for `instance_383a5de858`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_383a5de858::<P>(context) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `clear_46839fa3d7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn clear<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::clear_46839fa3d7::<P>(receiver, context) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `concat_40bdb3575a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn concat<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: *mut crate::native::client::system::string::Utf8String,
    arg2: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError>
  {
    unsafe { Self::concat_40bdb3575a::<P>(context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `copy_2c5432945d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn copy<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::copy_2c5432945d::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `copy_sub_str_to_bb89511d77`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn copy_sub_str_to<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: u64,
    arg2: i64
  ) -> core::result::Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError>
  {
    unsafe { Self::copy_sub_str_to_bb89511d77::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `ctor__from_sequence_4683659746`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor_from_sequence<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u8,
    arg1: usize
  ) -> core::result::Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError>
  {
    unsafe { Self::ctor__from_sequence_4683659746::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `ctor_173e5e4ab5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError>
  {
    unsafe { Self::ctor_173e5e4ab5::<P>(receiver, context) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `dtor_4996d130d3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::dtor_4996d130d3::<P>(receiver, context) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `equal_to_26fbae4aba`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn equal_to<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::equal_to_26fbae4aba::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `find_first_of_22c9ad3318`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn find_first_of<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: u64,
    arg2: u8
  ) -> core::result::Result<i64, crate::native::support::CallError> {
    unsafe { Self::find_first_of_22c9ad3318::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `find_last_of_b395dcdde0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn find_last_of<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: u64,
    arg2: u8
  ) -> core::result::Result<i64, crate::native::support::CallError> {
    unsafe { Self::find_last_of_b395dcdde0::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `get_char_at_e3838bd1db`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_char_at<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_char_at_e3838bd1db::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `get_parts_a08231c532`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_parts<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get_parts_a08231c532::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `index_of_94ab88040f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn index_of<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: u64
  ) -> core::result::Result<i64, crate::native::support::CallError> {
    unsafe { Self::index_of_94ab88040f::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `replace_6a0997adf0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn replace<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError>
  {
    unsafe { Self::replace_6a0997adf0::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `sub_str_1c5e8d7057`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn sub_str<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: isize,
    arg1: u64,
    arg2: i64
  ) -> core::result::Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError>
  {
    unsafe { Self::sub_str_1c5e8d7057::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `to_integer_9c6b1f37b1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn to_integer<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: i32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::to_integer_9c6b1f37b1::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::system::string::Utf8String {
  /// Readable binding for `to_lower_7f37c0df76`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn to_lower<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError>
  {
    unsafe { Self::to_lower_7f37c0df76::<P>(receiver, context) }
  }
}
