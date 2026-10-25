// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MouseButtonHoldState(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseButtonHoldState {
  #[doc = "source-name: Left"]
  pub const LEFT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseButtonHoldState {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseButtonHoldState {
  #[doc = "source-name: Right"]
  pub const RIGHT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseButtonHoldState {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
