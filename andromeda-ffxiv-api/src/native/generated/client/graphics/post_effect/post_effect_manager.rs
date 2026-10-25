// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PostEffectFlags(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: AmbientOcclusion"]
  pub const AMBIENT_OCCLUSION: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: AntiAliasing"]
  pub const ANTI_ALIASING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: CameraMotionBlur"]
  pub const CAMERA_MOTION_BLUR: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: ChromaticAberration"]
  pub const CHROMATIC_ABERRATION: Self = Self(262144);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: ColorFilterDarkBlend"]
  pub const COLOR_FILTER_DARK_BLEND: Self = Self(32768);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: DepthOfField"]
  pub const DEPTH_OF_FIELD: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: Fog"]
  pub const FOG: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: Glare"]
  pub const GLARE: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: GodRays"]
  pub const GOD_RAYS: Self = Self(2048);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: Halo"]
  pub const HALO: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: LensFlare"]
  pub const LENS_FLARE: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: LetterBox"]
  pub const LETTER_BOX: Self = Self(524288);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: Moon"]
  pub const MOON: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: RadialBlur"]
  pub const RADIAL_BLUR: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: Saturate"]
  pub const SATURATE: Self = Self(16384);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: Sky"]
  pub const SKY: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: SkyHaloRainbow"]
  pub const SKY_HALO_RAINBOW: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: ToneAdjust"]
  pub const TONE_ADJUST: Self = Self(131072);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: ToneMapping"]
  pub const TONE_MAPPING: Self = Self(8192);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  #[doc = "source-name: Vignetting"]
  pub const VIGNETTING: Self = Self(65536);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectFlags {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PostEffectManager {
  pub __storage: [u8; 18624]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: ColorFilter"]
  pub const COLOR_FILTER_OFFSET: usize = 18220;
  #[doc = "source-name: ColorFilter"]
  pub unsafe fn color_filter(
    &self
  ) -> crate::native::client::graphics::post_effect::post_effect_manager_members::ColorFilterParameters {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLOR_FILTER_OFFSET).cast())
  }
  #[doc = "source-name: ColorFilter"]
  pub unsafe fn set_color_filter(
    &mut self,
    value: crate::native::client::graphics::post_effect::post_effect_manager_members::ColorFilterParameters
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COLOR_FILTER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: ColorFilterChain"]
  pub const COLOR_FILTER_CHAIN_OFFSET: usize = 1496;
  #[doc = "source-name: ColorFilterChain"]
  pub unsafe fn color_filter_chain(&self) -> crate::native::client::graphics::post_effect::PostEffectChain {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLOR_FILTER_CHAIN_OFFSET).cast())
  }
  #[doc = "source-name: ColorFilterChain"]
  pub unsafe fn set_color_filter_chain(
    &mut self,
    value: crate::native::client::graphics::post_effect::PostEffectChain
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COLOR_FILTER_CHAIN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: ColorFilterCurve"]
  pub const COLOR_FILTER_CURVE_OFFSET: usize = 18204;
  #[doc = "source-name: ColorFilterCurve"]
  pub unsafe fn color_filter_curve(&self) -> crate::native::common::math::Vector4 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLOR_FILTER_CURVE_OFFSET).cast())
  }
  #[doc = "source-name: ColorFilterCurve"]
  pub unsafe fn set_color_filter_curve(&mut self, value: crate::native::common::math::Vector4) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COLOR_FILTER_CURVE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: Depth"]
  pub const DEPTH_OFFSET: usize = 16432;
  #[doc = "source-name: Depth"]
  pub unsafe fn depth(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_OFFSET).cast())
  }
  #[doc = "source-name: Depth"]
  pub unsafe fn set_depth(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DEPTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: DepthOfField"]
  pub const DEPTH_OF_FIELD_OFFSET: usize = 18152;
  #[doc = "source-name: DepthOfField"]
  pub unsafe fn depth_of_field(
    &self
  ) -> crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_OF_FIELD_OFFSET).cast())
  }
  #[doc = "source-name: DepthOfField"]
  pub unsafe fn set_depth_of_field(
    &mut self,
    value: crate::native::client::graphics::post_effect::PostEffectDepthOfFieldParameters
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DEPTH_OF_FIELD_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: DepthOfFieldChain"]
  pub const DEPTH_OF_FIELD_CHAIN_OFFSET: usize = 1160;
  #[doc = "source-name: DepthOfFieldChain"]
  pub unsafe fn depth_of_field_chain(&self) -> crate::native::client::graphics::post_effect::PostEffectChain {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_OF_FIELD_CHAIN_OFFSET).cast())
  }
  #[doc = "source-name: DepthOfFieldChain"]
  pub unsafe fn set_depth_of_field_chain(
    &mut self,
    value: crate::native::client::graphics::post_effect::PostEffectChain
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_OF_FIELD_CHAIN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: DepthOfFieldCoCChain"]
  pub const DEPTH_OF_FIELD_CO_C_CHAIN_OFFSET: usize = 1216;
  #[doc = "source-name: DepthOfFieldCoCChain"]
  pub unsafe fn depth_of_field_co_c_chain(&self) -> crate::native::client::graphics::post_effect::PostEffectChain {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DEPTH_OF_FIELD_CO_C_CHAIN_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DepthOfFieldCoCChain"]
  pub unsafe fn set_depth_of_field_co_c_chain(
    &mut self,
    value: crate::native::client::graphics::post_effect::PostEffectChain
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEPTH_OF_FIELD_CO_C_CHAIN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 17520;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> crate::native::client::graphics::post_effect::PostEffectFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: crate::native::client::graphics::post_effect::PostEffectFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: InitializedEffects"]
  pub const INITIALIZED_EFFECTS_OFFSET: usize = 17424;
  #[doc = "source-name: InitializedEffects"]
  pub unsafe fn initialized_effects(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INITIALIZED_EFFECTS_OFFSET).cast())
  }
  #[doc = "source-name: InitializedEffects"]
  pub unsafe fn set_initialized_effects(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INITIALIZED_EFFECTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: Notifier"]
  pub const NOTIFIER_OFFSET: usize = 8;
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
impl PostEffectManager {
  #[doc = "source-name: SceneInput"]
  pub const SCENE_INPUT_OFFSET: usize = 16400;
  #[doc = "source-name: SceneInput"]
  pub unsafe fn scene_input(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCENE_INPUT_OFFSET).cast())
  }
  #[doc = "source-name: SceneInput"]
  pub unsafe fn set_scene_input(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCENE_INPUT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: SceneOutput"]
  pub const SCENE_OUTPUT_OFFSET: usize = 16504;
  #[doc = "source-name: SceneOutput"]
  pub unsafe fn scene_output(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCENE_OUTPUT_OFFSET).cast())
  }
  #[doc = "source-name: SceneOutput"]
  pub unsafe fn set_scene_output(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCENE_OUTPUT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: Singleton"]
  pub const SINGLETON_OFFSET: usize = 0;
  #[doc = "source-name: Singleton"]
  pub unsafe fn singleton(&self) -> crate::native::client::graphics::Singleton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SINGLETON_OFFSET).cast())
  }
  #[doc = "source-name: Singleton"]
  pub unsafe fn set_singleton(&mut self, value: crate::native::client::graphics::Singleton) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SINGLETON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: Unk40A0"]
  pub const UNK40A0_OFFSET: usize = 16544;
  #[doc = "source-name: Unk40A0"]
  pub unsafe fn unk40a0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK40A0_OFFSET).cast())
  }
  #[doc = "source-name: Unk40A0"]
  pub unsafe fn set_unk40a0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK40A0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: Unk40A8"]
  pub const UNK40A8_OFFSET: usize = 16552;
  #[doc = "source-name: Unk40A8"]
  pub unsafe fn unk40a8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK40A8_OFFSET).cast())
  }
  #[doc = "source-name: Unk40A8"]
  pub unsafe fn set_unk40a8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK40A8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: Unk40B0"]
  pub const UNK40B0_OFFSET: usize = 16560;
  #[doc = "source-name: Unk40B0"]
  pub unsafe fn unk40b0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK40B0_OFFSET).cast())
  }
  #[doc = "source-name: Unk40B0"]
  pub unsafe fn set_unk40b0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK40B0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: Unk40B8"]
  pub const UNK40B8_OFFSET: usize = 16568;
  #[doc = "source-name: Unk40B8"]
  pub unsafe fn unk40b8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK40B8_OFFSET).cast())
  }
  #[doc = "source-name: Unk40B8"]
  pub unsafe fn set_unk40b8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK40B8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: Unk40C8"]
  pub const UNK40C8_OFFSET: usize = 16584;
  #[doc = "source-name: Unk40C8"]
  pub unsafe fn unk40c8(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK40C8_OFFSET).cast())
  }
  #[doc = "source-name: Unk40C8"]
  pub unsafe fn set_unk40c8(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK40C8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: Unk40D0"]
  pub const UNK40D0_OFFSET: usize = 16592;
  #[doc = "source-name: Unk40D0"]
  pub unsafe fn unk40d0(&self) -> *mut crate::native::client::graphics::kernel::Texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK40D0_OFFSET).cast())
  }
  #[doc = "source-name: Unk40D0"]
  pub unsafe fn set_unk40d0(&mut self, value: *mut crate::native::client::graphics::kernel::Texture) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK40D0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: UpdatedDepthOfFieldChain"]
  pub const UPDATED_DEPTH_OF_FIELD_CHAIN_OFFSET: usize = 1272;
  #[doc = "source-name: UpdatedDepthOfFieldChain"]
  pub unsafe fn updated_depth_of_field_chain(&self) -> crate::native::client::graphics::post_effect::PostEffectChain {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::UPDATED_DEPTH_OF_FIELD_CHAIN_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: UpdatedDepthOfFieldChain"]
  pub unsafe fn set_updated_depth_of_field_chain(
    &mut self,
    value: crate::native::client::graphics::post_effect::PostEffectChain
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::UPDATED_DEPTH_OF_FIELD_CHAIN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: Vignetting"]
  pub const VIGNETTING_OFFSET: usize = 18440;
  #[doc = "source-name: Vignetting"]
  pub unsafe fn vignetting(&self) -> crate::native::client::graphics::post_effect::PostEffectVignettingParameters {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIGNETTING_OFFSET).cast())
  }
  #[doc = "source-name: Vignetting"]
  pub unsafe fn set_vignetting(
    &mut self,
    value: crate::native::client::graphics::post_effect::PostEffectVignettingParameters
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VIGNETTING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: VignettingChain"]
  pub const VIGNETTING_CHAIN_OFFSET: usize = 1552;
  #[doc = "source-name: VignettingChain"]
  pub unsafe fn vignetting_chain(&self) -> crate::native::client::graphics::post_effect::PostEffectChain {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIGNETTING_CHAIN_OFFSET).cast())
  }
  #[doc = "source-name: VignettingChain"]
  pub unsafe fn set_vignetting_chain(&mut self, value: crate::native::client::graphics::post_effect::PostEffectChain) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIGNETTING_CHAIN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::post_effect::post_effect_manager_members::PostEffectManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::post_effect::post_effect_manager_members::PostEffectManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: Singleton.VirtualTable"]
  pub const BASE_SINGLETON_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Singleton.VirtualTable"]
  pub unsafe fn base_singleton_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::singleton_members::SingletonVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_SINGLETON_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: Notifier.Next"]
  pub const BASE_NOTIFIER_NEXT_OFFSET: usize = 16;
  #[doc = "source-name: Notifier.Next"]
  pub unsafe fn base_notifier_next_ptr(&self) -> *const *mut crate::native::client::graphics::kernel::Notifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOTIFIER_NEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: Notifier.NotifierBase"]
  pub const BASE_NOTIFIER_NOTIFIER_BASE_OFFSET: usize = 8;
  #[doc = "source-name: Notifier.NotifierBase"]
  pub unsafe fn base_notifier_notifier_base_ptr(&self) -> *const crate::native::client::graphics::kernel::NotifierBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOTIFIER_NOTIFIER_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: Notifier.Prev"]
  pub const BASE_NOTIFIER_PREV_OFFSET: usize = 24;
  #[doc = "source-name: Notifier.Prev"]
  pub unsafe fn base_notifier_prev_ptr(&self) -> *const *mut crate::native::client::graphics::kernel::Notifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOTIFIER_PREV_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PostEffectManager {
  #[doc = "source-name: Notifier.VirtualTable"]
  pub const BASE_NOTIFIER_VIRTUAL_TABLE_OFFSET: usize = 8;
  #[doc = "source-name: Notifier.VirtualTable"]
  pub unsafe fn base_notifier_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::kernel::notifier_members::NotifierVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_NOTIFIER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::post_effect::PostEffectManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_f35531e0bd<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_f35531e0bdb4>()?;
    __andromeda_prepared.revalidate(context)
  }
}