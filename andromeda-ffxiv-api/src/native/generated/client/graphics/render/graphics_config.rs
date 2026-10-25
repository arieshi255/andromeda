// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GraphicsConfig {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: UpdateFlags"]
  pub update_flags: u32,
  #[doc = "source-name: Gamma"]
  pub gamma: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: LodType"]
  pub lod_type: u8,
  pub __pad_2: [u8; 1],
  #[doc = "source-name: ShadowLOD"]
  pub shadow_lod: u8,
  #[doc = "source-name: ShadowBgLOD"]
  pub shadow_bg_lod: u8,
  #[doc = "source-name: OcclusionCulling"]
  pub occlusion_culling: u8,
  #[doc = "source-name: CharaWetness"]
  pub chara_wetness: u8,
  #[doc = "source-name: CharaOutline"]
  pub chara_outline: u8,
  #[doc = "source-name: ParallaxOcclusion"]
  pub parallax_occlusion: u8,
  #[doc = "source-name: Tessellation"]
  pub tessellation: u8,
  pub __pad_3: [u8; 7],
  #[doc = "source-name: ReflectionType"]
  pub reflection_type: u8,
  #[doc = "source-name: GlareRepresentation"]
  pub glare_representation: u8,
  #[doc = "source-name: GrassQuality"]
  pub grass_quality: u8,
  #[doc = "source-name: SSAO"]
  pub ssao: u8,
  #[doc = "source-name: Glare"]
  pub glare: u8,
  #[doc = "source-name: GlareStrong"]
  pub glare_strong: u8,
  #[doc = "source-name: DepthOfField"]
  pub depth_of_field: u8,
  pub __pad_4: [u8; 1],
  #[doc = "source-name: RadialBlur"]
  pub radial_blur: u8,
  #[doc = "source-name: Vignetting"]
  pub vignetting: u8,
  pub __pad_5: [u8; 2],
  #[doc = "source-name: AntiAliasing"]
  pub anti_aliasing: u32,
  #[doc = "source-name: TextureFilterQuality"]
  pub texture_filter_quality: u8,
  #[doc = "source-name: TextureAnisotropicQuality"]
  pub texture_anisotropic_quality: u8,
  pub __pad_6: [u8; 1],
  #[doc = "source-name: TranslucentQuality"]
  pub translucent_quality: u8,
  #[doc = "source-name: ShadowVisibilityTypeFlags"]
  pub shadow_visibility_type_flags: u8,
  #[doc = "source-name: ShadowSoftShadowType"]
  pub shadow_soft_shadow_type: u8,
  #[doc = "source-name: ShadowTextureSizeType"]
  pub shadow_texture_size_type: u8,
  #[doc = "source-name: ShadowCascadeCountType"]
  pub shadow_cascade_count_type: u8,
  pub __pad_7: [u8; 1],
  #[doc = "source-name: TargetCircleType"]
  pub target_circle_type: u8,
  #[doc = "source-name: TargetLineType"]
  pub target_line_type: u8,
  #[doc = "source-name: LinkLineType"]
  pub link_line_type: u8,
  pub __pad_8: [u8; 4],
  #[doc = "source-name: CharaLight"]
  pub chara_light: u8,
  #[doc = "source-name: ShadowLightValidType"]
  pub shadow_light_valid_type: u8,
  pub __pad_9: [u8; 2],
  #[doc = "source-name: DynamicRezoEnable"]
  pub dynamic_rezo_enable: u8,
  pub __pad_10: [u8; 1],
  #[doc = "source-name: DynamicRezoEnableCutScene"]
  pub dynamic_rezo_enable_cut_scene: u8,
  pub __pad_11: [u8; 2],
  #[doc = "source-name: DynamicRezoThreshold"]
  pub dynamic_rezo_threshold: u8,
  pub __pad_12: [u8; 2],
  #[doc = "source-name: GraphicsRezoScale"]
  pub graphics_rezo_scale: f32,
  pub __pad_13: [u8; 4],
  #[doc = "source-name: GraphicsRezoUpscaleType"]
  pub graphics_rezo_upscale_type: u8,
  pub __pad_14: [u8; 1],
  #[doc = "source-name: GrassEnableDynamicInterference"]
  pub grass_enable_dynamic_interference: u8,
  pub __pad_15: [u8; 14],
  #[doc = "source-name: HousingSSAOEnable"]
  pub housing_ssao_enable: u8,
  #[doc = "source-name: PortraitPreview"]
  pub portrait_preview: u8,
  #[doc = "source-name: PortraitMode"]
  pub portrait_mode: u8,
  pub __pad_16: [u8; 2],
  #[doc = "source-name: IsIndoor"]
  pub is_indoor: u8,
  pub __pad_17: [u8; 13],
  #[doc = "source-name: JitterMultiplier"]
  pub jitter_multiplier: f32,
  pub __pad_18: [u8; 4],
  #[doc = "source-name: PendingEventFlags"]
  pub pending_event_flags: u64,
  #[doc = "source-name: EventFlags"]
  pub event_flags: u64,
  pub __tail: [u8; 72]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::render::GraphicsConfig {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_68ca36df76<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_68ca36df764c>()?;
    __andromeda_prepared.revalidate(context)
  }
}