// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Light {
  pub __storage: [u8; 304]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: AngularFalloffDegrees"]
  pub const ANGULAR_FALLOFF_DEGREES_OFFSET: usize = 136;
  #[doc = "source-name: AngularFalloffDegrees"]
  pub unsafe fn angular_falloff_degrees(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANGULAR_FALLOFF_DEGREES_OFFSET).cast())
  }
  #[doc = "source-name: AngularFalloffDegrees"]
  pub unsafe fn set_angular_falloff_degrees(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ANGULAR_FALLOFF_DEGREES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: CharacterShadowRange"]
  pub const CHARACTER_SHADOW_RANGE_OFFSET: usize = 144;
  #[doc = "source-name: CharacterShadowRange"]
  pub unsafe fn character_shadow_range(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARACTER_SHADOW_RANGE_OFFSET).cast())
  }
  #[doc = "source-name: CharacterShadowRange"]
  pub unsafe fn set_character_shadow_range(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARACTER_SHADOW_RANGE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: ColorIntensity"]
  pub const COLOR_INTENSITY_OFFSET: usize = 40;
  #[doc = "source-name: ColorIntensity"]
  pub unsafe fn color_intensity(&self) -> crate::native::common::math::Vector4 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLOR_INTENSITY_OFFSET).cast())
  }
  #[doc = "source-name: ColorIntensity"]
  pub unsafe fn set_color_intensity(&mut self, value: crate::native::common::math::Vector4) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COLOR_INTENSITY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: CullingBounds"]
  pub const CULLING_BOUNDS_OFFSET: usize = 160;
  #[doc = "source-name: CullingBounds"]
  pub unsafe fn culling_bounds(&self) -> crate::native::common::math::AxisAlignedBounds {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CULLING_BOUNDS_OFFSET).cast())
  }
  #[doc = "source-name: CullingBounds"]
  pub unsafe fn set_culling_bounds(&mut self, value: crate::native::common::math::AxisAlignedBounds) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CULLING_BOUNDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: EnableSSAOMaybe"]
  pub const ENABLE_SSAO_MAYBE_OFFSET: usize = 224;
  #[doc = "source-name: EnableSSAOMaybe"]
  pub unsafe fn enable_ssao_maybe(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENABLE_SSAO_MAYBE_OFFSET).cast())
  }
  #[doc = "source-name: EnableSSAOMaybe"]
  pub unsafe fn set_enable_ssao_maybe(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ENABLE_SSAO_MAYBE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: FalloffFactor"]
  pub const FALLOFF_FACTOR_OFFSET: usize = 128;
  #[doc = "source-name: FalloffFactor"]
  pub unsafe fn falloff_factor(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FALLOFF_FACTOR_OFFSET).cast())
  }
  #[doc = "source-name: FalloffFactor"]
  pub unsafe fn set_falloff_factor(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FALLOFF_FACTOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: FalloffType"]
  pub const FALLOFF_TYPE_OFFSET: usize = 104;
  #[doc = "source-name: FalloffType"]
  pub unsafe fn falloff_type(&self) -> crate::native::client::graphics::render::LightFalloffType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FALLOFF_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: FalloffType"]
  pub unsafe fn set_falloff_type(&mut self, value: crate::native::client::graphics::render::LightFalloffType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FALLOFF_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: FlatLightSkewAngleDegrees"]
  pub const FLAT_LIGHT_SKEW_ANGLE_DEGREES_OFFSET: usize = 112;
  #[doc = "source-name: FlatLightSkewAngleDegrees"]
  pub unsafe fn flat_light_skew_angle_degrees(&self) -> crate::native::common::math::Vector2 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FLAT_LIGHT_SKEW_ANGLE_DEGREES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FlatLightSkewAngleDegrees"]
  pub unsafe fn set_flat_light_skew_angle_degrees(&mut self, value: crate::native::common::math::Vector2) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FLAT_LIGHT_SKEW_ANGLE_DEGREES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: LightFade"]
  pub const LIGHT_FADE_OFFSET: usize = 256;
  #[doc = "source-name: LightFade"]
  pub unsafe fn light_fade(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIGHT_FADE_OFFSET).cast())
  }
  #[doc = "source-name: LightFade"]
  pub unsafe fn set_light_fade(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LIGHT_FADE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: LightFadeLength"]
  pub const LIGHT_FADE_LENGTH_OFFSET: usize = 260;
  #[doc = "source-name: LightFadeLength"]
  pub unsafe fn light_fade_length(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIGHT_FADE_LENGTH_OFFSET).cast())
  }
  #[doc = "source-name: LightFadeLength"]
  pub unsafe fn set_light_fade_length(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LIGHT_FADE_LENGTH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: LightFlags"]
  pub const LIGHT_FLAGS_OFFSET: usize = 24;
  #[doc = "source-name: LightFlags"]
  pub unsafe fn light_flags(&self) -> crate::native::client::graphics::render::LightFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIGHT_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: LightFlags"]
  pub unsafe fn set_light_flags(&mut self, value: crate::native::client::graphics::render::LightFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LIGHT_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: LightSelect"]
  pub const LIGHT_SELECT_OFFSET: usize = 272;
  #[doc = "source-name: LightSelect"]
  pub unsafe fn light_select(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIGHT_SELECT_OFFSET).cast())
  }
  #[doc = "source-name: LightSelect"]
  pub unsafe fn set_light_select(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LIGHT_SELECT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: LightShape"]
  pub const LIGHT_SHAPE_OFFSET: usize = 28;
  #[doc = "source-name: LightShape"]
  pub unsafe fn light_shape(&self) -> crate::native::client::graphics::render::LightShape {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIGHT_SHAPE_OFFSET).cast())
  }
  #[doc = "source-name: LightShape"]
  pub unsafe fn set_light_shape(&mut self, value: crate::native::client::graphics::render::LightShape) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LIGHT_SHAPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: MaxRange"]
  pub const MAX_RANGE_OFFSET: usize = 64;
  #[doc = "source-name: MaxRange"]
  pub unsafe fn max_range(&self) -> crate::native::common::math::AxisAlignedBounds {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_RANGE_OFFSET).cast())
  }
  #[doc = "source-name: MaxRange"]
  pub unsafe fn set_max_range(&mut self, value: crate::native::common::math::AxisAlignedBounds) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_RANGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: ProjectedTexture"]
  pub const PROJECTED_TEXTURE_OFFSET: usize = 288;
  #[doc = "source-name: ProjectedTexture"]
  pub unsafe fn projected_texture(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROJECTED_TEXTURE_OFFSET).cast())
  }
  #[doc = "source-name: ProjectedTexture"]
  pub unsafe fn set_projected_texture(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PROJECTED_TEXTURE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: Range"]
  pub const RANGE_OFFSET: usize = 140;
  #[doc = "source-name: Range"]
  pub unsafe fn range(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RANGE_OFFSET).cast())
  }
  #[doc = "source-name: Range"]
  pub unsafe fn set_range(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RANGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: RangeBounds"]
  pub const RANGE_BOUNDS_OFFSET: usize = 192;
  #[doc = "source-name: RangeBounds"]
  pub unsafe fn range_bounds(&self) -> crate::native::common::math::AxisAlignedBounds {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RANGE_BOUNDS_OFFSET).cast())
  }
  #[doc = "source-name: RangeBounds"]
  pub unsafe fn set_range_bounds(&mut self, value: crate::native::common::math::AxisAlignedBounds) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RANGE_BOUNDS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: ReferencedClassBase"]
  pub const REFERENCED_CLASS_BASE_OFFSET: usize = 0;
  #[doc = "source-name: ReferencedClassBase"]
  pub unsafe fn referenced_class_base(&self) -> crate::native::client::graphics::ReferencedClassBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REFERENCED_CLASS_BASE_OFFSET).cast())
  }
  #[doc = "source-name: ReferencedClassBase"]
  pub unsafe fn set_referenced_class_base(&mut self, value: crate::native::client::graphics::ReferencedClassBase) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REFERENCED_CLASS_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: ShadowBiasMaybe"]
  pub const SHADOW_BIAS_MAYBE_OFFSET: usize = 232;
  #[doc = "source-name: ShadowBiasMaybe"]
  pub unsafe fn shadow_bias_maybe(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHADOW_BIAS_MAYBE_OFFSET).cast())
  }
  #[doc = "source-name: ShadowBiasMaybe"]
  pub unsafe fn set_shadow_bias_maybe(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHADOW_BIAS_MAYBE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: ShadowDepthFar"]
  pub const SHADOW_DEPTH_FAR_OFFSET: usize = 240;
  #[doc = "source-name: ShadowDepthFar"]
  pub unsafe fn shadow_depth_far(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHADOW_DEPTH_FAR_OFFSET).cast())
  }
  #[doc = "source-name: ShadowDepthFar"]
  pub unsafe fn set_shadow_depth_far(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHADOW_DEPTH_FAR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: ShadowDepthNear"]
  pub const SHADOW_DEPTH_NEAR_OFFSET: usize = 236;
  #[doc = "source-name: ShadowDepthNear"]
  pub unsafe fn shadow_depth_near(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHADOW_DEPTH_NEAR_OFFSET).cast())
  }
  #[doc = "source-name: ShadowDepthNear"]
  pub unsafe fn set_shadow_depth_near(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHADOW_DEPTH_NEAR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: ShadowEndDist"]
  pub const SHADOW_END_DIST_OFFSET: usize = 248;
  #[doc = "source-name: ShadowEndDist"]
  pub unsafe fn shadow_end_dist(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHADOW_END_DIST_OFFSET).cast())
  }
  #[doc = "source-name: ShadowEndDist"]
  pub unsafe fn set_shadow_end_dist(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHADOW_END_DIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: ShadowPlaneFar"]
  pub const SHADOW_PLANE_FAR_OFFSET: usize = 100;
  #[doc = "source-name: ShadowPlaneFar"]
  pub unsafe fn shadow_plane_far(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHADOW_PLANE_FAR_OFFSET).cast())
  }
  #[doc = "source-name: ShadowPlaneFar"]
  pub unsafe fn set_shadow_plane_far(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHADOW_PLANE_FAR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: ShadowPlaneNear"]
  pub const SHADOW_PLANE_NEAR_OFFSET: usize = 96;
  #[doc = "source-name: ShadowPlaneNear"]
  pub unsafe fn shadow_plane_near(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHADOW_PLANE_NEAR_OFFSET).cast())
  }
  #[doc = "source-name: ShadowPlaneNear"]
  pub unsafe fn set_shadow_plane_near(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHADOW_PLANE_NEAR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: ShadowStartDist"]
  pub const SHADOW_START_DIST_OFFSET: usize = 244;
  #[doc = "source-name: ShadowStartDist"]
  pub unsafe fn shadow_start_dist(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHADOW_START_DIST_OFFSET).cast())
  }
  #[doc = "source-name: ShadowStartDist"]
  pub unsafe fn set_shadow_start_dist(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHADOW_START_DIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: SpotLightAngleDegrees"]
  pub const SPOT_LIGHT_ANGLE_DEGREES_OFFSET: usize = 132;
  #[doc = "source-name: SpotLightAngleDegrees"]
  pub unsafe fn spot_light_angle_degrees(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SPOT_LIGHT_ANGLE_DEGREES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SpotLightAngleDegrees"]
  pub unsafe fn set_spot_light_angle_degrees(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SPOT_LIGHT_ANGLE_DEGREES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: Transform"]
  pub const TRANSFORM_OFFSET: usize = 32;
  #[doc = "source-name: Transform"]
  pub unsafe fn transform(&self) -> *mut crate::native::client::graphics::Transform {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSFORM_OFFSET).cast())
  }
  #[doc = "source-name: Transform"]
  pub unsafe fn set_transform(&mut self, value: *mut crate::native::client::graphics::Transform) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TRANSFORM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::graphics::render::light_members::LightVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::render::light_members::LightVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: ReferencedClassBase.RefCount"]
  pub const BASE_REFERENCED_CLASS_BASE_REF_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: ReferencedClassBase.RefCount"]
  pub unsafe fn base_referenced_class_base_ref_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_REFERENCED_CLASS_BASE_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Light {
  #[doc = "source-name: ReferencedClassBase.VirtualTable"]
  pub const BASE_REFERENCED_CLASS_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ReferencedClassBase.VirtualTable"]
  pub unsafe fn base_referenced_class_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::referenced_class_base_members::ReferencedClassBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_REFERENCED_CLASS_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LightFalloffType(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightFalloffType {
  #[doc = "source-name: Cubic"]
  pub const CUBIC: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightFalloffType {
  #[doc = "source-name: Linear"]
  pub const LINEAR: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightFalloffType {
  #[doc = "source-name: Quadratic"]
  pub const QUADRATIC: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightFalloffType {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LightFlags(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightFlags {
  #[doc = "source-name: CharacterShadows"]
  pub const CHARACTER_SHADOWS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightFlags {
  #[doc = "source-name: DynamicShadows"]
  pub const DYNAMIC_SHADOWS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightFlags {
  #[doc = "source-name: ObjectShadows"]
  pub const OBJECT_SHADOWS: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightFlags {
  #[doc = "source-name: SSAO_Omnishadows"]
  pub const SSAO_OMNISHADOWS: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightFlags {
  #[doc = "source-name: SpecularHighlights"]
  pub const SPECULAR_HIGHLIGHTS: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightFlags {
  #[doc = "source-name: TimeAdjusted"]
  pub const TIME_ADJUSTED: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightFlags {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LightShape(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightShape {
  #[doc = "source-name: FlatLight"]
  pub const FLAT_LIGHT: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightShape {
  #[doc = "source-name: PointLight"]
  pub const POINT_LIGHT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightShape {
  #[doc = "source-name: SpotLight"]
  pub const SPOT_LIGHT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightShape {
  #[doc = "source-name: WorldLight"]
  pub const WORLD_LIGHT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LightShape {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
