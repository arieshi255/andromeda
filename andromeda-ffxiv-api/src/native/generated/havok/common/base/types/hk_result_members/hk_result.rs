// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct hkResultEnum(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkResultEnum {
  #[doc = "source-name: Failure"]
  pub const FAILURE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkResultEnum {
  #[doc = "source-name: Success"]
  pub const SUCCESS: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkResultEnum {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
