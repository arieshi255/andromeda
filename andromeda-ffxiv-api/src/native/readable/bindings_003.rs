// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::character::TimelineContainer {
  /// Readable binding for `set_lips_override_timeline_a1100c178e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_lips_override_timeline<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_lips_override_timeline_a1100c178e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::character::TransformationContainer {
  /// Readable binding for `set_transformation_dc9cf56856`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_transformation<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u8,
    arg2: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_transformation_dc9cf56856::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::character::VfxContainer {
  /// Readable binding for `load_character_sound_2d7e881c3f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_character_sound<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32,
    arg2: isize,
    arg3: u64,
    arg4: i32,
    arg5: i32,
    arg6: u64
  ) -> core::result::Result<isize, crate::native::support::CallError> {
    unsafe { Self::load_character_sound_2d7e881c3f::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4, arg5, arg6) }
  }
}
impl crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface {
  /// Readable binding for `get_max_slot_count_1689b23e61`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_max_slot_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_max_slot_count_1689b23e61::<P>(receiver, context) }
  }
}
impl crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface {
  /// Readable binding for `get_slot_6802dc9be2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_slot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::game::charamake_avatar_save_data_container_members::SavedAppearanceSlot,
    crate::native::support::CallError
  > {
    unsafe { Self::get_slot_6802dc9be2::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface {
  /// Readable binding for `get_valid_slot_count_c6d9571395`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_valid_slot_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_valid_slot_count_c6d9571395::<P>(receiver, context) }
  }
}
impl crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface {
  /// Readable binding for `is_slot_valid_110507f570`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_slot_valid<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_slot_valid_110507f570::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::charamake_avatar_save_data_container_members::ContainerInterface {
  /// Readable binding for `update_valid_slot_count_588fcee05e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_valid_slot_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::update_valid_slot_count_588fcee05e::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ChocoboTaxiManager {
  /// Readable binding for `instance_e9bb2d2c6f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_e9bb2d2c6f::<P>(context) }
  }
}
impl crate::native::client::game::ColliderProvider {
  /// Readable binding for `instance_4921729217`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_4921729217::<P>(context) }
  }
}
impl crate::native::client::game::Conditions {
  /// Readable binding for `has_permission_145e4612c0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_permission<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: i32,
    arg2: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_permission_145e4612c0::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::Conditions {
  /// Readable binding for `instance_c55cdb79d3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_c55cdb79d3::<P>(context) }
  }
}
impl crate::native::client::game::ContentInventoryManager {
  /// Readable binding for `has_item_id_3da7c0e142`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_item_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_item_id_3da7c0e142::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ContentInventoryManager {
  /// Readable binding for `instance_22e2dbe7bb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_22e2dbe7bb::<P>(context) }
  }
}
impl crate::native::client::game::ContentInventoryProvider {
  /// Readable binding for `dtor_ca31cba9bf`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::game::ContentInventoryProvider, crate::native::support::CallError>
  {
    unsafe { Self::dtor_ca31cba9bf::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ContentInventoryProvider {
  /// Readable binding for `has_item_id_e27c036215`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_item_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_item_id_e27c036215::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ContentInventoryProvider {
  /// Readable binding for `is_valid_territory_type_261a94d3fb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_valid_territory_type<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_valid_territory_type_261a94d3fb::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::ContentInventoryProvider {
  /// Readable binding for `setup_9ef9cbaf62`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::setup_9ef9cbaf62::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ContentInventoryProvider {
  /// Readable binding for `update_6aef7c36af`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_6aef7c36af::<P>(receiver, context) }
  }
}
impl crate::native::client::game::ContentsReplayManager {
  /// Readable binding for `instance_fe68ae202a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_fe68ae202a::<P>(context) }
  }
}
impl crate::native::client::game::control::ActionTimelineSequencer {
  /// Readable binding for `get_slot_speed_ccd912cde0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_slot_speed<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_slot_speed_ccd912cde0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::control::ActionTimelineSequencer {
  /// Readable binding for `get_slot_timeline_aa7e639009`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_slot_timeline<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u16, crate::native::support::CallError> {
    unsafe { Self::get_slot_timeline_aa7e639009::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::control::ActionTimelineSequencer {
  /// Readable binding for `play_timeline_5d547ed8f7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn play_timeline<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::play_timeline_5d547ed8f7::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::control::ActionTimelineSequencer {
  /// Readable binding for `set_slot_speed_710a002737`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_slot_speed<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_slot_speed_710a002737::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::control::ActionTimelineSequencer {
  /// Readable binding for `set_slot_timeline_e864c6ade8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_slot_timeline<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_slot_timeline_e864c6ade8::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::control::CameraManager {
  /// Readable binding for `get_active_camera_e3f072e39d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_active_camera<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::game::Camera, crate::native::support::CallError> {
    unsafe { Self::get_active_camera_e3f072e39d::<P>(receiver, context) }
  }
}
impl crate::native::client::game::control::Control {
  /// Readable binding for `create_spectator_control_cf74d9b555`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_spectator_control<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::create_spectator_control_cf74d9b555::<P>(receiver, context) }
  }
}
impl crate::native::client::game::control::Control {
  /// Readable binding for `free_spectator_control_14c22c60e2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn free_spectator_control<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::free_spectator_control_14c22c60e2::<P>(receiver, context) }
  }
}
impl crate::native::client::game::control::Control {
  /// Readable binding for `get_local_player_840d00bde4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_local_player<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::get_local_player_840d00bde4::<P>(context) }
  }
}
impl crate::native::client::game::control::Control {
  /// Readable binding for `instance_a24b198410`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_a24b198410::<P>(context) }
  }
}
impl crate::native::client::game::control::EmoteController {
  /// Readable binding for `get_pose_kind_dc87ad0ef7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_pose_kind<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_pose_kind_dc87ad0ef7::<P>(receiver, context) }
  }
}
impl crate::native::client::game::control::EmoteController {
  /// Readable binding for `is_emoting_92bd4cb5ba`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_emoting<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_emoting_92bd4cb5ba::<P>(receiver, context) }
  }
}
