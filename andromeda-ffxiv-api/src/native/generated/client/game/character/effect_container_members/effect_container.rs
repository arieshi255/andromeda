// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct StatusEffect(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StatusEffect {
  #[doc = "source-name: IsGPoseWet"]
  pub const IS_G_POSE_WET: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StatusEffect {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StatusEffect {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TiltFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TiltFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TiltFlags {
  #[doc = "source-name: ReverseRotation"]
  pub const REVERSE_ROTATION: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TiltFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TiltOrigin(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TiltOrigin {
  #[doc = "source-name: Center"]
  pub const CENTER: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TiltOrigin {
  #[doc = "source-name: Ground"]
  pub const GROUND: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TiltOrigin {
  #[doc = "source-name: UpperBody"]
  pub const UPPER_BODY: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TiltOrigin {
  #[doc = "source-name: Waist"]
  pub const WAIST: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TiltOrigin {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
