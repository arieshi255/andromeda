// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Input(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: Binormal"]
  pub const BINORMAL: Self = Self(32768);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: BlendIndices"]
  pub const BLEND_INDICES: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: BlendWeight"]
  pub const BLEND_WEIGHT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: Color0"]
  pub const COLOR0: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: Color1"]
  pub const COLOR1: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: Depth"]
  pub const DEPTH: Self = Self(65536);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: Fog"]
  pub const FOG: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: Normal"]
  pub const NORMAL: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: PSize"]
  pub const P_SIZE: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: Position"]
  pub const POSITION: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: Tangent"]
  pub const TANGENT: Self = Self(16384);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: TexCoord0"]
  pub const TEX_COORD0: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: TexCoord1"]
  pub const TEX_COORD1: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: TexCoord2"]
  pub const TEX_COORD2: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: TexCoord3"]
  pub const TEX_COORD3: Self = Self(2048);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: TexCoord4"]
  pub const TEX_COORD4: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  #[doc = "source-name: TexCoord5"]
  pub const TEX_COORD5: Self = Self(8192);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Input {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
