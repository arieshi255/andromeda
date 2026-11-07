// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::graphics::scene::DrawObject {
  /// Readable binding for `get_attach_bone_local_location_c2e7152dca`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_attach_bone_local_location<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::Vector3,
    arg1: i32
  ) -> core::result::Result<*mut crate::native::common::math::Vector3, crate::native::support::CallError> {
    unsafe { Self::get_attach_bone_local_location_c2e7152dca::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::scene::DrawObject {
  /// Readable binding for `get_attach_bone_world_location_a447845c97`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_attach_bone_world_location<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<*mut crate::native::common::math::Vector3, crate::native::support::CallError> {
    unsafe { Self::get_attach_bone_world_location_a447845c97::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::DrawObject {
  /// Readable binding for `get_attach_bone_world_transform_2993ef37b5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_attach_bone_world_transform<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::Matrix4x4,
    arg1: i32
  ) -> core::result::Result<*mut crate::native::common::math::Matrix4x4, crate::native::support::CallError> {
    unsafe { Self::get_attach_bone_world_transform_2993ef37b5::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::scene::DrawObject {
  /// Readable binding for `get_target_status_b643520fb3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_target_status<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_target_status_b643520fb3::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::DrawObject {
  /// Readable binding for `get_transparency_fb7ec22f6c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_transparency<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<f32, crate::native::support::CallError> {
    unsafe { Self::get_transparency_fb7ec22f6c::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::DrawObject {
  /// Readable binding for `has_attach_bone_919ec7978f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn has_attach_bone<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::has_attach_bone_919ec7978f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::DrawObject {
  /// Readable binding for `hit_test_bounds_af6bf982d7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn hit_test_bounds<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::Ray,
    arg1: *mut crate::native::common::math::Vector3
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::hit_test_bounds_af6bf982d7::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::scene::DrawObject {
  /// Readable binding for `hit_test_bounds_no_output_0246b38739`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn hit_test_bounds_no_output<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::Ray
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::hit_test_bounds_no_output_0246b38739::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::DrawObject {
  /// Readable binding for `set_target_status_62139cec18`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_target_status<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_target_status_62139cec18::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::DrawObject {
  /// Readable binding for `set_transparency_6530f4be29`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_transparency<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_transparency_6530f4be29::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::DrawObject {
  /// Readable binding for `update_culling_c2f72439ca`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_culling<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_culling_c2f72439ca::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::DrawObject {
  /// Readable binding for `update_materials_492f855e11`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_materials<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_materials_492f855e11::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::DrawObject {
  /// Readable binding for `update_transforms_62cf08c74c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_transforms<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_transforms_62cf08c74c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::EnvLocation {
  /// Readable binding for `try_create_5a11b63906`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn try_create<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::graphics::scene::EnvLocation, crate::native::support::CallError>
  {
    unsafe { Self::try_create_5a11b63906::<P>(context) }
  }
}
impl crate::native::client::graphics::scene::EnvLocation {
  /// Readable binding for `try_destroy_0e081241d3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn try_destroy<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut *mut crate::native::client::graphics::scene::EnvLocation
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::try_destroy_0e081241d3::<P>(context, arg0) }
  }
}
impl crate::native::client::graphics::scene::EnvScene {
  /// Readable binding for `add_location_0a8d1066f9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_location<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::scene::EnvLocation
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::add_location_0a8d1066f9::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::EnvScene {
  /// Readable binding for `remove_location_9ef034582c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn remove_location<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::scene::EnvLocation
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::remove_location_9ef034582c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::Human {
  /// Readable binding for `ctor_fbe598c8e9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::graphics::scene::Human, crate::native::support::CallError> {
    unsafe { Self::ctor_fbe598c8e9::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::human_members::DrawData {
  /// Readable binding for `ctor_ef4d82cb12`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::graphics::scene::human_members::DrawData,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_ef4d82cb12::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::Human {
  /// Readable binding for `setup_from_character_data_8b087ec368`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_from_character_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::scene::human_members::DrawData
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::setup_from_character_data_8b087ec368::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::Human {
  /// Readable binding for `setup_visor_88135d148e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_visor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u16,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::setup_visor_88135d148e::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::scene::Human {
  /// Readable binding for `update_draw_data_79fe742726`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_draw_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::scene::human_members::DrawData,
    arg1: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::update_draw_data_79fe742726::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::scene::Monster {
  /// Readable binding for `ctor_517e1cdffd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::graphics::scene::Monster, crate::native::support::CallError> {
    unsafe { Self::ctor_517e1cdffd::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::monster_members::DrawData {
  /// Readable binding for `ctor_db79774bbd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::graphics::scene::monster_members::DrawData,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_db79774bbd::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::monster_members::DrawData {
  /// Readable binding for `set_load_mount_animations_e9d98eb97c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_load_mount_animations<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_load_mount_animations_e9d98eb97c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::monster_members::DrawData {
  /// Readable binding for `set_load_ornament_animations_1bbd4a4fec`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_load_ornament_animations<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_load_ornament_animations_1bbd4a4fec::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::Monster {
  /// Readable binding for `setup_from_data_4c7012fdd4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_from_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::setup_from_data_4c7012fdd4::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::Object {
  /// Readable binding for `add_child_32b950512e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn add_child<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::scene::Object
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::add_child_32b950512e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::Object {
  /// Readable binding for `cleanup_render_7261b62b84`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn cleanup_render<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::cleanup_render_7261b62b84::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::Object {
  /// Readable binding for `dtor_08f4fe292b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::graphics::scene::Object, crate::native::support::CallError> {
    unsafe { Self::dtor_08f4fe292b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::Object {
  /// Readable binding for `on_added_to_world_235d452ceb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_added_to_world<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_added_to_world_235d452ceb::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::Object {
  /// Readable binding for `update_render_acb7ae298d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_render<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_render_acb7ae298d::<P>(receiver, context) }
  }
}
