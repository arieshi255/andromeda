// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::graphics::physics::CollisionSphere {
  /// Readable binding for `ctor_d0b87251d8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::graphics::physics::CollisionSphere,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_d0b87251d8::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::physics::CollisionThreePointPlane {
  /// Readable binding for `ctor_14d878abd8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::graphics::physics::CollisionThreePointPlane,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_14d878abd8::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::physics::ConstraintAttract {
  /// Readable binding for `ctor_d3a033d168`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::graphics::physics::ConstraintAttract,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_d3a033d168::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::physics::ConstraintBase {
  /// Readable binding for `dtor_35b17aa5f4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::graphics::physics::ConstraintBase,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_35b17aa5f4::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::physics::ConstraintBase {
  /// Readable binding for `reset_skeleton_f03c668784`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_skeleton<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_skeleton_f03c668784::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::physics::ConstraintBase {
  /// Readable binding for `set_skeleton_f08b9a0454`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_skeleton<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::render::Skeleton
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::set_skeleton_f08b9a0454::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::physics::ConstraintPin {
  /// Readable binding for `ctor_af8fbf4813`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::graphics::physics::ConstraintPin,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_af8fbf4813::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::physics::ConstraintSpring {
  /// Readable binding for `ctor_c0bdedee29`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::graphics::physics::ConstraintSpring,
    crate::native::support::CallError
  > {
    unsafe { Self::ctor_c0bdedee29::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::post_effect::PostEffectColorFilterDarkBlend {
  /// Readable binding for `update_lut_c36c0f1cce`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_lut<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_lut_c36c0f1cce::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::post_effect::PostEffectManager {
  /// Readable binding for `instance_f35531e0bd`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_f35531e0bd::<P>(context) }
  }
}
impl crate::native::client::graphics::post_effect::PostEffectPart {
  /// Readable binding for `draw_fbf300b8dc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn draw<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::draw_fbf300b8dc::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::post_effect::PostEffectPart {
  /// Readable binding for `is_valid_23889f21cc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_valid<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_valid_23889f21cc::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::post_effect::PostEffectPart {
  /// Readable binding for `resolve_46ada289c6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn resolve<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::resolve_46ada289c6::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::post_effect::PostEffectResources {
  /// Readable binding for `instance_4132fa1138`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_4132fa1138::<P>(context) }
  }
}
impl crate::native::client::graphics::primitive::Release {
  /// Readable binding for `instance_d2d11561fa`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_d2d11561fa::<P>(context) }
  }
}
impl crate::native::client::graphics::ReferencedClassBase {
  /// Readable binding for `cleanup_de3f0502f5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn cleanup<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::cleanup_de3f0502f5::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::ReferencedClassBase {
  /// Readable binding for `dec_ref_92529a1195`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dec_ref<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::dec_ref_92529a1195::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::ReferencedClassBase {
  /// Readable binding for `dtor_3274c71b11`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::graphics::ReferencedClassBase, crate::native::support::CallError>
  {
    unsafe { Self::dtor_3274c71b11::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::ReferencedClassBase {
  /// Readable binding for `inc_ref_024ac1d59f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn inc_ref<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::inc_ref_024ac1d59f::<P>(receiver, context) }
  }
}
impl crate::native::client::graphics::render::GraphicsConfig {
  /// Readable binding for `instance_68ca36df76`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_68ca36df76::<P>(context) }
  }
}
impl crate::native::client::graphics::render::Model {
  /// Readable binding for `model_draw_init_5c3e82f208`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn model_draw_init<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::resource::handle::ModelResourceHandle,
    arg1: *mut crate::native::client::graphics::render::model_renderer_members::Callback,
    arg2: *mut crate::native::client::graphics::render::model_renderer_members::Callback
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::model_draw_init_5c3e82f208::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::graphics::render::ModelRenderer {
  /// Readable binding for `on_render_material_2913f06f02`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn on_render_material<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams2,
    arg1: *mut crate::native::client::graphics::render::Material,
    arg2: u32
  ) -> core::result::Result<*mut u16, crate::native::support::CallError> {
    unsafe { Self::on_render_material_2913f06f02::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::graphics::render::OffscreenRenderingManager {
  /// Readable binding for `instance_8308708c87`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_8308708c87::<P>(context) }
  }
}
impl crate::native::client::graphics::render::RenderTargetManager {
  /// Readable binding for `get_chara_view_texture_2154bbbb47`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_chara_view_texture<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<*mut crate::native::client::graphics::kernel::Texture, crate::native::support::CallError>
  {
    unsafe { Self::get_chara_view_texture_2154bbbb47::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::render::RenderTargetManager {
  /// Readable binding for `instance_3406fd02f1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_3406fd02f1::<P>(context) }
  }
}
impl crate::native::client::graphics::render::Skeleton {
  /// Readable binding for `finish_animation_97e5954a02`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn finish_animation<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::finish_animation_97e5954a02::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::render::Skeleton {
  /// Readable binding for `sorted_skeleton_count_7c05c0505f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn sorted_skeleton_count<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::sorted_skeleton_count_7c05c0505f::<P>(context) }
  }
}
impl crate::native::client::graphics::render::Skeleton {
  /// Readable binding for `sorted_skeletons_2c384023bb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn sorted_skeletons<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::sorted_skeletons_2c384023bb::<P>(context) }
  }
}
impl crate::native::client::graphics::render::Skeleton {
  /// Readable binding for `update_animations_6a3f77a9ee`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update_animations<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::render::Skeleton,
    arg1: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_animations_6a3f77a9ee::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::graphics::render::SkeletonHelper {
  /// Readable binding for `sync_model_space_poses_66bd2545de`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn sync_model_space_poses<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::render::Skeleton
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::sync_model_space_poses_66bd2545de::<P>(context, arg0) }
  }
}
impl crate::native::client::graphics::render::SkeletonUpdater {
  /// Readable binding for `append_skeleton_61986d9804`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn append_skeleton<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::graphics::render::Skeleton
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::append_skeleton_61986d9804::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::graphics::render::SkeletonUpdater {
  /// Readable binding for `instance_b8ce227b1a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_b8ce227b1a::<P>(context) }
  }
}
