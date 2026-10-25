// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DrawState {
  #[doc = "source-name: BlendState"]
  pub blend_state: crate::native::client::graphics::kernel::PackedBlendStateDesc,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Texture"]
  pub texture: *mut crate::native::client::graphics::kernel::Texture,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ShaderPass(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPass {
  #[doc = "source-name: Font"]
  pub const FONT: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPass {
  #[doc = "source-name: FontEdge"]
  pub const FONT_EDGE: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPass {
  #[doc = "source-name: FontEmboss"]
  pub const FONT_EMBOSS: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPass {
  #[doc = "source-name: FontGlare"]
  pub const FONT_GLARE: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPass {
  #[doc = "source-name: FontHighlight"]
  pub const FONT_HIGHLIGHT: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShaderPass {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
