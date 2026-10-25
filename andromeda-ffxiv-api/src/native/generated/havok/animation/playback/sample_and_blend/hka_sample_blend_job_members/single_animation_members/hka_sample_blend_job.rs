// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ChunkNums(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChunkNums {
  #[doc = "source-name: MaxAnimationChunks"]
  pub const MAX_ANIMATION_CHUNKS: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChunkNums {
  #[doc = "source-name: MaxChunks"]
  pub const MAX_CHUNKS: Self = Self(21);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChunkNums {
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
pub struct SampleFlags(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SampleFlags {
  #[doc = "source-name: BlendModeAdditive"]
  pub const BLEND_MODE_ADDITIVE: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SampleFlags {
  #[doc = "source-name: Deprecated"]
  pub const DEPRECATED: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SampleFlags {
  #[doc = "source-name: HasBoneBinding"]
  pub const HAS_BONE_BINDING: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SampleFlags {
  #[doc = "source-name: HasBoneWeights"]
  pub const HAS_BONE_WEIGHTS: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SampleFlags {
  #[doc = "source-name: HasFloatBinding"]
  pub const HAS_FLOAT_BINDING: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SampleFlags {
  #[doc = "source-name: HasFloatWeights"]
  pub const HAS_FLOAT_WEIGHTS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SampleFlags {
  #[doc = "source-name: HasMapper"]
  pub const HAS_MAPPER: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SampleFlags {
  #[doc = "source-name: HasPartitions"]
  pub const HAS_PARTITIONS: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SampleFlags {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
