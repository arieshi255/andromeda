// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CopyDirection(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CopyDirection {
  #[doc = "source-name: FromDefault"]
  pub const FROM_DEFAULT: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CopyDirection {
  #[doc = "source-name: ToDefault"]
  pub const TO_DEFAULT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CopyDirection {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
