// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct ColorRgb {
  #[doc = "source-name: B"]
  pub b: u8,
  #[doc = "source-name: G"]
  pub g: u8,
  #[doc = "source-name: R"]
  pub r: u8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct IconFlagsTopRight(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconFlagsTopRight {
  #[doc = "source-name: Dyeable"]
  pub const DYEABLE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconFlagsTopRight {
  #[doc = "source-name: Glamoured"]
  pub const GLAMOURED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconFlagsTopRight {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IconFlagsTopRight {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
