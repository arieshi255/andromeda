// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct hkaReferenceFrameTypeEnum(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaReferenceFrameTypeEnum {
  #[doc = "source-name: Default"]
  pub const DEFAULT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaReferenceFrameTypeEnum {
  #[doc = "source-name: Parametric"]
  pub const PARAMETRIC: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaReferenceFrameTypeEnum {
  #[doc = "source-name: Unknown"]
  pub const UNKNOWN: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl hkaReferenceFrameTypeEnum {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
