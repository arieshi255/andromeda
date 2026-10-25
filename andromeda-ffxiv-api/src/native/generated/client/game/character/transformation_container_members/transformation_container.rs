// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TransformationFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TransformationFlags {
  #[doc = "source-name: Active"]
  pub const ACTIVE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TransformationFlags {
  #[doc = "source-name: Attacking"]
  pub const ATTACKING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TransformationFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
