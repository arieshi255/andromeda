// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BoneFlag(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BoneFlag {
  #[doc = "source-name: BoneLocalDirty"]
  pub const BONE_LOCAL_DIRTY: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BoneFlag {
  #[doc = "source-name: BoneModelDirty"]
  pub const BONE_MODEL_DIRTY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BoneFlag {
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
pub struct PoseSpace(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PoseSpace {
  #[doc = "source-name: LocalSpace"]
  pub const LOCAL_SPACE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PoseSpace {
  #[doc = "source-name: ModelSpace"]
  pub const MODEL_SPACE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PoseSpace {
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
pub struct PropagateOrNot(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PropagateOrNot {
  #[doc = "source-name: DontPropagate"]
  pub const DONT_PROPAGATE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PropagateOrNot {
  #[doc = "source-name: Propagate"]
  pub const PROPAGATE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PropagateOrNot {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
