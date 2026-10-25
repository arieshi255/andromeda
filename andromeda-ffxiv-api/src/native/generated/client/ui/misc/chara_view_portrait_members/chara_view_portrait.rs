// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PortraitError(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PortraitError {
  #[doc = "source-name: CameraTooClose"]
  pub const CAMERA_TOO_CLOSE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PortraitError {
  #[doc = "source-name: CameraTooFar"]
  pub const CAMERA_TOO_FAR: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PortraitError {
  #[doc = "source-name: CharacterNotInFrame"]
  pub const CHARACTER_NOT_IN_FRAME: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PortraitError {
  #[doc = "source-name: ExpressionNotInFrame"]
  pub const EXPRESSION_NOT_IN_FRAME: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PortraitError {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PortraitError {
  #[doc = "source-name: Obstructed"]
  pub const OBSTRUCTED: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PortraitError {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
