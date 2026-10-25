// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RenderTargetManager {
  pub __storage: [u8; 1856]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: DepthHistory0"]
  pub const DEPTH_HISTORY0_OFFSET: usize = 1528;
  #[doc = "source-name: DepthHistory0"]
  pub unsafe fn depth_history0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_HISTORY0_OFFSET).cast())
  }
  #[doc = "source-name: DepthHistory0"]
  pub unsafe fn set_depth_history0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DEPTH_HISTORY0_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: DepthHistory1"]
  pub const DEPTH_HISTORY1_OFFSET: usize = 1536;
  #[doc = "source-name: DepthHistory1"]
  pub unsafe fn depth_history1(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_HISTORY1_OFFSET).cast())
  }
  #[doc = "source-name: DepthHistory1"]
  pub unsafe fn set_depth_history1(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DEPTH_HISTORY1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: DepthOfFieldCocLut"]
  pub const DEPTH_OF_FIELD_COC_LUT_OFFSET: usize = 1656;
  #[doc = "source-name: DepthOfFieldCocLut"]
  pub unsafe fn depth_of_field_coc_lut(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_OF_FIELD_COC_LUT_OFFSET).cast())
  }
  #[doc = "source-name: DepthOfFieldCocLut"]
  pub unsafe fn set_depth_of_field_coc_lut(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_OF_FIELD_COC_LUT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: DepthOfFieldEffectMask"]
  pub const DEPTH_OF_FIELD_EFFECT_MASK_OFFSET: usize = 1664;
  #[doc = "source-name: DepthOfFieldEffectMask"]
  pub unsafe fn depth_of_field_effect_mask(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DEPTH_OF_FIELD_EFFECT_MASK_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DepthOfFieldEffectMask"]
  pub unsafe fn set_depth_of_field_effect_mask(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::Texture
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_OF_FIELD_EFFECT_MASK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: DepthOfFieldSource0"]
  pub const DEPTH_OF_FIELD_SOURCE0_OFFSET: usize = 1640;
  #[doc = "source-name: DepthOfFieldSource0"]
  pub unsafe fn depth_of_field_source0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_OF_FIELD_SOURCE0_OFFSET).cast())
  }
  #[doc = "source-name: DepthOfFieldSource0"]
  pub unsafe fn set_depth_of_field_source0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_OF_FIELD_SOURCE0_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: DepthOfFieldSource1"]
  pub const DEPTH_OF_FIELD_SOURCE1_OFFSET: usize = 1648;
  #[doc = "source-name: DepthOfFieldSource1"]
  pub unsafe fn depth_of_field_source1(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_OF_FIELD_SOURCE1_OFFSET).cast())
  }
  #[doc = "source-name: DepthOfFieldSource1"]
  pub unsafe fn set_depth_of_field_source1(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_OF_FIELD_SOURCE1_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: DepthOfFieldSourceIndex"]
  pub const DEPTH_OF_FIELD_SOURCE_INDEX_OFFSET: usize = 1118;
  #[doc = "source-name: DepthOfFieldSourceIndex"]
  pub unsafe fn depth_of_field_source_index(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DEPTH_OF_FIELD_SOURCE_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DepthOfFieldSourceIndex"]
  pub unsafe fn set_depth_of_field_source_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_OF_FIELD_SOURCE_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: DepthStencil"]
  pub const DEPTH_STENCIL_OFFSET: usize = 112;
  #[doc = "source-name: DepthStencil"]
  pub unsafe fn depth_stencil(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_STENCIL_OFFSET).cast())
  }
  #[doc = "source-name: DepthStencil"]
  pub unsafe fn set_depth_stencil(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DEPTH_STENCIL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: FarShadowMap_Height"]
  pub const FAR_SHADOW_MAP_HEIGHT_OFFSET: usize = 1092;
  #[doc = "source-name: FarShadowMap_Height"]
  pub unsafe fn far_shadow_map_height(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAR_SHADOW_MAP_HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: FarShadowMap_Height"]
  pub unsafe fn set_far_shadow_map_height(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FAR_SHADOW_MAP_HEIGHT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: FarShadowMap_Width"]
  pub const FAR_SHADOW_MAP_WIDTH_OFFSET: usize = 1088;
  #[doc = "source-name: FarShadowMap_Width"]
  pub unsafe fn far_shadow_map_width(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAR_SHADOW_MAP_WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: FarShadowMap_Width"]
  pub unsafe fn set_far_shadow_map_width(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FAR_SHADOW_MAP_WIDTH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: FrametimeAverage"]
  pub const FRAMETIME_AVERAGE_OFFSET: usize = 1808;
  #[doc = "source-name: FrametimeAverage"]
  pub unsafe fn frametime_average(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FRAMETIME_AVERAGE_OFFSET).cast())
  }
  #[doc = "source-name: FrametimeAverage"]
  pub unsafe fn set_frametime_average(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FRAMETIME_AVERAGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: GraphicsRezoScale"]
  pub const GRAPHICS_REZO_SCALE_OFFSET: usize = 1824;
  #[doc = "source-name: GraphicsRezoScale"]
  pub unsafe fn graphics_rezo_scale(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRAPHICS_REZO_SCALE_OFFSET).cast())
  }
  #[doc = "source-name: GraphicsRezoScale"]
  pub unsafe fn set_graphics_rezo_scale(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GRAPHICS_REZO_SCALE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: GraphicsRezoScaleY"]
  pub const GRAPHICS_REZO_SCALE_Y_OFFSET: usize = 1828;
  #[doc = "source-name: GraphicsRezoScaleY"]
  pub unsafe fn graphics_rezo_scale_y(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRAPHICS_REZO_SCALE_Y_OFFSET).cast())
  }
  #[doc = "source-name: GraphicsRezoScaleY"]
  pub unsafe fn set_graphics_rezo_scale_y(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GRAPHICS_REZO_SCALE_Y_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: LightDiffuse"]
  pub const LIGHT_DIFFUSE_OFFSET: usize = 88;
  #[doc = "source-name: LightDiffuse"]
  pub unsafe fn light_diffuse(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIGHT_DIFFUSE_OFFSET).cast())
  }
  #[doc = "source-name: LightDiffuse"]
  pub unsafe fn set_light_diffuse(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LIGHT_DIFFUSE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: LightSpecular"]
  pub const LIGHT_SPECULAR_OFFSET: usize = 96;
  #[doc = "source-name: LightSpecular"]
  pub unsafe fn light_specular(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIGHT_SPECULAR_OFFSET).cast())
  }
  #[doc = "source-name: LightSpecular"]
  pub unsafe fn set_light_specular(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LIGHT_SPECULAR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: NearShadowMap_Height"]
  pub const NEAR_SHADOW_MAP_HEIGHT_OFFSET: usize = 1084;
  #[doc = "source-name: NearShadowMap_Height"]
  pub unsafe fn near_shadow_map_height(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEAR_SHADOW_MAP_HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: NearShadowMap_Height"]
  pub unsafe fn set_near_shadow_map_height(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NEAR_SHADOW_MAP_HEIGHT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: NearShadowMap_Width"]
  pub const NEAR_SHADOW_MAP_WIDTH_OFFSET: usize = 1080;
  #[doc = "source-name: NearShadowMap_Width"]
  pub unsafe fn near_shadow_map_width(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEAR_SHADOW_MAP_WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: NearShadowMap_Width"]
  pub unsafe fn set_near_shadow_map_width(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NEAR_SHADOW_MAP_WIDTH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Notifier"]
  pub const NOTIFIER_OFFSET: usize = 0;
  #[doc = "source-name: Notifier"]
  pub unsafe fn notifier(&self) -> crate::native::client::graphics::kernel::Notifier {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NOTIFIER_OFFSET).cast())
  }
  #[doc = "source-name: Notifier"]
  pub unsafe fn set_notifier(&mut self, value: crate::native::client::graphics::kernel::Notifier) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NOTIFIER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Resolution_Height"]
  pub const RESOLUTION_HEIGHT_OFFSET: usize = 1068;
  #[doc = "source-name: Resolution_Height"]
  pub unsafe fn resolution_height(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESOLUTION_HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: Resolution_Height"]
  pub unsafe fn set_resolution_height(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESOLUTION_HEIGHT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Resolution_Width"]
  pub const RESOLUTION_WIDTH_OFFSET: usize = 1064;
  #[doc = "source-name: Resolution_Width"]
  pub unsafe fn resolution_width(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESOLUTION_WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: Resolution_Width"]
  pub unsafe fn set_resolution_width(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESOLUTION_WIDTH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: SemitransparentLightDiffuse"]
  pub const SEMITRANSPARENT_LIGHT_DIFFUSE_OFFSET: usize = 208;
  #[doc = "source-name: SemitransparentLightDiffuse"]
  pub unsafe fn semitransparent_light_diffuse(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SEMITRANSPARENT_LIGHT_DIFFUSE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SemitransparentLightDiffuse"]
  pub unsafe fn set_semitransparent_light_diffuse(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::Texture
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SEMITRANSPARENT_LIGHT_DIFFUSE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: SemitransparentLightSpecular"]
  pub const SEMITRANSPARENT_LIGHT_SPECULAR_OFFSET: usize = 216;
  #[doc = "source-name: SemitransparentLightSpecular"]
  pub unsafe fn semitransparent_light_specular(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SEMITRANSPARENT_LIGHT_SPECULAR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SemitransparentLightSpecular"]
  pub unsafe fn set_semitransparent_light_specular(
    &mut self,
    value: *mut crate::native::client::graphics::kernel::Texture
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SEMITRANSPARENT_LIGHT_SPECULAR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: SemitransparentShadow"]
  pub const SEMITRANSPARENT_SHADOW_OFFSET: usize = 200;
  #[doc = "source-name: SemitransparentShadow"]
  pub unsafe fn semitransparent_shadow(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEMITRANSPARENT_SHADOW_OFFSET).cast())
  }
  #[doc = "source-name: SemitransparentShadow"]
  pub unsafe fn set_semitransparent_shadow(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SEMITRANSPARENT_SHADOW_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Shadow"]
  pub const SHADOW_OFFSET: usize = 80;
  #[doc = "source-name: Shadow"]
  pub unsafe fn shadow(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHADOW_OFFSET).cast())
  }
  #[doc = "source-name: Shadow"]
  pub unsafe fn set_shadow(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHADOW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: ShadowMap_Height"]
  pub const SHADOW_MAP_HEIGHT_OFFSET: usize = 1076;
  #[doc = "source-name: ShadowMap_Height"]
  pub unsafe fn shadow_map_height(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHADOW_MAP_HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: ShadowMap_Height"]
  pub unsafe fn set_shadow_map_height(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHADOW_MAP_HEIGHT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: ShadowMap_Width"]
  pub const SHADOW_MAP_WIDTH_OFFSET: usize = 1072;
  #[doc = "source-name: ShadowMap_Width"]
  pub unsafe fn shadow_map_width(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHADOW_MAP_WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: ShadowMap_Width"]
  pub unsafe fn set_shadow_map_width(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHADOW_MAP_WIDTH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: SwapChainBackBuffer"]
  pub const SWAP_CHAIN_BACK_BUFFER_OFFSET: usize = 1392;
  #[doc = "source-name: SwapChainBackBuffer"]
  pub unsafe fn swap_chain_back_buffer(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SWAP_CHAIN_BACK_BUFFER_OFFSET).cast())
  }
  #[doc = "source-name: SwapChainBackBuffer"]
  pub unsafe fn set_swap_chain_back_buffer(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SWAP_CHAIN_BACK_BUFFER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: SwapChainDepthStencil"]
  pub const SWAP_CHAIN_DEPTH_STENCIL_OFFSET: usize = 1400;
  #[doc = "source-name: SwapChainDepthStencil"]
  pub unsafe fn swap_chain_depth_stencil(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SWAP_CHAIN_DEPTH_STENCIL_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SwapChainDepthStencil"]
  pub unsafe fn set_swap_chain_depth_stencil(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SWAP_CHAIN_DEPTH_STENCIL_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: ToneAdjustSource"]
  pub const TONE_ADJUST_SOURCE_OFFSET: usize = 880;
  #[doc = "source-name: ToneAdjustSource"]
  pub unsafe fn tone_adjust_source(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TONE_ADJUST_SOURCE_OFFSET).cast())
  }
  #[doc = "source-name: ToneAdjustSource"]
  pub unsafe fn set_tone_adjust_source(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TONE_ADJUST_SOURCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk100"]
  pub const UNK100_OFFSET: usize = 256;
  #[doc = "source-name: Unk100"]
  pub unsafe fn unk100(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK100_OFFSET).cast())
  }
  #[doc = "source-name: Unk100"]
  pub unsafe fn set_unk100(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK100_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk108"]
  pub const UNK108_OFFSET: usize = 264;
  #[doc = "source-name: Unk108"]
  pub unsafe fn unk108(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK108_OFFSET).cast())
  }
  #[doc = "source-name: Unk108"]
  pub unsafe fn set_unk108(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK108_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk118"]
  pub const UNK118_OFFSET: usize = 280;
  #[doc = "source-name: Unk118"]
  pub unsafe fn unk118(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK118_OFFSET).cast())
  }
  #[doc = "source-name: Unk118"]
  pub unsafe fn set_unk118(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK118_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk120"]
  pub const UNK120_OFFSET: usize = 288;
  #[doc = "source-name: Unk120"]
  pub unsafe fn unk120(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK120_OFFSET).cast())
  }
  #[doc = "source-name: Unk120"]
  pub unsafe fn set_unk120(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK120_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk128"]
  pub const UNK128_OFFSET: usize = 296;
  #[doc = "source-name: Unk128"]
  pub unsafe fn unk128(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK128_OFFSET).cast())
  }
  #[doc = "source-name: Unk128"]
  pub unsafe fn set_unk128(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK128_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk130"]
  pub const UNK130_OFFSET: usize = 304;
  #[doc = "source-name: Unk130"]
  pub unsafe fn unk130(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK130_OFFSET).cast())
  }
  #[doc = "source-name: Unk130"]
  pub unsafe fn set_unk130(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK130_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk138"]
  pub const UNK138_OFFSET: usize = 312;
  #[doc = "source-name: Unk138"]
  pub unsafe fn unk138(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK138_OFFSET).cast())
  }
  #[doc = "source-name: Unk138"]
  pub unsafe fn set_unk138(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK138_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk140"]
  pub const UNK140_OFFSET: usize = 320;
  #[doc = "source-name: Unk140"]
  pub unsafe fn unk140(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK140_OFFSET).cast())
  }
  #[doc = "source-name: Unk140"]
  pub unsafe fn set_unk140(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK140_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk148"]
  pub const UNK148_OFFSET: usize = 328;
  #[doc = "source-name: Unk148"]
  pub unsafe fn unk148(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK148_OFFSET).cast())
  }
  #[doc = "source-name: Unk148"]
  pub unsafe fn set_unk148(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK148_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk150"]
  pub const UNK150_OFFSET: usize = 336;
  #[doc = "source-name: Unk150"]
  pub unsafe fn unk150(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK150_OFFSET).cast())
  }
  #[doc = "source-name: Unk150"]
  pub unsafe fn set_unk150(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK150_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk158"]
  pub const UNK158_OFFSET: usize = 344;
  #[doc = "source-name: Unk158"]
  pub unsafe fn unk158(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK158_OFFSET).cast())
  }
  #[doc = "source-name: Unk158"]
  pub unsafe fn set_unk158(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK158_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk180"]
  pub const UNK180_OFFSET: usize = 384;
  #[doc = "source-name: Unk180"]
  pub unsafe fn unk180(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK180_OFFSET).cast())
  }
  #[doc = "source-name: Unk180"]
  pub unsafe fn set_unk180(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK180_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk228"]
  pub const UNK228_OFFSET: usize = 552;
  #[doc = "source-name: Unk228"]
  pub unsafe fn unk228(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK228_OFFSET).cast())
  }
  #[doc = "source-name: Unk228"]
  pub unsafe fn set_unk228(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK228_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk250"]
  pub const UNK250_OFFSET: usize = 592;
  #[doc = "source-name: Unk250"]
  pub unsafe fn unk250(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK250_OFFSET).cast())
  }
  #[doc = "source-name: Unk250"]
  pub unsafe fn set_unk250(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK250_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk258"]
  pub const UNK258_OFFSET: usize = 600;
  #[doc = "source-name: Unk258"]
  pub unsafe fn unk258(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK258_OFFSET).cast())
  }
  #[doc = "source-name: Unk258"]
  pub unsafe fn set_unk258(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK258_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk260"]
  pub const UNK260_OFFSET: usize = 608;
  #[doc = "source-name: Unk260"]
  pub unsafe fn unk260(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK260_OFFSET).cast())
  }
  #[doc = "source-name: Unk260"]
  pub unsafe fn set_unk260(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK260_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk268"]
  pub const UNK268_OFFSET: usize = 616;
  #[doc = "source-name: Unk268"]
  pub unsafe fn unk268(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK268_OFFSET).cast())
  }
  #[doc = "source-name: Unk268"]
  pub unsafe fn set_unk268(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK268_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk270"]
  pub const UNK270_OFFSET: usize = 624;
  #[doc = "source-name: Unk270"]
  pub unsafe fn unk270(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK270_OFFSET).cast())
  }
  #[doc = "source-name: Unk270"]
  pub unsafe fn set_unk270(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK270_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk278"]
  pub const UNK278_OFFSET: usize = 632;
  #[doc = "source-name: Unk278"]
  pub unsafe fn unk278(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK278_OFFSET).cast())
  }
  #[doc = "source-name: Unk278"]
  pub unsafe fn set_unk278(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK278_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk280"]
  pub const UNK280_OFFSET: usize = 640;
  #[doc = "source-name: Unk280"]
  pub unsafe fn unk280(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK280_OFFSET).cast())
  }
  #[doc = "source-name: Unk280"]
  pub unsafe fn set_unk280(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK280_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk288"]
  pub const UNK288_OFFSET: usize = 648;
  #[doc = "source-name: Unk288"]
  pub unsafe fn unk288(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK288_OFFSET).cast())
  }
  #[doc = "source-name: Unk288"]
  pub unsafe fn set_unk288(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK288_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk290"]
  pub const UNK290_OFFSET: usize = 656;
  #[doc = "source-name: Unk290"]
  pub unsafe fn unk290(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK290_OFFSET).cast())
  }
  #[doc = "source-name: Unk290"]
  pub unsafe fn set_unk290(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK290_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk298"]
  pub const UNK298_OFFSET: usize = 664;
  #[doc = "source-name: Unk298"]
  pub unsafe fn unk298(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK298_OFFSET).cast())
  }
  #[doc = "source-name: Unk298"]
  pub unsafe fn set_unk298(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK298_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk330"]
  pub const UNK330_OFFSET: usize = 816;
  #[doc = "source-name: Unk330"]
  pub unsafe fn unk330(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK330_OFFSET).cast())
  }
  #[doc = "source-name: Unk330"]
  pub unsafe fn set_unk330(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK330_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk338"]
  pub const UNK338_OFFSET: usize = 824;
  #[doc = "source-name: Unk338"]
  pub unsafe fn unk338(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK338_OFFSET).cast())
  }
  #[doc = "source-name: Unk338"]
  pub unsafe fn set_unk338(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK338_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk340"]
  pub const UNK340_OFFSET: usize = 832;
  #[doc = "source-name: Unk340"]
  pub unsafe fn unk340(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK340_OFFSET).cast())
  }
  #[doc = "source-name: Unk340"]
  pub unsafe fn set_unk340(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK340_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk348"]
  pub const UNK348_OFFSET: usize = 840;
  #[doc = "source-name: Unk348"]
  pub unsafe fn unk348(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK348_OFFSET).cast())
  }
  #[doc = "source-name: Unk348"]
  pub unsafe fn set_unk348(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK348_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk350"]
  pub const UNK350_OFFSET: usize = 848;
  #[doc = "source-name: Unk350"]
  pub unsafe fn unk350(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK350_OFFSET).cast())
  }
  #[doc = "source-name: Unk350"]
  pub unsafe fn set_unk350(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK350_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk358"]
  pub const UNK358_OFFSET: usize = 856;
  #[doc = "source-name: Unk358"]
  pub unsafe fn unk358(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK358_OFFSET).cast())
  }
  #[doc = "source-name: Unk358"]
  pub unsafe fn set_unk358(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK358_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk360"]
  pub const UNK360_OFFSET: usize = 864;
  #[doc = "source-name: Unk360"]
  pub unsafe fn unk360(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK360_OFFSET).cast())
  }
  #[doc = "source-name: Unk360"]
  pub unsafe fn set_unk360(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK360_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk368"]
  pub const UNK368_OFFSET: usize = 872;
  #[doc = "source-name: Unk368"]
  pub unsafe fn unk368(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK368_OFFSET).cast())
  }
  #[doc = "source-name: Unk368"]
  pub unsafe fn set_unk368(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK368_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk3A0"]
  pub const UNK3A0_OFFSET: usize = 928;
  #[doc = "source-name: Unk3A0"]
  pub unsafe fn unk3a0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK3A0_OFFSET).cast())
  }
  #[doc = "source-name: Unk3A0"]
  pub unsafe fn set_unk3a0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK3A0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk3A8"]
  pub const UNK3A8_OFFSET: usize = 936;
  #[doc = "source-name: Unk3A8"]
  pub unsafe fn unk3a8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK3A8_OFFSET).cast())
  }
  #[doc = "source-name: Unk3A8"]
  pub unsafe fn set_unk3a8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK3A8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk3B0"]
  pub const UNK3B0_OFFSET: usize = 944;
  #[doc = "source-name: Unk3B0"]
  pub unsafe fn unk3b0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK3B0_OFFSET).cast())
  }
  #[doc = "source-name: Unk3B0"]
  pub unsafe fn set_unk3b0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK3B0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk3B8"]
  pub const UNK3B8_OFFSET: usize = 952;
  #[doc = "source-name: Unk3B8"]
  pub unsafe fn unk3b8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK3B8_OFFSET).cast())
  }
  #[doc = "source-name: Unk3B8"]
  pub unsafe fn set_unk3b8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK3B8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk3C0"]
  pub const UNK3C0_OFFSET: usize = 960;
  #[doc = "source-name: Unk3C0"]
  pub unsafe fn unk3c0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK3C0_OFFSET).cast())
  }
  #[doc = "source-name: Unk3C0"]
  pub unsafe fn set_unk3c0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK3C0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk3C8"]
  pub const UNK3C8_OFFSET: usize = 968;
  #[doc = "source-name: Unk3C8"]
  pub unsafe fn unk3c8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK3C8_OFFSET).cast())
  }
  #[doc = "source-name: Unk3C8"]
  pub unsafe fn set_unk3c8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK3C8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk3D0"]
  pub const UNK3D0_OFFSET: usize = 976;
  #[doc = "source-name: Unk3D0"]
  pub unsafe fn unk3d0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK3D0_OFFSET).cast())
  }
  #[doc = "source-name: Unk3D0"]
  pub unsafe fn set_unk3d0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK3D0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk3D8"]
  pub const UNK3D8_OFFSET: usize = 984;
  #[doc = "source-name: Unk3D8"]
  pub unsafe fn unk3d8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK3D8_OFFSET).cast())
  }
  #[doc = "source-name: Unk3D8"]
  pub unsafe fn set_unk3d8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK3D8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk3E0"]
  pub const UNK3E0_OFFSET: usize = 992;
  #[doc = "source-name: Unk3E0"]
  pub unsafe fn unk3e0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK3E0_OFFSET).cast())
  }
  #[doc = "source-name: Unk3E0"]
  pub unsafe fn set_unk3e0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK3E0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk420"]
  pub const UNK420_OFFSET: usize = 1056;
  #[doc = "source-name: Unk420"]
  pub unsafe fn unk420(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK420_OFFSET).cast())
  }
  #[doc = "source-name: Unk420"]
  pub unsafe fn set_unk420(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK420_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk48"]
  pub const UNK48_OFFSET: usize = 72;
  #[doc = "source-name: Unk48"]
  pub unsafe fn unk48(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK48_OFFSET).cast())
  }
  #[doc = "source-name: Unk48"]
  pub unsafe fn set_unk48(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK48_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk4A8"]
  pub const UNK4A8_OFFSET: usize = 1192;
  #[doc = "source-name: Unk4A8"]
  pub unsafe fn unk4a8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK4A8_OFFSET).cast())
  }
  #[doc = "source-name: Unk4A8"]
  pub unsafe fn set_unk4a8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK4A8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk4B0"]
  pub const UNK4B0_OFFSET: usize = 1200;
  #[doc = "source-name: Unk4B0"]
  pub unsafe fn unk4b0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK4B0_OFFSET).cast())
  }
  #[doc = "source-name: Unk4B0"]
  pub unsafe fn set_unk4b0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK4B0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk4C0"]
  pub const UNK4C0_OFFSET: usize = 1216;
  #[doc = "source-name: Unk4C0"]
  pub unsafe fn unk4c0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK4C0_OFFSET).cast())
  }
  #[doc = "source-name: Unk4C0"]
  pub unsafe fn set_unk4c0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK4C0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk4C8"]
  pub const UNK4C8_OFFSET: usize = 1224;
  #[doc = "source-name: Unk4C8"]
  pub unsafe fn unk4c8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK4C8_OFFSET).cast())
  }
  #[doc = "source-name: Unk4C8"]
  pub unsafe fn set_unk4c8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK4C8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk4D0"]
  pub const UNK4D0_OFFSET: usize = 1232;
  #[doc = "source-name: Unk4D0"]
  pub unsafe fn unk4d0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK4D0_OFFSET).cast())
  }
  #[doc = "source-name: Unk4D0"]
  pub unsafe fn set_unk4d0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK4D0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk4D8"]
  pub const UNK4D8_OFFSET: usize = 1240;
  #[doc = "source-name: Unk4D8"]
  pub unsafe fn unk4d8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK4D8_OFFSET).cast())
  }
  #[doc = "source-name: Unk4D8"]
  pub unsafe fn set_unk4d8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK4D8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk4E0"]
  pub const UNK4E0_OFFSET: usize = 1248;
  #[doc = "source-name: Unk4E0"]
  pub unsafe fn unk4e0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK4E0_OFFSET).cast())
  }
  #[doc = "source-name: Unk4E0"]
  pub unsafe fn set_unk4e0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK4E0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk4E8"]
  pub const UNK4E8_OFFSET: usize = 1256;
  #[doc = "source-name: Unk4E8"]
  pub unsafe fn unk4e8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK4E8_OFFSET).cast())
  }
  #[doc = "source-name: Unk4E8"]
  pub unsafe fn set_unk4e8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK4E8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk528"]
  pub const UNK528_OFFSET: usize = 1320;
  #[doc = "source-name: Unk528"]
  pub unsafe fn unk528(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK528_OFFSET).cast())
  }
  #[doc = "source-name: Unk528"]
  pub unsafe fn set_unk528(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK528_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk530"]
  pub const UNK530_OFFSET: usize = 1328;
  #[doc = "source-name: Unk530"]
  pub unsafe fn unk530(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK530_OFFSET).cast())
  }
  #[doc = "source-name: Unk530"]
  pub unsafe fn set_unk530(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK530_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk540"]
  pub const UNK540_OFFSET: usize = 1344;
  #[doc = "source-name: Unk540"]
  pub unsafe fn unk540(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK540_OFFSET).cast())
  }
  #[doc = "source-name: Unk540"]
  pub unsafe fn set_unk540(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK540_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk548"]
  pub const UNK548_OFFSET: usize = 1352;
  #[doc = "source-name: Unk548"]
  pub unsafe fn unk548(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK548_OFFSET).cast())
  }
  #[doc = "source-name: Unk548"]
  pub unsafe fn set_unk548(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK548_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk550"]
  pub const UNK550_OFFSET: usize = 1360;
  #[doc = "source-name: Unk550"]
  pub unsafe fn unk550(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK550_OFFSET).cast())
  }
  #[doc = "source-name: Unk550"]
  pub unsafe fn set_unk550(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK550_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk558"]
  pub const UNK558_OFFSET: usize = 1368;
  #[doc = "source-name: Unk558"]
  pub unsafe fn unk558(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK558_OFFSET).cast())
  }
  #[doc = "source-name: Unk558"]
  pub unsafe fn set_unk558(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK558_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk560"]
  pub const UNK560_OFFSET: usize = 1376;
  #[doc = "source-name: Unk560"]
  pub unsafe fn unk560(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK560_OFFSET).cast())
  }
  #[doc = "source-name: Unk560"]
  pub unsafe fn set_unk560(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK560_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk568"]
  pub const UNK568_OFFSET: usize = 1384;
  #[doc = "source-name: Unk568"]
  pub unsafe fn unk568(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK568_OFFSET).cast())
  }
  #[doc = "source-name: Unk568"]
  pub unsafe fn set_unk568(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK568_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk580"]
  pub const UNK580_OFFSET: usize = 1408;
  #[doc = "source-name: Unk580"]
  pub unsafe fn unk580(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK580_OFFSET).cast())
  }
  #[doc = "source-name: Unk580"]
  pub unsafe fn set_unk580(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK580_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk588"]
  pub const UNK588_OFFSET: usize = 1416;
  #[doc = "source-name: Unk588"]
  pub unsafe fn unk588(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK588_OFFSET).cast())
  }
  #[doc = "source-name: Unk588"]
  pub unsafe fn set_unk588(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK588_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk590"]
  pub const UNK590_OFFSET: usize = 1424;
  #[doc = "source-name: Unk590"]
  pub unsafe fn unk590(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK590_OFFSET).cast())
  }
  #[doc = "source-name: Unk590"]
  pub unsafe fn set_unk590(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK590_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk598"]
  pub const UNK598_OFFSET: usize = 1432;
  #[doc = "source-name: Unk598"]
  pub unsafe fn unk598(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK598_OFFSET).cast())
  }
  #[doc = "source-name: Unk598"]
  pub unsafe fn set_unk598(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK598_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk5A0"]
  pub const UNK5A0_OFFSET: usize = 1440;
  #[doc = "source-name: Unk5A0"]
  pub unsafe fn unk5a0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK5A0_OFFSET).cast())
  }
  #[doc = "source-name: Unk5A0"]
  pub unsafe fn set_unk5a0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK5A0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk5A8"]
  pub const UNK5A8_OFFSET: usize = 1448;
  #[doc = "source-name: Unk5A8"]
  pub unsafe fn unk5a8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK5A8_OFFSET).cast())
  }
  #[doc = "source-name: Unk5A8"]
  pub unsafe fn set_unk5a8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK5A8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk5B0"]
  pub const UNK5B0_OFFSET: usize = 1456;
  #[doc = "source-name: Unk5B0"]
  pub unsafe fn unk5b0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK5B0_OFFSET).cast())
  }
  #[doc = "source-name: Unk5B0"]
  pub unsafe fn set_unk5b0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK5B0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk5B8"]
  pub const UNK5B8_OFFSET: usize = 1464;
  #[doc = "source-name: Unk5B8"]
  pub unsafe fn unk5b8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK5B8_OFFSET).cast())
  }
  #[doc = "source-name: Unk5B8"]
  pub unsafe fn set_unk5b8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK5B8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk5C0"]
  pub const UNK5C0_OFFSET: usize = 1472;
  #[doc = "source-name: Unk5C0"]
  pub unsafe fn unk5c0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK5C0_OFFSET).cast())
  }
  #[doc = "source-name: Unk5C0"]
  pub unsafe fn set_unk5c0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK5C0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk5C8"]
  pub const UNK5C8_OFFSET: usize = 1480;
  #[doc = "source-name: Unk5C8"]
  pub unsafe fn unk5c8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK5C8_OFFSET).cast())
  }
  #[doc = "source-name: Unk5C8"]
  pub unsafe fn set_unk5c8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK5C8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk5D0"]
  pub const UNK5D0_OFFSET: usize = 1488;
  #[doc = "source-name: Unk5D0"]
  pub unsafe fn unk5d0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK5D0_OFFSET).cast())
  }
  #[doc = "source-name: Unk5D0"]
  pub unsafe fn set_unk5d0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK5D0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk5D8"]
  pub const UNK5D8_OFFSET: usize = 1496;
  #[doc = "source-name: Unk5D8"]
  pub unsafe fn unk5d8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK5D8_OFFSET).cast())
  }
  #[doc = "source-name: Unk5D8"]
  pub unsafe fn set_unk5d8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK5D8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk5E0"]
  pub const UNK5E0_OFFSET: usize = 1504;
  #[doc = "source-name: Unk5E0"]
  pub unsafe fn unk5e0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK5E0_OFFSET).cast())
  }
  #[doc = "source-name: Unk5E0"]
  pub unsafe fn set_unk5e0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK5E0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk5E8"]
  pub const UNK5E8_OFFSET: usize = 1512;
  #[doc = "source-name: Unk5E8"]
  pub unsafe fn unk5e8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK5E8_OFFSET).cast())
  }
  #[doc = "source-name: Unk5E8"]
  pub unsafe fn set_unk5e8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK5E8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk5F0"]
  pub const UNK5F0_OFFSET: usize = 1520;
  #[doc = "source-name: Unk5F0"]
  pub unsafe fn unk5f0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK5F0_OFFSET).cast())
  }
  #[doc = "source-name: Unk5F0"]
  pub unsafe fn set_unk5f0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK5F0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk608"]
  pub const UNK608_OFFSET: usize = 1544;
  #[doc = "source-name: Unk608"]
  pub unsafe fn unk608(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK608_OFFSET).cast())
  }
  #[doc = "source-name: Unk608"]
  pub unsafe fn set_unk608(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK608_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk610"]
  pub const UNK610_OFFSET: usize = 1552;
  #[doc = "source-name: Unk610"]
  pub unsafe fn unk610(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK610_OFFSET).cast())
  }
  #[doc = "source-name: Unk610"]
  pub unsafe fn set_unk610(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK610_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk618"]
  pub const UNK618_OFFSET: usize = 1560;
  #[doc = "source-name: Unk618"]
  pub unsafe fn unk618(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK618_OFFSET).cast())
  }
  #[doc = "source-name: Unk618"]
  pub unsafe fn set_unk618(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK618_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk620"]
  pub const UNK620_OFFSET: usize = 1568;
  #[doc = "source-name: Unk620"]
  pub unsafe fn unk620(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK620_OFFSET).cast())
  }
  #[doc = "source-name: Unk620"]
  pub unsafe fn set_unk620(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK620_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk628"]
  pub const UNK628_OFFSET: usize = 1576;
  #[doc = "source-name: Unk628"]
  pub unsafe fn unk628(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK628_OFFSET).cast())
  }
  #[doc = "source-name: Unk628"]
  pub unsafe fn set_unk628(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK628_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk630"]
  pub const UNK630_OFFSET: usize = 1584;
  #[doc = "source-name: Unk630"]
  pub unsafe fn unk630(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK630_OFFSET).cast())
  }
  #[doc = "source-name: Unk630"]
  pub unsafe fn set_unk630(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK630_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk638"]
  pub const UNK638_OFFSET: usize = 1592;
  #[doc = "source-name: Unk638"]
  pub unsafe fn unk638(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK638_OFFSET).cast())
  }
  #[doc = "source-name: Unk638"]
  pub unsafe fn set_unk638(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK638_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk640"]
  pub const UNK640_OFFSET: usize = 1600;
  #[doc = "source-name: Unk640"]
  pub unsafe fn unk640(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK640_OFFSET).cast())
  }
  #[doc = "source-name: Unk640"]
  pub unsafe fn set_unk640(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK640_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk648"]
  pub const UNK648_OFFSET: usize = 1608;
  #[doc = "source-name: Unk648"]
  pub unsafe fn unk648(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK648_OFFSET).cast())
  }
  #[doc = "source-name: Unk648"]
  pub unsafe fn set_unk648(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK648_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk658"]
  pub const UNK658_OFFSET: usize = 1624;
  #[doc = "source-name: Unk658"]
  pub unsafe fn unk658(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK658_OFFSET).cast())
  }
  #[doc = "source-name: Unk658"]
  pub unsafe fn set_unk658(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK658_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk660"]
  pub const UNK660_OFFSET: usize = 1632;
  #[doc = "source-name: Unk660"]
  pub unsafe fn unk660(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK660_OFFSET).cast())
  }
  #[doc = "source-name: Unk660"]
  pub unsafe fn set_unk660(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK660_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk68"]
  pub const UNK68_OFFSET: usize = 104;
  #[doc = "source-name: Unk68"]
  pub unsafe fn unk68(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK68_OFFSET).cast())
  }
  #[doc = "source-name: Unk68"]
  pub unsafe fn set_unk68(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK68_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk688"]
  pub const UNK688_OFFSET: usize = 1672;
  #[doc = "source-name: Unk688"]
  pub unsafe fn unk688(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK688_OFFSET).cast())
  }
  #[doc = "source-name: Unk688"]
  pub unsafe fn set_unk688(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK688_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk690"]
  pub const UNK690_OFFSET: usize = 1680;
  #[doc = "source-name: Unk690"]
  pub unsafe fn unk690(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK690_OFFSET).cast())
  }
  #[doc = "source-name: Unk690"]
  pub unsafe fn set_unk690(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK690_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk698"]
  pub const UNK698_OFFSET: usize = 1688;
  #[doc = "source-name: Unk698"]
  pub unsafe fn unk698(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK698_OFFSET).cast())
  }
  #[doc = "source-name: Unk698"]
  pub unsafe fn set_unk698(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK698_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk6A0"]
  pub const UNK6A0_OFFSET: usize = 1696;
  #[doc = "source-name: Unk6A0"]
  pub unsafe fn unk6a0(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK6A0_OFFSET).cast())
  }
  #[doc = "source-name: Unk6A0"]
  pub unsafe fn set_unk6a0(&mut self, value: isize) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK6A0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk6A8"]
  pub const UNK6A8_OFFSET: usize = 1704;
  #[doc = "source-name: Unk6A8"]
  pub unsafe fn unk6a8(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK6A8_OFFSET).cast())
  }
  #[doc = "source-name: Unk6A8"]
  pub unsafe fn set_unk6a8(&mut self, value: isize) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK6A8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk78"]
  pub const UNK78_OFFSET: usize = 120;
  #[doc = "source-name: Unk78"]
  pub unsafe fn unk78(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK78_OFFSET).cast())
  }
  #[doc = "source-name: Unk78"]
  pub unsafe fn set_unk78(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK78_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk80"]
  pub const UNK80_OFFSET: usize = 128;
  #[doc = "source-name: Unk80"]
  pub unsafe fn unk80(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK80_OFFSET).cast())
  }
  #[doc = "source-name: Unk80"]
  pub unsafe fn set_unk80(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK80_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk88"]
  pub const UNK88_OFFSET: usize = 136;
  #[doc = "source-name: Unk88"]
  pub unsafe fn unk88(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK88_OFFSET).cast())
  }
  #[doc = "source-name: Unk88"]
  pub unsafe fn set_unk88(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK88_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Unk90"]
  pub const UNK90_OFFSET: usize = 144;
  #[doc = "source-name: Unk90"]
  pub unsafe fn unk90(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK90_OFFSET).cast())
  }
  #[doc = "source-name: Unk90"]
  pub unsafe fn set_unk90(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK90_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: UnkBool_1"]
  pub const UNK_BOOL_1_OFFSET: usize = 1096;
  #[doc = "source-name: UnkBool_1"]
  pub unsafe fn unk_bool_1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_BOOL_1_OFFSET).cast())
  }
  #[doc = "source-name: UnkBool_1"]
  pub unsafe fn set_unk_bool_1(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_BOOL_1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: UnkC0"]
  pub const UNK_C0_OFFSET: usize = 192;
  #[doc = "source-name: UnkC0"]
  pub unsafe fn unk_c0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_C0_OFFSET).cast())
  }
  #[doc = "source-name: UnkC0"]
  pub unsafe fn set_unk_c0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_C0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: UnkE0"]
  pub const UNK_E0_OFFSET: usize = 224;
  #[doc = "source-name: UnkE0"]
  pub unsafe fn unk_e0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_E0_OFFSET).cast())
  }
  #[doc = "source-name: UnkE0"]
  pub unsafe fn set_unk_e0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_E0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: UnkE8"]
  pub const UNK_E8_OFFSET: usize = 232;
  #[doc = "source-name: UnkE8"]
  pub unsafe fn unk_e8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_E8_OFFSET).cast())
  }
  #[doc = "source-name: UnkE8"]
  pub unsafe fn set_unk_e8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_E8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: UnkF0"]
  pub const UNK_F0_OFFSET: usize = 240;
  #[doc = "source-name: UnkF0"]
  pub unsafe fn unk_f0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_F0_OFFSET).cast())
  }
  #[doc = "source-name: UnkF0"]
  pub unsafe fn set_unk_f0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_F0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: UnkF8"]
  pub const UNK_F8_OFFSET: usize = 248;
  #[doc = "source-name: UnkF8"]
  pub unsafe fn unk_f8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_F8_OFFSET).cast())
  }
  #[doc = "source-name: UnkF8"]
  pub unsafe fn set_unk_f8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_F8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: Velocity"]
  pub const VELOCITY_OFFSET: usize = 1616;
  #[doc = "source-name: Velocity"]
  pub unsafe fn velocity(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VELOCITY_OFFSET).cast())
  }
  #[doc = "source-name: Velocity"]
  pub unsafe fn set_velocity(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VELOCITY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RenderTargetManager {
  #[doc = "source-name: ViewPosition"]
  pub const VIEW_POSITION_OFFSET: usize = 272;
  #[doc = "source-name: ViewPosition"]
  pub unsafe fn view_position(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIEW_POSITION_OFFSET).cast())
  }
  #[doc = "source-name: ViewPosition"]
  pub unsafe fn set_view_position(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIEW_POSITION_OFFSET).cast(),
      value
    );
  }
}
