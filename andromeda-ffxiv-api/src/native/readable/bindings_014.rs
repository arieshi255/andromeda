// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::game::object::ClientObjectManager {
  /// Readable binding for `delete_object_by_index_08fb636ec1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn delete_object_by_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::delete_object_by_index_08fb636ec1::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::object::ClientObjectManager {
  /// Readable binding for `get_index_by_object_ca58459882`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_index_by_object<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::object::GameObject
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_index_by_object_ca58459882::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::object::ClientObjectManager {
  /// Readable binding for `get_object_by_index_9fb6a93e08`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_object_by_index<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16
  ) -> core::result::Result<*mut crate::native::client::game::character::Character, crate::native::support::CallError>
  {
    unsafe { Self::get_object_by_index_9fb6a93e08::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::object::ClientObjectManager {
  /// Readable binding for `instance_eea647596b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_eea647596b::<P>(context) }
  }
}
impl crate::native::client::game::object::EventObject {
  /// Readable binding for `get_event_handlers_bfd21ffe61`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_event_handlers<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut *mut crate::native::client::game::event::EventHandler
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_event_handlers_bfd21ffe61::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::object::EventObject {
  /// Readable binding for `play_animation_4c85281431`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn play_animation<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32,
    arg2: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::play_animation_4c85281431::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::object::EventObject {
  /// Readable binding for `set_shared_timeline_state_dfa7e4189a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_shared_timeline_state_native<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: u8,
    arg2: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_shared_timeline_state_dfa7e4189a::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::object::EventObject {
  /// Readable binding for `update_timelines_by_bitmask_14a362f316`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_timelines_by_bitmask<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_timelines_by_bitmask_14a362f316::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::game::object::EventObjectManager {
  /// Readable binding for `instance_51c4bd0b75`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_51c4bd0b75::<P>(context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `disable_draw_d5514046f7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn disable_draw<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::disable_draw_d5514046f7::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `dtor_223e27e7b8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::game::object::GameObject, crate::native::support::CallError> {
    unsafe { Self::dtor_223e27e7b8::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `enable_draw_e2bc2a151f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn enable_draw<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::enable_draw_e2bc2a151f::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `get_as_character_4e79abc36a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_as_character<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::game::character::Character, crate::native::support::CallError>
  {
    unsafe { Self::get_as_character_4e79abc36a::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `get_center_position_a7e13b8e29`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_center_position<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::Vector3
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get_center_position_a7e13b8e29::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `get_character_base_87f740aab8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_character_base<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::graphics::scene::CharacterBase, crate::native::support::CallError>
  {
    unsafe { Self::get_character_base_87f740aab8::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `get_draw_object_5ae9e9baa3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_draw_object<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::graphics::scene::DrawObject, crate::native::support::CallError>
  {
    unsafe { Self::get_draw_object_5ae9e9baa3::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `get_event_handlers_impl_8191fe7f7f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_event_handlers_impl<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut *mut crate::native::client::game::event::EventHandler
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_event_handlers_impl_8191fe7f7f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `get_height_7642c6ce54`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_height<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_height_7642c6ce54::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `get_is_targetable_e9215b3273`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_is_targetable<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_is_targetable_e9215b3273::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `get_name_id_c1db5a25c6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_name_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_name_id_c1db5a25c6::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `get_name_plate_color_type_d7da04b303`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_name_plate_color_type<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_name_plate_color_type_d7da04b303::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `get_name_plate_world_position_7addb16d03`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_name_plate_world_position<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::Vector3
  ) -> core::result::Result<*mut crate::native::common::math::Vector3, crate::native::support::CallError> {
    unsafe { Self::get_name_plate_world_position_7addb16d03::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `get_obj_str_id_9179d54df5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_obj_str_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_obj_str_id_9179d54df5::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `get_position_96d78e30c5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_position<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::common::math::Vector3, crate::native::support::CallError> {
    unsafe { Self::get_position_96d78e30c5::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `get_radius_a43c28590b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_radius<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_radius_a43c28590b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `get_sex_45d4d5df0a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_sex<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_sex_45d4d5df0a::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `intersects_ray_cec4b996dc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn intersects_ray<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::Ray,
    arg1: *mut crate::native::common::math::Vector3,
    arg2: *mut u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::intersects_ray_cec4b996dc::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `is_character_4cb4b3a54f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_character<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_character_4cb4b3a54f::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `is_dead_608efeba16`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_dead<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_dead_608efeba16::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `is_not_mounted_ecb8de7def`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_not_mounted<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_not_mounted_ecb8de7def::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `is_ready_to_draw_86d5d9d9fe`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_ready_to_draw<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_ready_to_draw_86d5d9d9fe::<P>(receiver, context) }
  }
}
impl crate::native::client::game::object::GameObject {
  /// Readable binding for `is_shared_group_loaded_2ffde339cd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_shared_group_loaded<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_shared_group_loaded_2ffde339cd::<P>(receiver, context) }
  }
}
