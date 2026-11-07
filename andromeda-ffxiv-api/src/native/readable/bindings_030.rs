// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::graphics::render::SkeletonUpdater {
  /// Readable binding for `sample_animations_4eefebb218`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn sample_animations<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::render::Skeleton,
    arg1: f32,
    arg2: *mut crate::native::havok::common::base::container::array::hkArray__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_playback_sampleandblend_hkasampleblendjob
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::sample_animations_4eefebb218::<P>(context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::graphics::render::TerrainPlate {
  /// Readable binding for `compute_axis_aligned_bounds_a504e1919c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn compute_axis_aligned_bounds<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::AxisAlignedBounds
  ) -> core::result::Result<*mut crate::native::common::math::AxisAlignedBounds, crate::native::support::CallError> {
    unsafe { Self::compute_axis_aligned_bounds_a504e1919c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::render::VerticalFogPlate {
  /// Readable binding for `compute_axis_aligned_bounds_6a9118e122`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn compute_axis_aligned_bounds<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::AxisAlignedBounds
  ) -> core::result::Result<*mut crate::native::common::math::AxisAlignedBounds, crate::native::support::CallError> {
    unsafe { Self::compute_axis_aligned_bounds_6a9118e122::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::render::WaterPlate {
  /// Readable binding for `compute_axis_aligned_bounds_ef5bfded31`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn compute_axis_aligned_bounds<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::AxisAlignedBounds
  ) -> core::result::Result<*mut crate::native::common::math::AxisAlignedBounds, crate::native::support::CallError> {
    unsafe { Self::compute_axis_aligned_bounds_ef5bfded31::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::BgObject {
  /// Readable binding for `reset_flags_b2761219a6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_flags<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_flags_b2761219a6::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::BgObjectStainBuffer {
  /// Readable binding for `initialize_c0925a2eef`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn initialize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::resource::handle::ModelResourceHandle
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::initialize_c0925a2eef::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::Camera {
  /// Readable binding for `screen_point_to_ray_c83fd479ed`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn screen_point_to_ray<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::Ray,
    arg1: i32,
    arg2: i32
  ) -> core::result::Result<*mut crate::native::client::graphics::Ray, crate::native::support::CallError> {
    unsafe { Self::screen_point_to_ray_c83fd479ed::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::graphics::scene::Camera {
  /// Readable binding for `world_to_screen_point_95edb80877`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn world_to_screen_point<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::Vector2,
    arg1: *mut crate::native::common::math::Vector3
  ) -> core::result::Result<*mut crate::native::common::math::Vector2, crate::native::support::CallError> {
    unsafe { Self::world_to_screen_point_95edb80877::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::scene::CameraManager {
  /// Readable binding for `instance_00d450d7f6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_00d450d7f6::<P>(context) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `create_09471c71c8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::character::CustomizeData,
    arg2: *mut crate::native::client::game::character::EquipmentModelId,
    arg3: u8
  ) -> core::result::Result<*mut crate::native::client::graphics::scene::CharacterBase, crate::native::support::CallError>
  {
    unsafe { Self::create_09471c71c8::<P>(context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `create_deformer_5ae5e12681`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_deformer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<isize, crate::native::support::CallError> {
    unsafe { Self::create_deformer_5ae5e12681::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `create_render_model_da23291b08`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn create_render_model<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::resource::handle::ModelResourceHandle,
    arg1: isize
  ) -> core::result::Result<*mut crate::native::client::graphics::render::Model, crate::native::support::CallError> {
    unsafe { Self::create_render_model_da23291b08::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `destroy_6adb9b363f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn destroy<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::destroy_6adb9b363f::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `get_dye_for_slot_0a5aeee6d4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_dye_for_slot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: u32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_dye_for_slot_0a5aeee6d4::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `get_equipment_slot_model_a2778e577b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_equipment_slot_model<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::EquipmentModelId,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get_equipment_slot_model_a2778e577b::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `get_glasses_slot_model_c3f029bbbc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_glasses_slot_model<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::game::character::EquipmentModelId,
    arg1: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::get_glasses_slot_model_c3f029bbbc::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `is_free_company_crest_visible_on_slot_4c1716b468`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_free_company_crest_visible_on_slot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_free_company_crest_visible_on_slot_4c1716b468::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `load_slot_411d6f9873`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn load_slot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::load_slot_411d6f9873::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `on_render_material_8256ed90a1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_render_material<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_render_material_8256ed90a1::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `on_render_model_ba05a687cc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_render_model<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::render::Model
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::on_render_model_ba05a687cc::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `populate_animations_from_staging_6130f79ab8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn populate_animations_from_staging<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::populate_animations_from_staging_6130f79ab8::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `set_equipment_slot_model_64272c0637`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_equipment_slot_model<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::character::EquipmentModelId
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_equipment_slot_model_64272c0637::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `set_free_company_crest_94722321d3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_free_company_crest<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::kernel::Texture
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_free_company_crest_94722321d3::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `set_free_company_crest_visible_on_slot_878e5a5c0f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_free_company_crest_visible_on_slot<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_free_company_crest_visible_on_slot_878e5a5c0f::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `set_glasses_slot_model_68395dcb1a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_glasses_slot_model<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: *mut crate::native::client::game::character::EquipmentModelId
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_glasses_slot_model_68395dcb1a::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::scene::CharacterBase {
  /// Readable binding for `setup_slot_model_565d224e33`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_slot_model<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<isize, crate::native::support::CallError> {
    unsafe { Self::setup_slot_model_565d224e33::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::CharacterUtility {
  /// Readable binding for `instance_9af6a753dd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_9af6a753dd::<P>(context) }
  }
}
impl crate::native::client::graphics::scene::Demihuman {
  /// Readable binding for `ctor_e55bf0928d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::graphics::scene::Demihuman, crate::native::support::CallError>
  {
    unsafe { Self::ctor_e55bf0928d::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::scene::Demihuman {
  /// Readable binding for `setup_from_data_7cf5f27aad`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn setup_from_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::setup_from_data_7cf5f27aad::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::DrawObject {
  /// Readable binding for `compute_axis_aligned_bounds_fd902fa2e7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn compute_axis_aligned_bounds<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::AxisAlignedBounds
  ) -> core::result::Result<*mut crate::native::common::math::AxisAlignedBounds, crate::native::support::CallError> {
    unsafe { Self::compute_axis_aligned_bounds_fd902fa2e7::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::DrawObject {
  /// Readable binding for `compute_oriented_bounds_472be4f223`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn compute_oriented_bounds<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::OrientedBounds
  ) -> core::result::Result<*mut crate::native::common::math::OrientedBounds, crate::native::support::CallError> {
    unsafe { Self::compute_oriented_bounds_472be4f223::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::scene::DrawObject {
  /// Readable binding for `compute_sphere_bounds_1c62793ffc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn compute_sphere_bounds<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::math::SphereBounds
  ) -> core::result::Result<*mut crate::native::common::math::SphereBounds, crate::native::support::CallError> {
    unsafe { Self::compute_sphere_bounds_1c62793ffc::<P>(receiver, context, arg0) }
  }
}
