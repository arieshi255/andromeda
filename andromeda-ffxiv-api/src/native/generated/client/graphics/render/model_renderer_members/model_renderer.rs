// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Callback {
  #[doc = "source-name: Function"]
  pub function: *mut core::ffi::c_void,
  #[doc = "source-name: ThisArg"]
  pub this_arg: *mut core::ffi::c_void,
  #[doc = "source-name: SubFunction"]
  pub sub_function: *mut core::ffi::c_void,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct OnRenderMaterialParams {
  #[doc = "source-name: Model"]
  pub model: *mut crate::native::client::graphics::render::Model,
  pub __pad_0: [u8; 32],
  #[doc = "source-name: OutFlags"]
  pub out_flags: *mut u32,
  #[doc = "source-name: MaterialIndex"]
  pub material_index: u32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct OnRenderMaterialParams2 {
  #[doc = "source-name: Inner"]
  pub inner: *mut crate::native::client::graphics::render::model_renderer_members::OnRenderModelParams,
  #[doc = "source-name: _unk8"]
  pub _unk8: *mut crate::native::client::system::resource::handle::ModelResourceHandle,
  #[doc = "source-name: OutFlags"]
  pub out_flags: u32,
  pub __tail: [u8; 52]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct OnRenderModelParams {
  #[doc = "source-name: Model"]
  pub model: *mut crate::native::client::graphics::render::Model,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: _unk10"]
  pub _unk10: *mut crate::native::client::graphics::kernel::ConstantBuffer,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WellKnownConstant(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownConstant {
  #[doc = "source-name: AuraParam"]
  pub const AURA_PARAM: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownConstant {
  #[doc = "source-name: InstancingMatrix"]
  pub const INSTANCING_MATRIX: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownConstant {
  #[doc = "source-name: JointMatrixArray"]
  pub const JOINT_MATRIX_ARRAY: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownConstant {
  #[doc = "source-name: JointMatrixArrayPrev"]
  pub const JOINT_MATRIX_ARRAY_PREV: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownConstant {
  #[doc = "source-name: LightDirection"]
  pub const LIGHT_DIRECTION: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownConstant {
  #[doc = "source-name: PrevInstancingMatrix"]
  pub const PREV_INSTANCING_MATRIX: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownConstant {
  #[doc = "source-name: SelectionModelParameter"]
  pub const SELECTION_MODEL_PARAMETER: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownConstant {
  #[doc = "source-name: WorldViewMatrix"]
  pub const WORLD_VIEW_MATRIX: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownConstant {
  #[doc = "source-name: WrinklessWeightRate"]
  pub const WRINKLESS_WEIGHT_RATE: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownConstant {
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
pub struct WellKnownSampler(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownSampler {
  #[doc = "source-name: CompositeCommonSampler"]
  pub const COMPOSITE_COMMON_SAMPLER: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownSampler {
  #[doc = "source-name: SamplerAuraTexture"]
  pub const SAMPLER_AURA_TEXTURE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownSampler {
  #[doc = "source-name: SamplerAuraTexture1"]
  pub const SAMPLER_AURA_TEXTURE1: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownSampler {
  #[doc = "source-name: SamplerAuraTexture2"]
  pub const SAMPLER_AURA_TEXTURE2: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownSampler {
  #[doc = "source-name: SamplerDepthWithWater"]
  pub const SAMPLER_DEPTH_WITH_WATER: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownSampler {
  #[doc = "source-name: SamplerFinalColor"]
  pub const SAMPLER_FINAL_COLOR: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownSampler {
  #[doc = "source-name: SamplerIndex"]
  pub const SAMPLER_INDEX: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownSampler {
  #[doc = "source-name: SamplerNormal"]
  pub const SAMPLER_NORMAL: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownSampler {
  #[doc = "source-name: SamplerViewPosition"]
  pub const SAMPLER_VIEW_POSITION: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WellKnownSampler {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
