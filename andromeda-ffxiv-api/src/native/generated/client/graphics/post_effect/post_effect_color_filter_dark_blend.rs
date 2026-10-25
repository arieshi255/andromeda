// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PostEffectColorFilterDarkBlend {
  pub __storage: [u8; 208]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectColorFilterDarkBlend {
  #[doc = "source-name: DarkMatrixParameterIndex"]
  pub const DARK_MATRIX_PARAMETER_INDEX_OFFSET: usize = 200;
  #[doc = "source-name: DarkMatrixParameterIndex"]
  pub unsafe fn dark_matrix_parameter_index(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DARK_MATRIX_PARAMETER_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DarkMatrixParameterIndex"]
  pub unsafe fn set_dark_matrix_parameter_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DARK_MATRIX_PARAMETER_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectColorFilterDarkBlend {
  #[doc = "source-name: DarkParameterIndex"]
  pub const DARK_PARAMETER_INDEX_OFFSET: usize = 204;
  #[doc = "source-name: DarkParameterIndex"]
  pub unsafe fn dark_parameter_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DARK_PARAMETER_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: DarkParameterIndex"]
  pub unsafe fn set_dark_parameter_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DARK_PARAMETER_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectColorFilterDarkBlend {
  #[doc = "source-name: LutIndex"]
  pub const LUT_INDEX_OFFSET: usize = 184;
  #[doc = "source-name: LutIndex"]
  pub unsafe fn lut_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LUT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: LutIndex"]
  pub unsafe fn set_lut_index(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LUT_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectColorFilterDarkBlend {
  #[doc = "source-name: LutParameterIndex"]
  pub const LUT_PARAMETER_INDEX_OFFSET: usize = 192;
  #[doc = "source-name: LutParameterIndex"]
  pub unsafe fn lut_parameter_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LUT_PARAMETER_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: LutParameterIndex"]
  pub unsafe fn set_lut_parameter_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LUT_PARAMETER_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectColorFilterDarkBlend {
  #[doc = "source-name: LutSamplerIndex"]
  pub const LUT_SAMPLER_INDEX_OFFSET: usize = 196;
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
impl PostEffectColorFilterDarkBlend {
  #[doc = "source-name: MatrixParameterIndex"]
  pub const MATRIX_PARAMETER_INDEX_OFFSET: usize = 188;
  #[doc = "source-name: MatrixParameterIndex"]
  pub unsafe fn matrix_parameter_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATRIX_PARAMETER_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: MatrixParameterIndex"]
  pub unsafe fn set_matrix_parameter_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MATRIX_PARAMETER_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectColorFilterDarkBlend {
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
impl PostEffectColorFilterDarkBlend {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::graphics::post_effect::post_effect_color_filter_dark_blend_members::PostEffectColorFilterDarkBlendVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::post_effect::post_effect_color_filter_dark_blend_members::PostEffectColorFilterDarkBlendVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectColorFilterDarkBlend {
  #[doc = "source-name: _lutTextures"]
  pub const _LUT_TEXTURES_OFFSET: usize = 160;
  #[doc = "source-name: _lutTextures"]
  pub unsafe fn _lut_textures(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LUT_TEXTURES_OFFSET).cast())
  }
  #[doc = "source-name: _lutTextures"]
  pub unsafe fn set__lut_textures(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture; 3]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_LUT_TEXTURES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectColorFilterDarkBlend {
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
impl PostEffectColorFilterDarkBlend {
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
impl PostEffectColorFilterDarkBlend {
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
impl PostEffectColorFilterDarkBlend {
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
impl PostEffectColorFilterDarkBlend {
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
impl PostEffectColorFilterDarkBlend {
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
impl PostEffectColorFilterDarkBlend {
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
impl PostEffectColorFilterDarkBlend {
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
impl PostEffectColorFilterDarkBlend {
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
impl PostEffectColorFilterDarkBlend {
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
impl PostEffectColorFilterDarkBlend {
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
impl PostEffectColorFilterDarkBlend {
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

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::post_effect::PostEffectColorFilterDarkBlend {
  /// source-name: UpdateLut
  /// Generated native callable for UpdateLut.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_lut_c36c0f1cce<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c36c0f1ccec7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}