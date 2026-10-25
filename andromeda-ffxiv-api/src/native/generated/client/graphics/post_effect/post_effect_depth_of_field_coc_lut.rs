// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PostEffectDepthOfFieldCocLut {
  pub __storage: [u8; 248]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: CocParameterBuffer"]
  pub const COC_PARAMETER_BUFFER_OFFSET: usize = 176;
  #[doc = "source-name: CocParameterBuffer"]
  pub unsafe fn coc_parameter_buffer(&self) -> *mut crate::native::client::graphics::kernel::ConstantBuffer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COC_PARAMETER_BUFFER_OFFSET).cast())
  }
  #[doc = "source-name: CocParameterBuffer"]
  pub unsafe fn set_coc_parameter_buffer(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::ConstantBuffer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COC_PARAMETER_BUFFER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: CocParameterIndex"]
  pub const COC_PARAMETER_INDEX_OFFSET: usize = 164;
  #[doc = "source-name: CocParameterIndex"]
  pub unsafe fn coc_parameter_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COC_PARAMETER_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: CocParameterIndex"]
  pub unsafe fn set_coc_parameter_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COC_PARAMETER_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: DisableCoc"]
  pub const DISABLE_COC_OFFSET: usize = 246;
  #[doc = "source-name: DisableCoc"]
  pub unsafe fn disable_coc(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISABLE_COC_OFFSET).cast())
  }
  #[doc = "source-name: DisableCoc"]
  pub unsafe fn set_disable_coc(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DISABLE_COC_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: DisabledCocParameterBuffer"]
  pub const DISABLED_COC_PARAMETER_BUFFER_OFFSET: usize = 184;
  #[doc = "source-name: DisabledCocParameterBuffer"]
  pub unsafe fn disabled_coc_parameter_buffer(&self) -> *mut crate::native::client::graphics::kernel::ConstantBuffer {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DISABLED_COC_PARAMETER_BUFFER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DisabledCocParameterBuffer"]
  pub unsafe fn set_disabled_coc_parameter_buffer(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::ConstantBuffer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DISABLED_COC_PARAMETER_BUFFER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: EffectMaskRate"]
  pub const EFFECT_MASK_RATE_OFFSET: usize = 216;
  #[doc = "source-name: EffectMaskRate"]
  pub unsafe fn effect_mask_rate(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EFFECT_MASK_RATE_OFFSET).cast())
  }
  #[doc = "source-name: EffectMaskRate"]
  pub unsafe fn set_effect_mask_rate(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EFFECT_MASK_RATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: FNumber"]
  pub const F_NUMBER_OFFSET: usize = 228;
  #[doc = "source-name: FNumber"]
  pub unsafe fn f_number(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::F_NUMBER_OFFSET).cast())
  }
  #[doc = "source-name: FNumber"]
  pub unsafe fn set_f_number(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::F_NUMBER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: FarBlurDistance"]
  pub const FAR_BLUR_DISTANCE_OFFSET: usize = 204;
  #[doc = "source-name: FarBlurDistance"]
  pub unsafe fn far_blur_distance(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAR_BLUR_DISTANCE_OFFSET).cast())
  }
  #[doc = "source-name: FarBlurDistance"]
  pub unsafe fn set_far_blur_distance(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FAR_BLUR_DISTANCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: FarBlurRate"]
  pub const FAR_BLUR_RATE_OFFSET: usize = 212;
  #[doc = "source-name: FarBlurRate"]
  pub unsafe fn far_blur_rate(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAR_BLUR_RATE_OFFSET).cast())
  }
  #[doc = "source-name: FarBlurRate"]
  pub unsafe fn set_far_blur_rate(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FAR_BLUR_RATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: FarFocusDistance"]
  pub const FAR_FOCUS_DISTANCE_OFFSET: usize = 200;
  #[doc = "source-name: FarFocusDistance"]
  pub unsafe fn far_focus_distance(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAR_FOCUS_DISTANCE_OFFSET).cast())
  }
  #[doc = "source-name: FarFocusDistance"]
  pub unsafe fn set_far_focus_distance(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FAR_FOCUS_DISTANCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: FocalLength"]
  pub const FOCAL_LENGTH_OFFSET: usize = 220;
  #[doc = "source-name: FocalLength"]
  pub unsafe fn focal_length(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOCAL_LENGTH_OFFSET).cast())
  }
  #[doc = "source-name: FocalLength"]
  pub unsafe fn set_focal_length(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FOCAL_LENGTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: FocusDistance"]
  pub const FOCUS_DISTANCE_OFFSET: usize = 224;
  #[doc = "source-name: FocusDistance"]
  pub unsafe fn focus_distance(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOCUS_DISTANCE_OFFSET).cast())
  }
  #[doc = "source-name: FocusDistance"]
  pub unsafe fn set_focus_distance(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FOCUS_DISTANCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: LutSamplerIndex"]
  pub const LUT_SAMPLER_INDEX_OFFSET: usize = 168;
  #[doc = "source-name: LutSamplerIndex"]
  pub unsafe fn lut_sampler_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LUT_SAMPLER_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: LutSamplerIndex"]
  pub unsafe fn set_lut_sampler_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LUT_SAMPLER_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: NearBlurRate"]
  pub const NEAR_BLUR_RATE_OFFSET: usize = 208;
  #[doc = "source-name: NearBlurRate"]
  pub unsafe fn near_blur_rate(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEAR_BLUR_RATE_OFFSET).cast())
  }
  #[doc = "source-name: NearBlurRate"]
  pub unsafe fn set_near_blur_rate(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NEAR_BLUR_RATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: NearFocusDistance"]
  pub const NEAR_FOCUS_DISTANCE_OFFSET: usize = 192;
  #[doc = "source-name: NearFocusDistance"]
  pub unsafe fn near_focus_distance(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEAR_FOCUS_DISTANCE_OFFSET).cast())
  }
  #[doc = "source-name: NearFocusDistance"]
  pub unsafe fn set_near_focus_distance(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NEAR_FOCUS_DISTANCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: NearPlane"]
  pub const NEAR_PLANE_OFFSET: usize = 196;
  #[doc = "source-name: NearPlane"]
  pub unsafe fn near_plane(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEAR_PLANE_OFFSET).cast())
  }
  #[doc = "source-name: NearPlane"]
  pub unsafe fn set_near_plane(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NEAR_PLANE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: PostEffectPart"]
  pub const POST_EFFECT_PART_OFFSET: usize = 0;
  #[doc = "source-name: PostEffectPart"]
  pub unsafe fn post_effect_part(&self) -> crate::native::client::graphics::post_effect::PostEffectPart {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POST_EFFECT_PART_OFFSET).cast())
  }
  #[doc = "source-name: PostEffectPart"]
  pub unsafe fn set_post_effect_part(&mut self, value: crate::native::client::graphics::post_effect::PostEffectPart) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::POST_EFFECT_PART_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: PreviousFrameWeight"]
  pub const PREVIOUS_FRAME_WEIGHT_OFFSET: usize = 236;
  #[doc = "source-name: PreviousFrameWeight"]
  pub unsafe fn previous_frame_weight(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PREVIOUS_FRAME_WEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: PreviousFrameWeight"]
  pub unsafe fn set_previous_frame_weight(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PREVIOUS_FRAME_WEIGHT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: PreviousRangeScale"]
  pub const PREVIOUS_RANGE_SCALE_OFFSET: usize = 240;
  #[doc = "source-name: PreviousRangeScale"]
  pub unsafe fn previous_range_scale(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PREVIOUS_RANGE_SCALE_OFFSET).cast())
  }
  #[doc = "source-name: PreviousRangeScale"]
  pub unsafe fn set_previous_range_scale(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PREVIOUS_RANGE_SCALE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: ResetHistory"]
  pub const RESET_HISTORY_OFFSET: usize = 244;
  #[doc = "source-name: ResetHistory"]
  pub unsafe fn reset_history(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESET_HISTORY_OFFSET).cast())
  }
  #[doc = "source-name: ResetHistory"]
  pub unsafe fn set_reset_history(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESET_HISTORY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: UseManualDepthOfField"]
  pub const USE_MANUAL_DEPTH_OF_FIELD_OFFSET: usize = 245;
  #[doc = "source-name: UseManualDepthOfField"]
  pub unsafe fn use_manual_depth_of_field(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::USE_MANUAL_DEPTH_OF_FIELD_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: UseManualDepthOfField"]
  pub unsafe fn set_use_manual_depth_of_field(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::USE_MANUAL_DEPTH_OF_FIELD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::graphics::post_effect::post_effect_depth_of_field_coc_lut_members::PostEffectDepthOfFieldCocLutVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::post_effect::post_effect_depth_of_field_coc_lut_members::PostEffectDepthOfFieldCocLutVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: WeightParameterIndex"]
  pub const WEIGHT_PARAMETER_INDEX_OFFSET: usize = 160;
  #[doc = "source-name: WeightParameterIndex"]
  pub unsafe fn weight_parameter_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEIGHT_PARAMETER_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: WeightParameterIndex"]
  pub unsafe fn set_weight_parameter_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WEIGHT_PARAMETER_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: PostEffectPart.ConstantBufferBindings"]
  pub const BASE_POST_EFFECT_PART_CONSTANT_BUFFER_BINDINGS_OFFSET: usize = 24;
  #[doc = "source-name: PostEffectPart.ConstantBufferBindings"]
  pub unsafe fn base_post_effect_part_constant_buffer_bindings_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_POST_EFFECT_PART_CONSTANT_BUFFER_BINDINGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: PostEffectPart.Flags"]
  pub const BASE_POST_EFFECT_PART_FLAGS_OFFSET: usize = 152;
  #[doc = "source-name: PostEffectPart.Flags"]
  pub unsafe fn base_post_effect_part_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_POST_EFFECT_PART_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: PostEffectPart.InputTexture"]
  pub const BASE_POST_EFFECT_PART_INPUT_TEXTURE_OFFSET: usize = 40;
  #[doc = "source-name: PostEffectPart.InputTexture"]
  pub unsafe fn base_post_effect_part_input_texture_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::kernel::Texture {
    (self as *const Self as *const u8)
      .add(Self::BASE_POST_EFFECT_PART_INPUT_TEXTURE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: PostEffectPart.OutputCount"]
  pub const BASE_POST_EFFECT_PART_OUTPUT_COUNT_OFFSET: usize = 142;
  #[doc = "source-name: PostEffectPart.OutputCount"]
  pub unsafe fn base_post_effect_part_output_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_POST_EFFECT_PART_OUTPUT_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: PostEffectPart.ParameterCount"]
  pub const BASE_POST_EFFECT_PART_PARAMETER_COUNT_OFFSET: usize = 140;
  #[doc = "source-name: PostEffectPart.ParameterCount"]
  pub unsafe fn base_post_effect_part_parameter_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_POST_EFFECT_PART_PARAMETER_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: PostEffectPart.ParameterData"]
  pub const BASE_POST_EFFECT_PART_PARAMETER_DATA_OFFSET: usize = 16;
  #[doc = "source-name: PostEffectPart.ParameterData"]
  pub unsafe fn base_post_effect_part_parameter_data_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_POST_EFFECT_PART_PARAMETER_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: PostEffectPart.PixelShader"]
  pub const BASE_POST_EFFECT_PART_PIXEL_SHADER_OFFSET: usize = 8;
  #[doc = "source-name: PostEffectPart.PixelShader"]
  pub unsafe fn base_post_effect_part_pixel_shader_ptr(
    &self
  ) -> *const *mut crate::native::client::system::resource::handle::ShaderCodeResourceHandle {
    (self as *const Self as *const u8)
      .add(Self::BASE_POST_EFFECT_PART_PIXEL_SHADER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: PostEffectPart.SamplerBindings"]
  pub const BASE_POST_EFFECT_PART_SAMPLER_BINDINGS_OFFSET: usize = 32;
  #[doc = "source-name: PostEffectPart.SamplerBindings"]
  pub unsafe fn base_post_effect_part_sampler_bindings_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_POST_EFFECT_PART_SAMPLER_BINDINGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: PostEffectPart.SamplerCount"]
  pub const BASE_POST_EFFECT_PART_SAMPLER_COUNT_OFFSET: usize = 141;
  #[doc = "source-name: PostEffectPart.SamplerCount"]
  pub unsafe fn base_post_effect_part_sampler_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_POST_EFFECT_PART_SAMPLER_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: PostEffectPart.VertexShaderIndex"]
  pub const BASE_POST_EFFECT_PART_VERTEX_SHADER_INDEX_OFFSET: usize = 148;
  #[doc = "source-name: PostEffectPart.VertexShaderIndex"]
  pub unsafe fn base_post_effect_part_vertex_shader_index_ptr(&self) -> *const i8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_POST_EFFECT_PART_VERTEX_SHADER_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: PostEffectPart.VirtualTable"]
  pub const BASE_POST_EFFECT_PART_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: PostEffectPart.VirtualTable"]
  pub unsafe fn base_post_effect_part_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::post_effect::post_effect_part_members::PostEffectPartVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_POST_EFFECT_PART_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectDepthOfFieldCocLut {
  #[doc = "source-name: PostEffectPart._outputTextures"]
  pub const BASE_POST_EFFECT_PART__OUTPUT_TEXTURES_OFFSET: usize = 56;
  #[doc = "source-name: PostEffectPart._outputTextures"]
  pub unsafe fn base_post_effect_part__output_textures_ptr(
    &self
  ) -> *const [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 5] {
    (self as *const Self as *const u8)
      .add(Self::BASE_POST_EFFECT_PART__OUTPUT_TEXTURES_OFFSET)
      .cast()
  }
}
