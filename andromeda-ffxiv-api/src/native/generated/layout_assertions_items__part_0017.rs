use core::mem::{align_of, size_of};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::post_effect::post_effect_manager_members::PostEffectManagerVirtualTable>(
    ) == 8
  );
  assert!(
    align_of::<crate::native::client::graphics::post_effect::post_effect_manager_members::PostEffectManagerVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::post_effect_manager_members::PostEffectManagerVirtualTable,
      dtor
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::post_effect::post_effect_part_members::PostEffectPartVirtualTable>() ==
      48
  );
  assert!(
    align_of::<crate::native::client::graphics::post_effect::post_effect_part_members::PostEffectPartVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::post_effect_part_members::PostEffectPartVirtualTable,
      resolve
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::post_effect_part_members::PostEffectPartVirtualTable,
      is_valid
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::post_effect::post_effect_part_members::PostEffectPartVirtualTable,
      draw
    ) == 40
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::primitive::Context>() == 112);
  assert!(align_of::<crate::native::client::graphics::primitive::Context>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::primitive::Release>() == 88);
  assert!(align_of::<crate::native::client::graphics::primitive::Release>() == 4);
  assert!(crate::native::client::graphics::primitive::Release::_SERVERS_OFFSET == 8);
  assert!(crate::native::client::graphics::primitive::Release::CONTEXT_COUNT_OFFSET == 24);
  assert!(crate::native::client::graphics::primitive::Release::NEXT_CONTEXT_OFFSET == 28);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::primitive::Server>() == 200);
  assert!(align_of::<crate::native::client::graphics::primitive::Server>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::primitive::Server, contexts) == 184);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::referenced_class_base_members::ReferencedClassBaseVirtualTable>() == 32
  );
  assert!(
    align_of::<crate::native::client::graphics::referenced_class_base_members::ReferencedClassBaseVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::referenced_class_base_members::ReferencedClassBaseVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::referenced_class_base_members::ReferencedClassBaseVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::referenced_class_base_members::ReferencedClassBaseVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::referenced_class_base_members::ReferencedClassBaseVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::BaseRenderer>() == 8);
  assert!(align_of::<crate::native::client::graphics::render::BaseRenderer>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::Camera>() == 656);
  assert!(align_of::<crate::native::client::graphics::render::Camera>() == 8);
  assert!(crate::native::client::graphics::render::Camera::REFERENCED_CLASS_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::Camera::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::Camera::VIEW_MATRIX_OFFSET == 16);
  assert!(crate::native::client::graphics::render::Camera::PROJECTION_MATRIX2_OFFSET == 80);
  assert!(crate::native::client::graphics::render::Camera::ORIGIN_OFFSET == 144);
  assert!(crate::native::client::graphics::render::Camera::PROJECTION_MATRIX_OFFSET == 416);
  assert!(crate::native::client::graphics::render::Camera::FO_V_OFFSET == 488);
  assert!(crate::native::client::graphics::render::Camera::FO_V_2_OFFSET == 492);
  assert!(crate::native::client::graphics::render::Camera::ASPECT_RATIO_OFFSET == 496);
  assert!(crate::native::client::graphics::render::Camera::NEAR_PLANE_OFFSET == 500);
  assert!(crate::native::client::graphics::render::Camera::FAR_PLANE_OFFSET == 504);
  assert!(crate::native::client::graphics::render::Camera::ORTHO_HEIGHT_OFFSET == 508);
  assert!(crate::native::client::graphics::render::Camera::IS_ORTHO_OFFSET == 512);
  assert!(crate::native::client::graphics::render::Camera::STANDARD_Z_OFFSET == 515);
  assert!(crate::native::client::graphics::render::Camera::FINITE_FAR_PLANE_OFFSET == 516);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::CloudRenderer>() == 1152);
  assert!(align_of::<crate::native::client::graphics::render::CloudRenderer>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::CloudRenderer, base_renderer) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::CloudRenderer, shadow_camera) == 272);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::Decal>() == 112);
  assert!(align_of::<crate::native::client::graphics::render::Decal>() == 8);
  assert!(crate::native::client::graphics::render::Decal::REFERENCED_CLASS_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::Decal::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::Decal::TRANSFORM_OFFSET == 24);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::DecalRenderer>() == 560);
  assert!(align_of::<crate::native::client::graphics::render::DecalRenderer>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::DecalRenderer, base_renderer) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::DecalRenderer, decal_jobs) == 328);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::DecalRenderer, decals) == 520);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::FigureRenderer>() == 104);
  assert!(align_of::<crate::native::client::graphics::render::FigureRenderer>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::FigureRenderer, base_renderer) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::Footprint>() == 64);
  assert!(align_of::<crate::native::client::graphics::render::Footprint>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::Footprint, footprint_renderer) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::GraphicsConfig>() == 216);
  assert!(align_of::<crate::native::client::graphics::render::GraphicsConfig>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, update_flags) == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, gamma) == 12);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, lod_type) == 16);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, shadow_lod) == 18);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, shadow_bg_lod) == 19);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      occlusion_culling
    ) == 20
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, chara_wetness) == 21);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, chara_outline) == 22);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      parallax_occlusion
    ) == 23
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, tessellation) == 24);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, reflection_type) == 32);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      glare_representation
    ) == 33
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, grass_quality) == 34);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, ssao) == 35);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, glare) == 36);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, glare_strong) == 37);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, depth_of_field) == 38);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, radial_blur) == 40);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, vignetting) == 41);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, anti_aliasing) == 44);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      texture_filter_quality
    ) == 48
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      texture_anisotropic_quality
    ) == 49
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      translucent_quality
    ) == 51
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      shadow_visibility_type_flags
    ) == 52
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      shadow_soft_shadow_type
    ) == 53
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      shadow_texture_size_type
    ) == 54
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      shadow_cascade_count_type
    ) == 55
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      target_circle_type
    ) == 57
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      target_line_type
    ) == 58
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, link_line_type) == 59);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, chara_light) == 64);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      shadow_light_valid_type
    ) == 65
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      dynamic_rezo_enable
    ) == 68
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      dynamic_rezo_enable_cut_scene
    ) == 70
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      dynamic_rezo_threshold
    ) == 73
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      graphics_rezo_scale
    ) == 76
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      graphics_rezo_upscale_type
    ) == 84
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      grass_enable_dynamic_interference
    ) == 86
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      housing_ssao_enable
    ) == 101
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      portrait_preview
    ) == 102
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, portrait_mode) == 103);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, is_indoor) == 106);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      jitter_multiplier
    ) == 120
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::GraphicsConfig,
      pending_event_flags
    ) == 128
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GraphicsConfig, event_flags) == 136);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::GrassRenderer>() == 31264);
  assert!(align_of::<crate::native::client::graphics::render::GrassRenderer>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::GrassRenderer, base_renderer) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::Light>() == 304);
  assert!(align_of::<crate::native::client::graphics::render::Light>() == 8);
  assert!(crate::native::client::graphics::render::Light::REFERENCED_CLASS_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::Light::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::Light::LIGHT_FLAGS_OFFSET == 24);
  assert!(crate::native::client::graphics::render::Light::LIGHT_SHAPE_OFFSET == 28);
  assert!(crate::native::client::graphics::render::Light::TRANSFORM_OFFSET == 32);
  assert!(crate::native::client::graphics::render::Light::COLOR_INTENSITY_OFFSET == 40);
  assert!(crate::native::client::graphics::render::Light::MAX_RANGE_OFFSET == 64);
  assert!(crate::native::client::graphics::render::Light::SHADOW_PLANE_NEAR_OFFSET == 96);
  assert!(crate::native::client::graphics::render::Light::SHADOW_PLANE_FAR_OFFSET == 100);
  assert!(crate::native::client::graphics::render::Light::FALLOFF_TYPE_OFFSET == 104);
  assert!(crate::native::client::graphics::render::Light::FLAT_LIGHT_SKEW_ANGLE_DEGREES_OFFSET == 112);
  assert!(crate::native::client::graphics::render::Light::FALLOFF_FACTOR_OFFSET == 128);
  assert!(crate::native::client::graphics::render::Light::SPOT_LIGHT_ANGLE_DEGREES_OFFSET == 132);
  assert!(crate::native::client::graphics::render::Light::ANGULAR_FALLOFF_DEGREES_OFFSET == 136);
  assert!(crate::native::client::graphics::render::Light::RANGE_OFFSET == 140);
  assert!(crate::native::client::graphics::render::Light::CHARACTER_SHADOW_RANGE_OFFSET == 144);
  assert!(crate::native::client::graphics::render::Light::CULLING_BOUNDS_OFFSET == 160);
  assert!(crate::native::client::graphics::render::Light::RANGE_BOUNDS_OFFSET == 192);
  assert!(crate::native::client::graphics::render::Light::ENABLE_SSAO_MAYBE_OFFSET == 224);
  assert!(crate::native::client::graphics::render::Light::SHADOW_BIAS_MAYBE_OFFSET == 232);
  assert!(crate::native::client::graphics::render::Light::SHADOW_DEPTH_NEAR_OFFSET == 236);
  assert!(crate::native::client::graphics::render::Light::SHADOW_DEPTH_FAR_OFFSET == 240);
  assert!(crate::native::client::graphics::render::Light::SHADOW_START_DIST_OFFSET == 244);
  assert!(crate::native::client::graphics::render::Light::SHADOW_END_DIST_OFFSET == 248);
  assert!(crate::native::client::graphics::render::Light::LIGHT_FADE_OFFSET == 256);
  assert!(crate::native::client::graphics::render::Light::LIGHT_FADE_LENGTH_OFFSET == 260);
  assert!(crate::native::client::graphics::render::Light::LIGHT_SELECT_OFFSET == 272);
  assert!(crate::native::client::graphics::render::Light::PROJECTED_TEXTURE_OFFSET == 288);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::LightShaftRenderer>() == 224);
  assert!(align_of::<crate::native::client::graphics::render::LightShaftRenderer>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::LightShaftRenderer,
      base_renderer
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::Material>() == 88);
  assert!(align_of::<crate::native::client::graphics::render::Material>() == 8);
  assert!(crate::native::client::graphics::render::Material::REFERENCED_CLASS_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::Material::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::Material::MATERIAL_RESOURCE_HANDLE_OFFSET == 16);
  assert!(crate::native::client::graphics::render::Material::SHADER_FLAGS_OFFSET == 24);
  assert!(crate::native::client::graphics::render::Material::SHADER_KEY_VALUES_OFFSET == 32);
  assert!(crate::native::client::graphics::render::Material::MATERIAL_PARAMETER_C_BUFFER_OFFSET == 40);
  assert!(crate::native::client::graphics::render::Material::TEXTURES_OFFSET == 72);
  assert!(crate::native::client::graphics::render::Material::TEXTURE_COUNT_OFFSET == 80);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::Model>() == 384);
  assert!(align_of::<crate::native::client::graphics::render::Model>() == 8);
  assert!(crate::native::client::graphics::render::Model::REFERENCED_CLASS_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::Model::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::Model::PREVIOUS_OFFSET == 24);
  assert!(crate::native::client::graphics::render::Model::NEXT_OFFSET == 32);
  assert!(crate::native::client::graphics::render::Model::MODEL_RESOURCE_HANDLE_OFFSET == 48);
  assert!(crate::native::client::graphics::render::Model::SKELETON_OFFSET == 64);
  assert!(crate::native::client::graphics::render::Model::RENDER_MODEL_CALLBACK_OFFSET == 72);
  assert!(crate::native::client::graphics::render::Model::RENDER_MATERIAL_CALLBACK_OFFSET == 80);
  assert!(crate::native::client::graphics::render::Model::BONE_LIST_OFFSET == 88);
  assert!(crate::native::client::graphics::render::Model::BONE_COUNT_OFFSET == 96);
  assert!(crate::native::client::graphics::render::Model::MATERIALS_OFFSET == 152);
  assert!(crate::native::client::graphics::render::Model::MATERIAL_COUNT_OFFSET == 160);
  assert!(crate::native::client::graphics::render::Model::ENABLED_ATTRIBUTE_INDEX_MASK_OFFSET == 172);
  assert!(crate::native::client::graphics::render::Model::ENABLED_SHAPE_KEY_INDEX_MASK_OFFSET == 200);
  assert!(crate::native::client::graphics::render::Model::SLOT_INDEX_OFFSET == 280);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::ModelRenderer>() == 1096);
  assert!(align_of::<crate::native::client::graphics::render::ModelRenderer>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::ModelRenderer, base_renderer) == 0);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::ModelRenderer,
      _constant_sampler_ids
    ) == 8
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::ModelRenderer, _scene_keys) == 104);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::ModelRenderer, _sub_view_keys) == 424);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::ModelRenderer,
      character_selection_model_vs
    ) == 504
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::ModelRenderer,
      character_selection_model_ps
    ) == 512
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::ModelRenderer, dither_texture) == 520);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::ModelRenderer,
      iris_shader_package
    ) == 528
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::ModelRenderer,
      character_glass_shader_package
    ) == 536
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::ModelRenderer,
      character_transparency_shader_package
    ) == 544
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::ModelRenderer,
      character_tattoo_shader_package
    ) == 552
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::ModelRenderer,
      character_occlusion_shader_package
    ) == 560
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::ModelRenderer,
      skining_connection_vertex_cs
    ) == 848
  );
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::ModelRenderer, job_system) == 904);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::OffscreenRenderingManager>() == 400);
  assert!(align_of::<crate::native::client::graphics::render::OffscreenRenderingManager>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::OffscreenRenderingManager,
      _cameras
    ) == 200
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::OffscreenRenderingManager,
      _background_textures
    ) == 264
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::OffscreenRenderingManager,
      primitive_vs_handle
    ) == 328
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::OffscreenRenderingManager,
      primitive_ps_handle
    ) == 336
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::OffscreenRenderingManager,
      primitive_vs_package
    ) == 344
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::OffscreenRenderingManager,
      primitive_ps_package
    ) == 352
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::PartialSkeleton>() == 560);
  assert!(align_of::<crate::native::client::graphics::render::PartialSkeleton>() == 8);
  assert!(crate::native::client::graphics::render::PartialSkeleton::I_ANIMATION_CONTROLLER_LISTENER_OFFSET == 0);
  assert!(crate::native::client::graphics::render::PartialSkeleton::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::PartialSkeleton::_JOBS_OFFSET == 32);
  assert!(crate::native::client::graphics::render::PartialSkeleton::CONNECTED_PARENT_BONE_INDEX_OFFSET == 288);
  assert!(crate::native::client::graphics::render::PartialSkeleton::CONNECTED_BONE_INDEX_OFFSET == 290);
  assert!(crate::native::client::graphics::render::PartialSkeleton::_HAVOK_ANIMATED_SKELETONS_OFFSET == 312);
  assert!(crate::native::client::graphics::render::PartialSkeleton::_HAVOK_POSES_OFFSET == 328);
  assert!(crate::native::client::graphics::render::PartialSkeleton::SKELETON_OFFSET == 360);
  assert!(crate::native::client::graphics::render::PartialSkeleton::SKELETON_PARAM_RESOURCE_HANDLE_OFFSET == 392);
  assert!(crate::native::client::graphics::render::PartialSkeleton::SKELETON_PARAMETER_RESOURCE_HANDLE_OFFSET == 392);
  assert!(crate::native::client::graphics::render::PartialSkeleton::SKELETON_RESOURCE_HANDLE_OFFSET == 400);
  assert!(crate::native::client::graphics::render::PartialSkeleton::ANIMATION_CONTROLLERS_OFFSET == 408);
  assert!(crate::native::client::graphics::render::PartialSkeleton::ANIMATION_CONTROLLERS_EASING_OUT_OFFSET == 424);
  assert!(crate::native::client::graphics::render::PartialSkeleton::ANIMATION_CONTROLLERS_EASED_OUT_OFFSET == 440);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::PostBoneDeformerBaseUpdater>() == 32848);
  assert!(align_of::<crate::native::client::graphics::render::PostBoneDeformerBaseUpdater>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::Raindrop>() == 64);
  assert!(align_of::<crate::native::client::graphics::render::Raindrop>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::Raindrop, raindrop_renderer) == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::RenderTargetManager>() == 1856);
  assert!(align_of::<crate::native::client::graphics::render::RenderTargetManager>() == 8);
  assert!(crate::native::client::graphics::render::RenderTargetManager::NOTIFIER_OFFSET == 0);
  assert!(crate::native::client::graphics::render::RenderTargetManager::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::RenderTargetManager::_G_BUFFERS_OFFSET == 32);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK48_OFFSET == 72);
  assert!(crate::native::client::graphics::render::RenderTargetManager::SHADOW_OFFSET == 80);
  assert!(crate::native::client::graphics::render::RenderTargetManager::LIGHT_DIFFUSE_OFFSET == 88);
  assert!(crate::native::client::graphics::render::RenderTargetManager::LIGHT_SPECULAR_OFFSET == 96);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK68_OFFSET == 104);
  assert!(crate::native::client::graphics::render::RenderTargetManager::DEPTH_STENCIL_OFFSET == 112);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK78_OFFSET == 120);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK80_OFFSET == 128);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK88_OFFSET == 136);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK90_OFFSET == 144);
  assert!(crate::native::client::graphics::render::RenderTargetManager::_SEMITRANSPARENT_G_BUFFERS_OFFSET == 152);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK_C0_OFFSET == 192);
  assert!(crate::native::client::graphics::render::RenderTargetManager::SEMITRANSPARENT_SHADOW_OFFSET == 200);
  assert!(crate::native::client::graphics::render::RenderTargetManager::SEMITRANSPARENT_LIGHT_DIFFUSE_OFFSET == 208);
  assert!(crate::native::client::graphics::render::RenderTargetManager::SEMITRANSPARENT_LIGHT_SPECULAR_OFFSET == 216);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK_E0_OFFSET == 224);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK_E8_OFFSET == 232);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK_F0_OFFSET == 240);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK_F8_OFFSET == 248);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK100_OFFSET == 256);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK108_OFFSET == 264);
  assert!(crate::native::client::graphics::render::RenderTargetManager::VIEW_POSITION_OFFSET == 272);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK118_OFFSET == 280);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK120_OFFSET == 288);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK128_OFFSET == 296);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK130_OFFSET == 304);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK138_OFFSET == 312);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK140_OFFSET == 320);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK148_OFFSET == 328);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK150_OFFSET == 336);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK158_OFFSET == 344);
  assert!(crate::native::client::graphics::render::RenderTargetManager::_UNK160_OFFSET == 352);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK180_OFFSET == 384);
  assert!(crate::native::client::graphics::render::RenderTargetManager::_UNK188_OFFSET == 392);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK228_OFFSET == 552);
  assert!(crate::native::client::graphics::render::RenderTargetManager::_UNK230_OFFSET == 560);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK250_OFFSET == 592);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK258_OFFSET == 600);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK260_OFFSET == 608);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK268_OFFSET == 616);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK270_OFFSET == 624);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK278_OFFSET == 632);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK280_OFFSET == 640);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK288_OFFSET == 648);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK290_OFFSET == 656);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK298_OFFSET == 664);
  assert!(crate::native::client::graphics::render::RenderTargetManager::_UNK2A0_OFFSET == 672);
  assert!(crate::native::client::graphics::render::RenderTargetManager::_UNK2B8_OFFSET == 696);
  assert!(crate::native::client::graphics::render::RenderTargetManager::_CHARA_VIEW_TEXTURES_OFFSET == 712);
  assert!(crate::native::client::graphics::render::RenderTargetManager::_CHARA_VIEW_G_BUFFERS_OFFSET == 776);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK330_OFFSET == 816);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK338_OFFSET == 824);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK340_OFFSET == 832);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK348_OFFSET == 840);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK350_OFFSET == 848);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK358_OFFSET == 856);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK360_OFFSET == 864);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK368_OFFSET == 872);
  assert!(crate::native::client::graphics::render::RenderTargetManager::TONE_ADJUST_SOURCE_OFFSET == 880);
  assert!(
    crate::native::client::graphics::render::RenderTargetManager::_CHARA_VIEW_SEMITRANSPARENT_G_BUFFERS_OFFSET == 888
  );
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK3A0_OFFSET == 928);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK3A8_OFFSET == 936);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK3B0_OFFSET == 944);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK3B8_OFFSET == 952);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK3C0_OFFSET == 960);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK3C8_OFFSET == 968);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK3D0_OFFSET == 976);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK3D8_OFFSET == 984);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK3E0_OFFSET == 992);
  assert!(crate::native::client::graphics::render::RenderTargetManager::_UNK3E8_OFFSET == 1000);
  assert!(crate::native::client::graphics::render::RenderTargetManager::_UNK3F8_OFFSET == 1016);
  assert!(crate::native::client::graphics::render::RenderTargetManager::_UNK408_OFFSET == 1032);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK420_OFFSET == 1056);
  assert!(crate::native::client::graphics::render::RenderTargetManager::RESOLUTION_WIDTH_OFFSET == 1064);
  assert!(crate::native::client::graphics::render::RenderTargetManager::RESOLUTION_HEIGHT_OFFSET == 1068);
  assert!(crate::native::client::graphics::render::RenderTargetManager::SHADOW_MAP_WIDTH_OFFSET == 1072);
  assert!(crate::native::client::graphics::render::RenderTargetManager::SHADOW_MAP_HEIGHT_OFFSET == 1076);
  assert!(crate::native::client::graphics::render::RenderTargetManager::NEAR_SHADOW_MAP_WIDTH_OFFSET == 1080);
  assert!(crate::native::client::graphics::render::RenderTargetManager::NEAR_SHADOW_MAP_HEIGHT_OFFSET == 1084);
  assert!(crate::native::client::graphics::render::RenderTargetManager::FAR_SHADOW_MAP_WIDTH_OFFSET == 1088);
  assert!(crate::native::client::graphics::render::RenderTargetManager::FAR_SHADOW_MAP_HEIGHT_OFFSET == 1092);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK_BOOL_1_OFFSET == 1096);
  assert!(crate::native::client::graphics::render::RenderTargetManager::DEPTH_OF_FIELD_SOURCE_INDEX_OFFSET == 1118);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK4A8_OFFSET == 1192);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK4B0_OFFSET == 1200);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK4C0_OFFSET == 1216);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK4C8_OFFSET == 1224);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK4D0_OFFSET == 1232);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK4D8_OFFSET == 1240);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK4E0_OFFSET == 1248);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK4E8_OFFSET == 1256);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK528_OFFSET == 1320);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK530_OFFSET == 1328);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK540_OFFSET == 1344);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK548_OFFSET == 1352);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK550_OFFSET == 1360);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK558_OFFSET == 1368);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK560_OFFSET == 1376);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK568_OFFSET == 1384);
  assert!(crate::native::client::graphics::render::RenderTargetManager::SWAP_CHAIN_BACK_BUFFER_OFFSET == 1392);
  assert!(crate::native::client::graphics::render::RenderTargetManager::SWAP_CHAIN_DEPTH_STENCIL_OFFSET == 1400);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK580_OFFSET == 1408);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK588_OFFSET == 1416);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK590_OFFSET == 1424);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK598_OFFSET == 1432);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK5A0_OFFSET == 1440);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK5A8_OFFSET == 1448);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK5B0_OFFSET == 1456);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK5B8_OFFSET == 1464);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK5C0_OFFSET == 1472);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK5C8_OFFSET == 1480);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK5D0_OFFSET == 1488);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK5D8_OFFSET == 1496);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK5E0_OFFSET == 1504);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK5E8_OFFSET == 1512);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK5F0_OFFSET == 1520);
  assert!(crate::native::client::graphics::render::RenderTargetManager::DEPTH_HISTORY0_OFFSET == 1528);
  assert!(crate::native::client::graphics::render::RenderTargetManager::DEPTH_HISTORY1_OFFSET == 1536);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK608_OFFSET == 1544);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK610_OFFSET == 1552);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK618_OFFSET == 1560);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK620_OFFSET == 1568);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK628_OFFSET == 1576);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK630_OFFSET == 1584);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK638_OFFSET == 1592);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK640_OFFSET == 1600);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK648_OFFSET == 1608);
  assert!(crate::native::client::graphics::render::RenderTargetManager::VELOCITY_OFFSET == 1616);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK658_OFFSET == 1624);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK660_OFFSET == 1632);
  assert!(crate::native::client::graphics::render::RenderTargetManager::DEPTH_OF_FIELD_SOURCE0_OFFSET == 1640);
  assert!(crate::native::client::graphics::render::RenderTargetManager::DEPTH_OF_FIELD_SOURCE1_OFFSET == 1648);
  assert!(crate::native::client::graphics::render::RenderTargetManager::DEPTH_OF_FIELD_COC_LUT_OFFSET == 1656);
  assert!(crate::native::client::graphics::render::RenderTargetManager::DEPTH_OF_FIELD_EFFECT_MASK_OFFSET == 1664);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK688_OFFSET == 1672);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK690_OFFSET == 1680);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK698_OFFSET == 1688);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK6A0_OFFSET == 1696);
  assert!(crate::native::client::graphics::render::RenderTargetManager::UNK6A8_OFFSET == 1704);
  assert!(crate::native::client::graphics::render::RenderTargetManager::FRAMETIME_AVERAGE_OFFSET == 1808);
  assert!(crate::native::client::graphics::render::RenderTargetManager::GRAPHICS_REZO_SCALE_OFFSET == 1824);
  assert!(crate::native::client::graphics::render::RenderTargetManager::GRAPHICS_REZO_SCALE_Y_OFFSET == 1828);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::ShaderManager>() == 496);
  assert!(align_of::<crate::native::client::graphics::render::ShaderManager>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::ShaderManager,
      _shader_package_resource_handles
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::ShaderManager,
      copy_env_location_shader_code_resource_handle
    ) == 488
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::ShadowCamera>() == 688);
  assert!(align_of::<crate::native::client::graphics::render::ShadowCamera>() == 8);
  assert!(crate::native::client::graphics::render::ShadowCamera::CAMERA_OFFSET == 0);
  assert!(crate::native::client::graphics::render::ShadowCamera::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::ShadowMaskRenderer>() == 424);
  assert!(align_of::<crate::native::client::graphics::render::ShadowMaskRenderer>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::ShadowMaskRenderer,
      base_renderer
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::Skeleton>() == 256);
  assert!(align_of::<crate::native::client::graphics::render::Skeleton>() == 8);
  assert!(crate::native::client::graphics::render::Skeleton::REFERENCED_CLASS_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::Skeleton::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::Skeleton::LINKED_LIST_PREVIOUS_OFFSET == 16);
  assert!(crate::native::client::graphics::render::Skeleton::LINKED_LIST_NEXT_OFFSET == 24);
  assert!(crate::native::client::graphics::render::Skeleton::TRANSFORM_OFFSET == 32);
  assert!(crate::native::client::graphics::render::Skeleton::PARTIAL_SKELETON_COUNT_OFFSET == 80);
  assert!(crate::native::client::graphics::render::Skeleton::SKELETON_RESOURCE_HANDLES_OFFSET == 88);
  assert!(crate::native::client::graphics::render::Skeleton::ANIMATION_RESOURCE_HANDLES_OFFSET == 96);
  assert!(crate::native::client::graphics::render::Skeleton::PARTIAL_SKELETONS_OFFSET == 104);
  assert!(crate::native::client::graphics::render::Skeleton::ATTACH_BONES_OFFSET == 136);
  assert!(crate::native::client::graphics::render::Skeleton::ATTACH_BONE_MASKS_OFFSET == 152);
  assert!(crate::native::client::graphics::render::Skeleton::ATTACH_BONE_COUNT_OFFSET == 160);
  assert!(crate::native::client::graphics::render::Skeleton::OWNER_OFFSET == 184);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::SkeletonHelper>() == 1);
  assert!(align_of::<crate::native::client::graphics::render::SkeletonHelper>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::SkeletonUpdater>() == 256);
  assert!(align_of::<crate::native::client::graphics::render::SkeletonUpdater>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::SkeletonUpdater, lock) == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::SkeletonUpdater, updater_jobs) == 48);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::SkeletonUpdater, delta_time) == 240);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::SkeletonUpdater, sample_jobs) == 248);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::StarRenderer>() == 208);
  assert!(align_of::<crate::native::client::graphics::render::StarRenderer>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::StarRenderer, base_renderer) == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::SubView>() == 24);
  assert!(align_of::<crate::native::client::graphics::render::SubView>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::SubView, flags) == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::SubView, unk) == 12);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::SubView, camera) == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::TerrainPlate>() == 80);
  assert!(align_of::<crate::native::client::graphics::render::TerrainPlate>() == 8);
  assert!(crate::native::client::graphics::render::TerrainPlate::REFERENCED_CLASS_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::TerrainPlate::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::TerrainPlate::UNK10_OFFSET == 16);
  assert!(crate::native::client::graphics::render::TerrainPlate::GRID_COORDINATES_OFFSET == 24);
  assert!(crate::native::client::graphics::render::TerrainPlate::BOUNDS_CENTER_OFFSET == 32);
  assert!(crate::native::client::graphics::render::TerrainPlate::MODEL_RESOURCE_HANDLE_OFFSET == 48);
  assert!(crate::native::client::graphics::render::TerrainPlate::TILE_WIDTH_OFFSET == 56);
  assert!(crate::native::client::graphics::render::TerrainPlate::LINEAR_GRID_INDEX_OFFSET == 58);
  assert!(crate::native::client::graphics::render::TerrainPlate::MODEL_THING_BUFFER_PTR_OFFSET == 64);
  assert!(crate::native::client::graphics::render::TerrainPlate::MODEL_THING_BUFFER_LENGTH_OFFSET == 72);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::TerrainRenderer>() == 17440);
  assert!(align_of::<crate::native::client::graphics::render::TerrainRenderer>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::TerrainRenderer, base_renderer) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::TerrainRenderer, wireframe) == 17329);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::VerticalFogPlate>() == 48);
  assert!(align_of::<crate::native::client::graphics::render::VerticalFogPlate>() == 8);
  assert!(crate::native::client::graphics::render::VerticalFogPlate::REFERENCED_CLASS_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::VerticalFogPlate::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::VerticalFogPlate::UNK10_OFFSET == 16);
  assert!(crate::native::client::graphics::render::VerticalFogPlate::TILE_WIDTH_OFFSET == 24);
  assert!(crate::native::client::graphics::render::VerticalFogPlate::GRID_COORDINATES_OFFSET == 26);
  assert!(crate::native::client::graphics::render::VerticalFogPlate::MODEL_RESOURCE_HANDLE_OFFSET == 32);
  assert!(crate::native::client::graphics::render::VerticalFogPlate::CONSTANT_BUFFER_OFFSET == 40);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::VerticalFogPlateConstants>() == 16);
  assert!(align_of::<crate::native::client::graphics::render::VerticalFogPlateConstants>() == 4);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::VerticalFogPlateConstants,
      translation
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::VerticalFogRenderer>() == 344);
  assert!(align_of::<crate::native::client::graphics::render::VerticalFogRenderer>() == 1);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::VerticalFogRenderer,
      base_renderer
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::View>() == 400);
  assert!(align_of::<crate::native::client::graphics::render::View>() == 4);
  assert!(crate::native::client::graphics::render::View::FLAGS_OFFSET == 8);
  assert!(crate::native::client::graphics::render::View::UNK_OFFSET == 12);
  assert!(crate::native::client::graphics::render::View::_SUB_VIEWS_OFFSET == 16);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::WaterPlate>() == 64);
  assert!(align_of::<crate::native::client::graphics::render::WaterPlate>() == 8);
  assert!(crate::native::client::graphics::render::WaterPlate::REFERENCED_CLASS_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::WaterPlate::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::render::WaterPlate::UNK10_OFFSET == 16);
  assert!(crate::native::client::graphics::render::WaterPlate::TILE_WIDTH_OFFSET == 24);
  assert!(crate::native::client::graphics::render::WaterPlate::GRID_COORDINATES_OFFSET == 26);
  assert!(crate::native::client::graphics::render::WaterPlate::UNK20_OFFSET == 32);
  assert!(crate::native::client::graphics::render::WaterPlate::MODEL_RESOURCE_HANDLE_OFFSET == 40);
  assert!(crate::native::client::graphics::render::WaterPlate::CONSTANT_BUFFER_OFFSET == 48);
  assert!(crate::native::client::graphics::render::WaterPlate::UNK38_OFFSET == 56);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::WaterPlateConstants>() == 64);
  assert!(align_of::<crate::native::client::graphics::render::WaterPlateConstants>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::WaterRenderer>() == 1408);
  assert!(align_of::<crate::native::client::graphics::render::WaterRenderer>() == 1);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::WaterRenderer, base_renderer) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::WaterRenderer, wireframe) == 728);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::WeatherRenderer>() == 240);
  assert!(align_of::<crate::native::client::graphics::render::WeatherRenderer>() == 4);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::WeatherRenderer, base_renderer) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::render::WeatherRenderer, type_) == 120);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::camera_members::CameraVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::render::camera_members::CameraVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::camera_members::CameraVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::camera_members::CameraVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::camera_members::CameraVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::camera_members::CameraVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::decal_members::DecalVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::render::decal_members::DecalVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::decal_members::DecalVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::decal_members::DecalVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::decal_members::DecalVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::decal_members::DecalVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::footprint_members::Renderer>() == 104);
  assert!(align_of::<crate::native::client::graphics::render::footprint_members::Renderer>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::light_members::LightVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::render::light_members::LightVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::light_members::LightVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::light_members::LightVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::light_members::LightVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::light_members::LightVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::material_members::MaterialVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::render::material_members::MaterialVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::material_members::MaterialVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::material_members::MaterialVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::material_members::MaterialVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::material_members::MaterialVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::material_members::TextureEntry>() == 24);
  assert!(align_of::<crate::native::client::graphics::render::material_members::TextureEntry>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::material_members::TextureEntry,
      id
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::material_members::TextureEntry,
      sampler_flags
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::material_members::TextureEntry,
      texture
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::model_members::ModelVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::render::model_members::ModelVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::model_members::ModelVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::model_members::ModelVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::model_members::ModelVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::model_members::ModelVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::model_renderer_members::Callback>() == 32);
  assert!(align_of::<crate::native::client::graphics::render::model_renderer_members::Callback>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::model_renderer_members::Callback,
      function
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::model_renderer_members::Callback,
      this_arg
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::model_renderer_members::Callback,
      sub_function
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams>() == 56);
  assert!(align_of::<crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams,
      model
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams,
      out_flags
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams,
      material_index
    ) == 48
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams2>() == 72);
  assert!(align_of::<crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams2>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams2,
      inner
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams2,
      _unk8
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::model_renderer_members::OnRenderMaterialParams2,
      out_flags
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::model_renderer_members::OnRenderModelParams>() == 32);
  assert!(align_of::<crate::native::client::graphics::render::model_renderer_members::OnRenderModelParams>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::model_renderer_members::OnRenderModelParams,
      model
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::model_renderer_members::OnRenderModelParams,
      _unk10
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::render::partial_skeleton_members::PartialSkeletonVirtualTable>() == 72
  );
  assert!(
    align_of::<crate::native::client::graphics::render::partial_skeleton_members::PartialSkeletonVirtualTable>() == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::partial_skeleton_members::PartialSkeletonVirtualTable,
      controller_ease_in_finished
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::partial_skeleton_members::PartialSkeletonVirtualTable,
      controller_ease_out_finished
    ) == 24
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::partial_skeleton_members::PartialSkeletonVirtualTable,
      controller_loop_overflow
    ) == 32
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::partial_skeleton_members::PartialSkeletonVirtualTable,
      controller_loop_underflow
    ) == 40
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::partial_skeleton_members::PartialSkeletonVirtualTable,
      controller_stop
    ) == 56
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::partial_skeleton_members::PartialSkeletonVirtualTable,
      controller_created
    ) == 64
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::raindrop_members::Renderer>() == 176);
  assert!(align_of::<crate::native::client::graphics::render::raindrop_members::Renderer>() == 1);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::render::render_target_manager_members::RenderTargetManagerVirtualTable>(
    ) == 24
  );
  assert!(
    align_of::<crate::native::client::graphics::render::render_target_manager_members::RenderTargetManagerVirtualTable>(
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::render_target_manager_members::RenderTargetManagerVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::render_target_manager_members::RenderTargetManagerVirtualTable,
      begin_frame
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::render_target_manager_members::RenderTargetManagerVirtualTable,
      end_frame
    ) == 16
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::shadow_camera_members::ShadowCameraVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::render::shadow_camera_members::ShadowCameraVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::shadow_camera_members::ShadowCameraVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::shadow_camera_members::ShadowCameraVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::shadow_camera_members::ShadowCameraVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::shadow_camera_members::ShadowCameraVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::skeleton_members::Bone>() == 64);
  assert!(align_of::<crate::native::client::graphics::render::skeleton_members::Bone>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::skeleton_members::Bone,
      bone_name
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::skeleton_members::Bone,
      bone_index
    ) == 32
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::skeleton_members::BoneIndexMask>() == 2);
  assert!(align_of::<crate::native::client::graphics::render::skeleton_members::BoneIndexMask>() == 2);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::skeleton_members::BoneIndexMask,
      skeleton_idx_bone_idx
    ) == 0
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::skeleton_members::SkeletonVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::render::skeleton_members::SkeletonVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::skeleton_members::SkeletonVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::skeleton_members::SkeletonVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::skeleton_members::SkeletonVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::skeleton_members::SkeletonVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::skeleton_members::SortedSkeleton>() == 16);
  assert!(align_of::<crate::native::client::graphics::render::skeleton_members::SortedSkeleton>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::skeleton_members::SortedSkeleton,
      skeleton
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::skeleton_members::SortedSkeleton,
      depth
    ) == 8
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::skeleton_members::SortedSkeletonList>() == 34816);
  assert!(align_of::<crate::native::client::graphics::render::skeleton_members::SortedSkeletonList>() == 1);
  assert!(crate::native::client::graphics::render::skeleton_members::SortedSkeletonList::_ENTRIES_OFFSET == 0);
  assert!(
    crate::native::client::graphics::render::skeleton_members::SortedSkeletonList::_DEPTH_CHANGED_OFFSET == 32768
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::terrain_plate_members::TerrainPlateVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::render::terrain_plate_members::TerrainPlateVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::terrain_plate_members::TerrainPlateVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::terrain_plate_members::TerrainPlateVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::terrain_plate_members::TerrainPlateVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::terrain_plate_members::TerrainPlateVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(
    size_of::<crate::native::client::graphics::render::vertical_fog_plate_members::VerticalFogPlateVirtualTable>() ==
      32
  );
  assert!(
    align_of::<crate::native::client::graphics::render::vertical_fog_plate_members::VerticalFogPlateVirtualTable>() ==
      8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::vertical_fog_plate_members::VerticalFogPlateVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::vertical_fog_plate_members::VerticalFogPlateVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::vertical_fog_plate_members::VerticalFogPlateVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::vertical_fog_plate_members::VerticalFogPlateVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::render::water_plate_members::WaterPlateVirtualTable>() == 32);
  assert!(align_of::<crate::native::client::graphics::render::water_plate_members::WaterPlateVirtualTable>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::water_plate_members::WaterPlateVirtualTable,
      dtor
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::water_plate_members::WaterPlateVirtualTable,
      cleanup
    ) == 8
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::water_plate_members::WaterPlateVirtualTable,
      inc_ref
    ) == 16
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::render::water_plate_members::WaterPlateVirtualTable,
      dec_ref
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::Attach>() == 120);
  assert!(align_of::<crate::native::client::graphics::scene::Attach>() == 8);
  assert!(crate::native::client::graphics::scene::Attach::EXECUTE_TYPE_OFFSET == 80);
  assert!(crate::native::client::graphics::scene::Attach::UNK_VALUE_OFFSET == 84);
  assert!(crate::native::client::graphics::scene::Attach::TARGET_SKELETON_OFFSET == 88);
  assert!(crate::native::client::graphics::scene::Attach::OWNER_CHARACTER_OFFSET == 96);
  assert!(crate::native::client::graphics::scene::Attach::OWNER_SKELETON_OFFSET == 96);
  assert!(crate::native::client::graphics::scene::Attach::ATTACHMENT_COUNT_OFFSET == 104);
  assert!(crate::native::client::graphics::scene::Attach::SKELETON_BONE_ATTACHMENTS_OFFSET == 112);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::BgObject>() == 224);
  assert!(align_of::<crate::native::client::graphics::scene::BgObject>() == 8);
  assert!(crate::native::client::graphics::scene::BgObject::DRAW_OBJECT_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::BgObject::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::BgObject::MODEL_RESOURCE_HANDLE_OFFSET == 144);
  assert!(crate::native::client::graphics::scene::BgObject::CACHED_TRANSFORM_MATRICES_OFFSET == 160);
  assert!(crate::native::client::graphics::scene::BgObject::STAIN_BUFFER_OFFSET == 168);
  assert!(crate::native::client::graphics::scene::BgObject::CACHED_TRANSFORM_OFFSET == 176);
  assert!(crate::native::client::graphics::scene::BgObject::LOADED_ANIMATION_DATA_OFFSET == 184);
  assert!(crate::native::client::graphics::scene::BgObject::COLOR_INTENSITY_OFFSET == 206);
  assert!(crate::native::client::graphics::scene::BgObject::COLOR_OFFSET == 208);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::BgObjectAnimationData>() == 288);
  assert!(align_of::<crate::native::client::graphics::scene::BgObjectAnimationData>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::BgObjectAnimationData,
      skeleton_animation_container
    ) == 0
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::BgObjectAnimationData,
      async_skeleton_resource_handle
    ) == 256
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::BgObjectAnimationData,
      async_pap_resource_handle
    ) == 264
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::BgObjectAnimationData,
      render_skeleton
    ) == 272
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::BgObjectStainBuffer>() == 56);
  assert!(align_of::<crate::native::client::graphics::scene::BgObjectStainBuffer>() == 4);
  assert!(crate::native::client::graphics::scene::BgObjectStainBuffer::SRGB_BYTE_COLOR_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::BgObjectStainBuffer::LINEAR_FLOAT_COLOR_OFFSET == 4);
  assert!(crate::native::client::graphics::scene::BgObjectStainBuffer::LOADED_RESOURCE_OFFSET == 24);
  assert!(crate::native::client::graphics::scene::BgObjectStainBuffer::LOADING_RESOURCE_OFFSET == 32);
  assert!(crate::native::client::graphics::scene::BgObjectStainBuffer::_FLAGS_OFFSET == 48);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::Camera>() == 256);
  assert!(align_of::<crate::native::client::graphics::scene::Camera>() == 8);
  assert!(crate::native::client::graphics::scene::Camera::OBJECT_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::Camera::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::Camera::LOOK_AT_VECTOR_OFFSET == 128);
  assert!(crate::native::client::graphics::scene::Camera::VECTOR_1_OFFSET == 144);
  assert!(crate::native::client::graphics::scene::Camera::VIEW_MATRIX_OFFSET == 160);
  assert!(crate::native::client::graphics::scene::Camera::RENDER_CAMERA_OFFSET == 224);
  assert!(crate::native::client::graphics::scene::Camera::FLAGS_OFFSET == 240);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::CameraManager>() == 304);
  assert!(align_of::<crate::native::client::graphics::scene::CameraManager>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::CameraManager, camera_index) == 80);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::CameraManager, _cameras) == 88);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::CameraManager, offscreen_camera) == 224);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::CharacterBase>() == 2592);
  assert!(align_of::<crate::native::client::graphics::scene::CharacterBase>() == 8);
  assert!(crate::native::client::graphics::scene::CharacterBase::DRAW_OBJECT_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::CharacterBase::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::CharacterBase::STATE_FLAGS_OFFSET == 144);
  assert!(crate::native::client::graphics::scene::CharacterBase::SLOT_COUNT_OFFSET == 156);
  assert!(crate::native::client::graphics::scene::CharacterBase::SKELETON_OFFSET == 160);
  assert!(crate::native::client::graphics::scene::CharacterBase::MODELS_OFFSET == 168);
  assert!(crate::native::client::graphics::scene::CharacterBase::VFX_RESOURCE_INSTANCES_OFFSET == 176);
  assert!(crate::native::client::graphics::scene::CharacterBase::ATTACH_OFFSET == 216);
  assert!(crate::native::client::graphics::scene::CharacterBase::POST_BONE_DEFORMER_OFFSET == 336);
  assert!(crate::native::client::graphics::scene::CharacterBase::BONE_PHYSICS_MODULE_OFFSET == 344);
  assert!(crate::native::client::graphics::scene::CharacterBase::BONE_KINE_DRIVER_MODULE_OFFSET == 352);
  assert!(crate::native::client::graphics::scene::CharacterBase::RENDER_MODEL_CALLBACK_OFFSET == 376);
  assert!(crate::native::client::graphics::scene::CharacterBase::RENDER_MATERIAL_CALLBACK_OFFSET == 408);
  assert!(crate::native::client::graphics::scene::CharacterBase::UNK_CALLBACK3_OFFSET == 440);
  assert!(crate::native::client::graphics::scene::CharacterBase::VFX_SCALE_OFFSET == 548);
  assert!(crate::native::client::graphics::scene::CharacterBase::CHARACTER_DATA_C_BUFFER_OFFSET == 624);
  assert!(crate::native::client::graphics::scene::CharacterBase::UNK_C_BUFFER_OFFSET == 632);
  assert!(crate::native::client::graphics::scene::CharacterBase::COLOR_TABLE_TEXTURES_OFFSET == 648);
  assert!(crate::native::client::graphics::scene::CharacterBase::TINT_OFFSET == 656);
  assert!(crate::native::client::graphics::scene::CharacterBase::GLOBAL_SCALE_OFFSET == 672);
  assert!(crate::native::client::graphics::scene::CharacterBase::MODEL_SCALE_OFFSET == 676);
  assert!(crate::native::client::graphics::scene::CharacterBase::TRANSPARENCY_DELTA_OFFSET == 680);
  assert!(crate::native::client::graphics::scene::CharacterBase::TARGET_STATUS_OFFSET == 684);
  assert!(crate::native::client::graphics::scene::CharacterBase::WEATHER_WETNESS_OFFSET == 736);
  assert!(crate::native::client::graphics::scene::CharacterBase::SWIMMING_WETNESS_OFFSET == 740);
  assert!(crate::native::client::graphics::scene::CharacterBase::WETNESS_DEPTH_OFFSET == 744);
  assert!(crate::native::client::graphics::scene::CharacterBase::FORCED_WETNESS_OFFSET == 748);
  assert!(crate::native::client::graphics::scene::CharacterBase::ANIMATION_LOAD_IN_PROGRESS_BITS_OFFSET == 752);
  assert!(crate::native::client::graphics::scene::CharacterBase::ANIMATION_LOAD_DONE_BITS_OFFSET == 756);
  assert!(crate::native::client::graphics::scene::CharacterBase::HAS_MODEL_IN_SLOT_LOADED_OFFSET == 760);
  assert!(crate::native::client::graphics::scene::CharacterBase::HAS_MODEL_FILES_IN_SLOT_LOADED_OFFSET == 764);
  assert!(crate::native::client::graphics::scene::CharacterBase::TEMP_DATA_OFFSET == 768);
  assert!(crate::native::client::graphics::scene::CharacterBase::PER_SLOT_STAGING_AREA_OFFSET == 776);
  assert!(crate::native::client::graphics::scene::CharacterBase::MATERIALS_OFFSET == 848);
  assert!(crate::native::client::graphics::scene::CharacterBase::EID_OFFSET == 856);
  assert!(crate::native::client::graphics::scene::CharacterBase::IMC_ARRAY_OFFSET == 864);
  assert!(crate::native::client::graphics::scene::CharacterBase::ANIMATIONS_TO_LOAD_OFFSET == 872);
  assert!(crate::native::client::graphics::scene::CharacterBase::FACE_PAP_HANDLE_OFFSET == 976);
  assert!(crate::native::client::graphics::scene::CharacterBase::_SKELETON_ANIMATION_CONTAINERS_OFFSET == 984);
  assert!(
    crate::native::client::graphics::scene::CharacterBase::MATERIAL_ANIMATION_LOAD_IN_PROGRESS_BITS_OFFSET == 2336
  );
  assert!(crate::native::client::graphics::scene::CharacterBase::MATERIAL_ANIMATION_SKELETON_OFFSET == 2368);
  assert!(crate::native::client::graphics::scene::CharacterBase::MATERIAL_ANIMATION_PACKS_OFFSET == 2376);
  assert!(crate::native::client::graphics::scene::CharacterBase::ANIMATION_FLAGS_OFFSET == 2384);
  assert!(crate::native::client::graphics::scene::CharacterBase::ANIMATION_VARIANT_OFFSET == 2392);
  assert!(crate::native::client::graphics::scene::CharacterBase::AGE_GAME_SECONDS_LOOPING_OFFSET == 2480);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::CharacterUtility>() == 1424);
  assert!(align_of::<crate::native::client::graphics::scene::CharacterUtility>() == 8);
  assert!(crate::native::client::graphics::scene::CharacterUtility::EQUIPMENT_PARAMETER_RESOURCE_HANDLE_OFFSET == 8);
  assert!(crate::native::client::graphics::scene::CharacterUtility::_RESOURCE_HANDLES_OFFSET == 8);
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::EQUIPMENT_VFX_PARAMETER_RESOURCE_HANDLE_OFFSET == 16
  );
  assert!(crate::native::client::graphics::scene::CharacterUtility::GIMMICK_PARAMETER_RESOURCE_HANDLE_OFFSET == 24);
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::_EQUIPMENT_DEFORMER_PARAMETER_RESOURCE_HANDLES_OFFSET ==
      32
  );
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::_ACCESSORY_DEFORMER_PARAMETER_RESOURCE_HANDLES_OFFSET ==
      256
  );
  assert!(crate::native::client::graphics::scene::CharacterUtility::ATTACH_OFFSET_EXIST_RESOURCE_HANDLE_OFFSET == 480);
  assert!(crate::native::client::graphics::scene::CharacterUtility::WEAPON_TYPE_ATTACH_RESOURCE_HANDLE_OFFSET == 488);
  assert!(crate::native::client::graphics::scene::CharacterUtility::WEAPON_TYPE_MOTION_RESOURCE_HANDLE_OFFSET == 496);
  assert!(crate::native::client::graphics::scene::CharacterUtility::WEAPON_TYPE_SE_RESOURCE_HANDLE_OFFSET == 504);
  assert!(crate::native::client::graphics::scene::CharacterUtility::HUMAN_BONE_DEFORMER_RESOURCE_HANDLE_OFFSET == 512);
  assert!(crate::native::client::graphics::scene::CharacterUtility::_RETARGET_SKELETON_RESOURCE_HANDLES_OFFSET == 520);
  assert!(crate::native::client::graphics::scene::CharacterUtility::HUMAN_PARAMETER_RESOURCE_HANDLE_OFFSET == 576);
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::FACE_SKELETON_TEMPLATE_RESOURCE_HANDLE_OFFSET == 584
  );
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::HAIR_SKELETON_TEMPLATE_RESOURCE_HANDLE_OFFSET == 592
  );
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::HEAD_SKELETON_TEMPLATE_RESOURCE_HANDLE_OFFSET == 600
  );
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::BODY_SKELETON_TEMPLATE_RESOURCE_HANDLE_OFFSET == 608
  );
  assert!(crate::native::client::graphics::scene::CharacterUtility::DUMMY_TEXTURE_RESOURCE_HANDLE_OFFSET == 616);
  assert!(crate::native::client::graphics::scene::CharacterUtility::BLACK_TEXTURE_RESOURCE_HANDLE_OFFSET == 624);
  assert!(crate::native::client::graphics::scene::CharacterUtility::WHITE_TEXTURE_RESOURCE_HANDLE_OFFSET == 632);
  assert!(crate::native::client::graphics::scene::CharacterUtility::TRANSPARENT_TEXTURE_RESOURCE_HANDLE_OFFSET == 640);
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::LEGACY_TATTOO_TEXTURE_RESOURCE_HANDLE_OFFSET == 648
  );
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::TILE_ORB_ARRAY_TEXTURE_RESOURCE_HANDLE_OFFSET == 656
  );
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::TILE_NORM_ARRAY_TEXTURE_RESOURCE_HANDLE_OFFSET == 664
  );
  assert!(crate::native::client::graphics::scene::CharacterUtility::IRIS_SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET == 672);
  assert!(crate::native::client::graphics::scene::CharacterUtility::SKIN_SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET == 680);
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::STOCKINGS_SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET == 688
  );
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::LEGACY_CHARACTER_SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET ==
      696
  );
  assert!(crate::native::client::graphics::scene::CharacterUtility::PAP_LOAD_TABLE_RESOURCE_HANDLE_OFFSET == 704);
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::ANIMATION_EXCHANGE_TABLE_RESOURCE_HANDLE_OFFSET == 712
  );
  assert!(crate::native::client::graphics::scene::CharacterUtility::MOTION_LINE_TABLE_RESOURCE_HANDLE_OFFSET == 720);
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::MATERIAL_ANIMATION_SKELETON_RESOURCE_HANDLE_OFFSET == 728
  );
  assert!(crate::native::client::graphics::scene::CharacterUtility::_ANIMATION_WORK_TABLES_OFFSET == 736);
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::STAINING_TEMPLATE_GUD_RESOURCE_HANDLE_OFFSET == 768
  );
  assert!(crate::native::client::graphics::scene::CharacterUtility::STAINING_TEMPLATE_RESOURCE_HANDLE_OFFSET == 776);
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::SPHERE_MAP_ARRAY_TEXTURE_RESOURCE_HANDLE_OFFSET == 784
  );
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::_EXTRA_SKELETON_LOAD_RESOURCE_HANDLES_OFFSET == 792
  );
  assert!(
    crate::native::client::graphics::scene::CharacterUtility::FACIAL_PARAMETER_EDIT_RESOURCE_HANDLE_OFFSET == 800
  );
  assert!(crate::native::client::graphics::scene::CharacterUtility::EYE_ANIMATION_RESOURCE_HANDLE_OFFSET == 808);
  assert!(crate::native::client::graphics::scene::CharacterUtility::_KINE_DRIVER_LOAD_RESOURCE_HANDLES_OFFSET == 816);
  assert!(crate::native::client::graphics::scene::CharacterUtility::_BONAMIK_LOAD_RESOURCE_HANDLES_OFFSET == 872);
  assert!(crate::native::client::graphics::scene::CharacterUtility::REAPER_EYE_MATERIAL_RESOURCE_HANDLE_OFFSET == 992);
  assert!(crate::native::client::graphics::scene::CharacterUtility::REAPER_EYE_MATERIAL_OFFSET == 1000);
  assert!(crate::native::client::graphics::scene::CharacterUtility::LEGACY_BODY_DECAL_COLOR_C_BUFFER_OFFSET == 1016);
  assert!(crate::native::client::graphics::scene::CharacterUtility::FREE_COMPANY_CREST_COLOR_C_BUFFER_OFFSET == 1024);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::CullingBox>() == 272);
  assert!(align_of::<crate::native::client::graphics::scene::CullingBox>() == 8);
  assert!(crate::native::client::graphics::scene::CullingBox::DRAW_OBJECT_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::CullingBox::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::CullingBox::_CORNERS_OFFSET == 144);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::Decal>() == 176);
  assert!(align_of::<crate::native::client::graphics::scene::Decal>() == 8);
  assert!(crate::native::client::graphics::scene::Decal::DRAW_OBJECT_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::Decal::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::Decal::RENDER_DECAL_OFFSET == 144);
  assert!(crate::native::client::graphics::scene::Decal::TEXTURE_RESOURCE_HANDLE_OFFSET == 152);
  assert!(crate::native::client::graphics::scene::Decal::UNK_TEXTURE_RESOURCE_HANDLE_OFFSET == 160);
  assert!(crate::native::client::graphics::scene::Decal::UNK_TEXTURE_RESOURCE_HANDLE2_OFFSET == 168);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::Demihuman>() == 2768);
  assert!(align_of::<crate::native::client::graphics::scene::Demihuman>() == 8);
  assert!(crate::native::client::graphics::scene::Demihuman::CHARACTER_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::Demihuman::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::Demihuman::HEAD_DECAL_OFFSET == 2672);
  assert!(crate::native::client::graphics::scene::Demihuman::_SLOT_DECALS_OFFSET == 2672);
  assert!(crate::native::client::graphics::scene::Demihuman::TOP_DECAL_OFFSET == 2680);
  assert!(crate::native::client::graphics::scene::Demihuman::ARMS_DECAL_OFFSET == 2688);
  assert!(crate::native::client::graphics::scene::Demihuman::LEGS_DECAL_OFFSET == 2696);
  assert!(crate::native::client::graphics::scene::Demihuman::FEET_DECAL_OFFSET == 2704);
  assert!(crate::native::client::graphics::scene::Demihuman::FREE_COMPANY_CREST_OFFSET == 2720);
  assert!(crate::native::client::graphics::scene::Demihuman::SLOT_FREE_COMPANY_CREST_BITFIELD_OFFSET == 2728);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::DrawObject>() == 144);
  assert!(align_of::<crate::native::client::graphics::scene::DrawObject>() == 8);
  assert!(crate::native::client::graphics::scene::DrawObject::OBJECT_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::DrawObject::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::DrawObject::FLAGS_OFFSET == 136);
  assert!(crate::native::client::graphics::scene::DrawObject::OUTLINE_FLAGS_OFFSET == 137);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::EnvLocation>() == 1248);
  assert!(align_of::<crate::native::client::graphics::scene::EnvLocation>() == 8);
  assert!(crate::native::client::graphics::scene::EnvLocation::DRAW_OBJECT_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::EnvLocation::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::EnvLocation::AMBIENT_SET_RESOURCE_OFFSET == 144);
  assert!(crate::native::client::graphics::scene::EnvLocation::ENVIRONMENT_CUBEMAP_RESOURCE_OFFSET == 152);
  assert!(crate::native::client::graphics::scene::EnvLocation::AMBIENT_SET_OFFSET == 160);
  assert!(crate::native::client::graphics::scene::EnvLocation::ENVIRONMENT_CUBEMAP_OFFSET == 168);
  assert!(crate::native::client::graphics::scene::EnvLocation::UNK_B0_OFFSET == 176);
  assert!(crate::native::client::graphics::scene::EnvLocation::UNK_B8_OFFSET == 184);
  assert!(crate::native::client::graphics::scene::EnvLocation::UNK_B9_OFFSET == 185);
  assert!(crate::native::client::graphics::scene::EnvLocation::AMBIENT_SET_RESOURCE_PATH_OFFSET == 192);
  assert!(crate::native::client::graphics::scene::EnvLocation::ENVIRONMENT_CUBEMAP_RESOURCE_PATH_OFFSET == 720);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::EnvScene>() == 2288);
  assert!(align_of::<crate::native::client::graphics::scene::EnvScene>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::EnvScene, _weather_ids) == 48);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::EnvScene, _env_spaces) == 240);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::EnvScene, locations) == 2176);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::EnvScene, location_count) == 2184);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::EnvScene, cubemap_array) == 2256);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::EnvScene, constant_buffer) == 2264);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::EnvSpace>() == 240);
  assert!(align_of::<crate::native::client::graphics::scene::EnvSpace>() == 8);
  assert!(crate::native::client::graphics::scene::EnvSpace::DRAW_OBJECT_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::EnvSpace::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::EnvSpace::ENV_SET_RESOURCE_HANDLE_OFFSET == 144);
  assert!(crate::native::client::graphics::scene::EnvSpace::SOUND_SET_RESOURCE_HANDLE_OFFSET == 152);
  assert!(crate::native::client::graphics::scene::EnvSpace::ENV_LOCATION_OFFSET == 176);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::Human>() == 3280);
  assert!(align_of::<crate::native::client::graphics::scene::Human>() == 8);
  assert!(crate::native::client::graphics::scene::Human::CHARACTER_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::Human::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::Human::CUSTOMIZE_OFFSET == 2592);
  assert!(crate::native::client::graphics::scene::Human::SLOT_NEEDS_UPDATE_BITFIELD_OFFSET == 2620);
  assert!(crate::native::client::graphics::scene::Human::HEAD_OFFSET == 2624);
  assert!(crate::native::client::graphics::scene::Human::_EQUIPMENT_MODELS_OFFSET == 2624);
  assert!(crate::native::client::graphics::scene::Human::TOP_OFFSET == 2632);
  assert!(crate::native::client::graphics::scene::Human::ARMS_OFFSET == 2640);
  assert!(crate::native::client::graphics::scene::Human::LEGS_OFFSET == 2648);
  assert!(crate::native::client::graphics::scene::Human::FEET_OFFSET == 2656);
  assert!(crate::native::client::graphics::scene::Human::EAR_OFFSET == 2664);
  assert!(crate::native::client::graphics::scene::Human::NECK_OFFSET == 2672);
  assert!(crate::native::client::graphics::scene::Human::WRIST_OFFSET == 2680);
  assert!(crate::native::client::graphics::scene::Human::R_FINGER_OFFSET == 2688);
  assert!(crate::native::client::graphics::scene::Human::L_FINGER_OFFSET == 2696);
  assert!(crate::native::client::graphics::scene::Human::GLASSES0_OFFSET == 2704);
  assert!(crate::native::client::graphics::scene::Human::_GLASSES_MODELS_OFFSET == 2704);
  assert!(crate::native::client::graphics::scene::Human::GLASSES1_OFFSET == 2712);
  assert!(crate::native::client::graphics::scene::Human::RACE_SEX_ID_OFFSET == 2720);
  assert!(crate::native::client::graphics::scene::Human::HAIR_ID_OFFSET == 2722);
  assert!(crate::native::client::graphics::scene::Human::FACE_ID_OFFSET == 2724);
  assert!(crate::native::client::graphics::scene::Human::TAIL_EAR_ID_OFFSET == 2726);
  assert!(crate::native::client::graphics::scene::Human::FUR_ID_OFFSET == 2728);
  assert!(crate::native::client::graphics::scene::Human::_SLOT_DECALS_OFFSET == 2808);
  assert!(crate::native::client::graphics::scene::Human::_SLOT_SKIN_MATERIALS_OFFSET == 2888);
  assert!(crate::native::client::graphics::scene::Human::CUSTOMIZE_PARAMETER_C_BUFFER_OFFSET == 3056);
  assert!(crate::native::client::graphics::scene::Human::DECAL_COLOR_C_BUFFER_OFFSET == 3064);
  assert!(crate::native::client::graphics::scene::Human::DECAL_OFFSET == 3072);
  assert!(crate::native::client::graphics::scene::Human::LEGACY_BODY_DECAL_OFFSET == 3080);
  assert!(crate::native::client::graphics::scene::Human::FREE_COMPANY_CREST_OFFSET == 3088);
  assert!(crate::native::client::graphics::scene::Human::SLOT_FREE_COMPANY_CREST_BITFIELD_OFFSET == 3096);
  assert!(crate::native::client::graphics::scene::Human::CHANGED_EQUIP_DATA_OFFSET == 3152);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::Light>() == 176);
  assert!(align_of::<crate::native::client::graphics::scene::Light>() == 8);
  assert!(crate::native::client::graphics::scene::Light::DRAW_OBJECT_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::Light::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::Light::RENDER_LIGHT_OFFSET == 144);
  assert!(crate::native::client::graphics::scene::Light::PROJECTED_CUBEMAP_TEXTURE_OFFSET == 152);
  assert!(crate::native::client::graphics::scene::Light::PROJECTED_TEXTURE_OFFSET == 152);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::Monster>() == 2640);
  assert!(align_of::<crate::native::client::graphics::scene::Monster>() == 8);
  assert!(crate::native::client::graphics::scene::Monster::CHARACTER_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::Monster::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::Monster::MODEL_SET_ID_OFFSET == 2592);
  assert!(crate::native::client::graphics::scene::Monster::SECONDARY_ID_OFFSET == 2594);
  assert!(crate::native::client::graphics::scene::Monster::VARIANT_OFFSET == 2596);
  assert!(crate::native::client::graphics::scene::Monster::DECAL_OFFSET == 2608);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::Object>() == 128);
  assert!(align_of::<crate::native::client::graphics::scene::Object>() == 8);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::Object, virtual_table) == 0);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::Object, parent_object) == 24);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::Object, previous_sibling_object) == 32);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::Object, next_sibling_object) == 40);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::Object, child_object) == 48);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::Object, object_flags) == 56);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::Object, position) == 80);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::Object, rotation) == 96);
  assert!(core::mem::offset_of!(crate::native::client::graphics::scene::Object, scale) == 112);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::OffscreenCamera>() == 272);
  assert!(align_of::<crate::native::client::graphics::scene::OffscreenCamera>() == 8);
  assert!(crate::native::client::graphics::scene::OffscreenCamera::CAMERA_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::OffscreenCamera::VIRTUAL_TABLE_OFFSET == 0);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::ResidentResourceManager>() == 40);
  assert!(align_of::<crate::native::client::graphics::scene::ResidentResourceManager>() == 8);
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::ResidentResourceManager,
      resource_count
    ) == 20
  );
  assert!(
    core::mem::offset_of!(
      crate::native::client::graphics::scene::ResidentResourceManager,
      resource_list
    ) == 24
  );
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::Terrain>() == 496);
  assert!(align_of::<crate::native::client::graphics::scene::Terrain>() == 8);
  assert!(crate::native::client::graphics::scene::Terrain::DRAW_OBJECT_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::Terrain::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::Terrain::RESOURCE_HANDLE_OFFSET == 144);
  assert!(crate::native::client::graphics::scene::Terrain::TERRAIN_RESOURCE_HANDLE_OFFSET == 144);
  assert!(crate::native::client::graphics::scene::Terrain::_TILE_MODEL_RESOURCE_HANDLES_PTR_OFFSET == 152);
  assert!(crate::native::client::graphics::scene::Terrain::TILE_COUNT_OFFSET == 160);
  assert!(crate::native::client::graphics::scene::Terrain::TERRAIN_PLATE_COUNT_OFFSET == 164);
  assert!(crate::native::client::graphics::scene::Terrain::WATER_PLATE_COUNT_OFFSET == 168);
  assert!(crate::native::client::graphics::scene::Terrain::VERTICAL_FOG_PLATE_COUNT_OFFSET == 172);
  assert!(crate::native::client::graphics::scene::Terrain::_TERRAIN_PLATES_PTR_OFFSET == 176);
  assert!(crate::native::client::graphics::scene::Terrain::_WATER_PLATES_PTR_OFFSET == 184);
  assert!(crate::native::client::graphics::scene::Terrain::_VERTICAL_FOG_PLATES_PTR_OFFSET == 192);
  assert!(crate::native::client::graphics::scene::Terrain::_TERRAIN_PLATE_CULLING_HANDLES_PTR_OFFSET == 200);
  assert!(crate::native::client::graphics::scene::Terrain::_WATER_PLATE_CULLING_HANDLES_PTR_OFFSET == 208);
  assert!(crate::native::client::graphics::scene::Terrain::_VERTICAL_FOG_PLATE_CULLING_HANDLES_PTR_OFFSET == 216);
  assert!(crate::native::client::graphics::scene::Terrain::MODEL_LOAD_PHASE_OFFSET == 224);
  assert!(crate::native::client::graphics::scene::Terrain::_TERRAIN_GAME_FOLDER_OFFSET == 225);
  assert!(crate::native::client::graphics::scene::Terrain::UNK1E1_OFFSET == 481);
  assert!(crate::native::client::graphics::scene::Terrain::ENABLE_GRASS_OFFSET == 482);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::VfxObject>() == 912);
  assert!(align_of::<crate::native::client::graphics::scene::VfxObject>() == 8);
  assert!(crate::native::client::graphics::scene::VfxObject::DRAW_OBJECT_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::VfxObject::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::VfxObject::ACTOR_CASTER_OFFSET == 296);
  assert!(crate::native::client::graphics::scene::VfxObject::ACTOR_TARGET_OFFSET == 304);
  assert!(crate::native::client::graphics::scene::VfxObject::STATIC_CASTER_OFFSET == 440);
  assert!(crate::native::client::graphics::scene::VfxObject::STATIC_TARGET_OFFSET == 448);
  assert!(crate::native::client::graphics::scene::VfxObject::SOME_FLAGS_OFFSET == 584);
  assert!(crate::native::client::graphics::scene::VfxObject::SPEED_OFFSET == 592);
  assert!(crate::native::client::graphics::scene::VfxObject::FADE_OUT_FRAMES_OFFSET == 600);
  assert!(crate::native::client::graphics::scene::VfxObject::COLOR_OFFSET == 608);
  assert!(crate::native::client::graphics::scene::VfxObject::FADE_NEAR_END_OFFSET == 640);
  assert!(crate::native::client::graphics::scene::VfxObject::FADE_NEAR_START_OFFSET == 644);
  assert!(crate::native::client::graphics::scene::VfxObject::FADE_FAR_START_OFFSET == 648);
  assert!(crate::native::client::graphics::scene::VfxObject::UNK28C_OFFSET == 652);
  assert!(crate::native::client::graphics::scene::VfxObject::FADE_FAR_END_OFFSET == 656);
  assert!(crate::native::client::graphics::scene::VfxObject::Z_CORRECT_OFFSET == 660);
  assert!(crate::native::client::graphics::scene::VfxObject::SOFT_PARTICLE_FADE_RANGE_OFFSET == 664);
  assert!(crate::native::client::graphics::scene::VfxObject::VFX_RESOURCE_INSTANCE_OFFSET == 672);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::Weapon>() == 2656);
  assert!(align_of::<crate::native::client::graphics::scene::Weapon>() == 8);
  assert!(crate::native::client::graphics::scene::Weapon::CHARACTER_BASE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::Weapon::VIRTUAL_TABLE_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::Weapon::MODEL_SET_ID_OFFSET == 2592);
  assert!(crate::native::client::graphics::scene::Weapon::SECONDARY_ID_OFFSET == 2594);
  assert!(crate::native::client::graphics::scene::Weapon::VARIANT_OFFSET == 2596);
  assert!(crate::native::client::graphics::scene::Weapon::STAIN0_OFFSET == 2598);
  assert!(crate::native::client::graphics::scene::Weapon::STAIN1_OFFSET == 2599);
  assert!(crate::native::client::graphics::scene::Weapon::MATERIAL_ID_OFFSET == 2602);
  assert!(crate::native::client::graphics::scene::Weapon::DECAL_ID_OFFSET == 2603);
  assert!(crate::native::client::graphics::scene::Weapon::VFX_ID_OFFSET == 2606);
  assert!(crate::native::client::graphics::scene::Weapon::DECAL_OFFSET == 2616);
  assert!(crate::native::client::graphics::scene::Weapon::FREE_COMPANY_CREST_OFFSET == 2624);
  assert!(crate::native::client::graphics::scene::Weapon::SLOT_FREE_COMPANY_CREST_BITFIELD_OFFSET == 2632);
  assert!(crate::native::client::graphics::scene::Weapon::CHANGED_DATA_OFFSET == 2640);
  assert!(crate::native::client::graphics::scene::Weapon::ATTACH_TARGET_OFFSET == 2648);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::WeaponCreateInfoBytes>() == 9);
  assert!(align_of::<crate::native::client::graphics::scene::WeaponCreateInfoBytes>() == 1);
  assert!(crate::native::client::graphics::scene::WeaponCreateInfoBytes::WEAPON_MODEL_ID_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::WeaponCreateInfoBytes::ANIMATION_VARIANT_OFFSET == 8);
};
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
const _: () = {
  assert!(size_of::<crate::native::client::graphics::scene::World>() == 352);
  assert!(align_of::<crate::native::client::graphics::scene::World>() == 8);
  assert!(crate::native::client::graphics::scene::World::OBJECT_OFFSET == 0);
  assert!(crate::native::client::graphics::scene::World::VIRTUAL_TABLE_OFFSET == 0);
};
