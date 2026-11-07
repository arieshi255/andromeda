// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::graphics::scene::ResidentResourceManager {
  /// Readable binding for `instance_719693e22e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_719693e22e::<P>(context) }
  }
}
impl crate::native::client::graphics::scene::Terrain {
  /// Readable binding for `create_terrain_plates_6a77b77e7c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_terrain_plates<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::create_terrain_plates_6a77b77e7c::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::Terrain {
  /// Readable binding for `create_vertical_fog_plates_bbf5dde814`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_vertical_fog_plates<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::create_vertical_fog_plates_bbf5dde814::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::Terrain {
  /// Readable binding for `create_water_plates_e8d86c2922`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_water_plates<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::create_water_plates_e8d86c2922::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::Terrain {
  /// Readable binding for `load_grass_5e59c4c0d0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_grass<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::load_grass_5e59c4c0d0::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::Terrain {
  /// Readable binding for `load_tile_models_16faf2bce8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_tile_models<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::load_tile_models_16faf2bce8::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::VfxObject {
  /// Readable binding for `update_e0444e6fe5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32,
    arg1: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_e0444e6fe5::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::scene::Weapon {
  /// Readable binding for `create_dfe12f8517`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::scene::WeaponCreateInfo
  ) -> core::result::Result<*mut crate::native::client::graphics::scene::Weapon, crate::native::support::CallError> {
    unsafe { Self::create_dfe12f8517::<P>(context, arg0) }
  }
}
impl crate::native::client::graphics::scene::Weapon {
  /// Readable binding for `ctor_458a747cec`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::graphics::scene::Weapon, crate::native::support::CallError> {
    unsafe { Self::ctor_458a747cec::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::Weapon {
  /// Readable binding for `initialize_a855f6568f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn initialize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::scene::WeaponCreateInfo
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::initialize_a855f6568f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::World {
  /// Readable binding for `instance_fd980b3392`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_fd980b3392::<P>(context) }
  }
}
impl crate::native::client::graphics::Singleton {
  /// Readable binding for `dtor_8022b0e625`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::graphics::Singleton, crate::native::support::CallError> {
    unsafe { Self::dtor_8022b0e625::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::FileSceneTimelineDescription {
  /// Readable binding for `get_c010_data_a2bd5c6793`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_c010_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut u8, crate::native::support::CallError> {
    unsafe { Self::get_c010_data_a2bd5c6793::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::group::SGActionController {
  /// Readable binding for `set_rotation_f7e58b746a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_rotation<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::layout_engine::ILayoutInstance,
    arg1: *mut crate::native::interop::framework::Quaternion
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_rotation_f7e58b746a::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::layout_engine::group::SGActionController {
  /// Readable binding for `set_scale_772886b0d9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_scale<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::layout_engine::ILayoutInstance,
    arg1: *mut crate::native::interop::framework::Vector3
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_scale_772886b0d9::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::layout_engine::group::SGActionController {
  /// Readable binding for `set_transform_f48b34c5c8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_transform<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::layout_engine::ILayoutInstance,
    arg1: *mut crate::native::client::layout_engine::Transform
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_transform_f48b34c5c8::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::layout_engine::group::SGActionController {
  /// Readable binding for `set_translation_312d4380f4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_translation<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::layout_engine::ILayoutInstance,
    arg1: *mut crate::native::interop::framework::Vector3
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_translation_312d4380f4::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::layout_engine::group::SGActionController {
  /// Readable binding for `tick_b31d4d4341`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn tick<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::tick_b31d4d4341::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::group::SGTransformActionController {
  /// Readable binding for `load_from_file_3304710565`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_from_file<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::load_from_file_3304710565::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
  /// Readable binding for `get_object_stain_color_by_index_ce2d6c95a1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_object_stain_color_by_index<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::graphics::ByteColor, crate::native::support::CallError> {
    unsafe { Self::get_object_stain_color_by_index_ce2d6c95a1::<P>(context, arg0) }
  }
}
impl crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
  /// Readable binding for `init_animation_handlers_f51cd65637`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn init_animation_handlers<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::init_animation_handlers_f51cd65637::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
  /// Readable binding for `init_timelines_ade5b90218`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn init_timelines<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::init_timelines_ade5b90218::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
  /// Readable binding for `is_timeline_index_valid_3b5c4725bc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_timeline_index_valid<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_timeline_index_valid_3b5c4725bc::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
  /// Readable binding for `is_timeline_playing_4f193928b9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_timeline_playing<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_timeline_playing_4f193928b9::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
  /// Readable binding for `play_timeline_205121d71c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn play_timeline<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::play_timeline_205121d71c::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
  /// Readable binding for `reapply_stain_07a8f9fa65`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reapply_stain<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reapply_stain_07a8f9fa65::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::group::SharedGroupLayoutInstance {
  /// Readable binding for `stop_timeline_0b50314c8f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn stop_timeline<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::stop_timeline_0b50314c8f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::group::TimeLineContainer {
  /// Readable binding for `find_instance_by_sub_id_5f152afc91`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn find_instance_by_sub_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<
    *mut crate::native::client::layout_engine::group::TimeLineLayoutInstance,
    crate::native::support::CallError
  > {
    unsafe { Self::find_instance_by_sub_id_5f152afc91::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `apply_stain_e7e7aa058e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn apply_stain<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::ByteColor
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::apply_stain_e7e7aa058e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `create_primary_2dacaedc8a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_primary<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::layout_engine::Transform,
    arg1: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::create_primary_2dacaedc8a::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `create_secondary_b83719a92f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_secondary<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::create_secondary_b83719a92f::<P>(receiver, context) }
  }
}
impl crate::native::client::layout_engine::ILayoutInstance {
  /// Readable binding for `deinit_fabacd3519`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn deinit<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::deinit_fabacd3519::<P>(receiver, context) }
  }
}
