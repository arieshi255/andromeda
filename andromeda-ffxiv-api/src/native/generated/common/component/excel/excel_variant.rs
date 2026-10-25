// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ExcelVariant(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelVariant {
  #[doc = "source-name: MultiRow"]
  pub const MULTI_ROW: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelVariant {
  #[doc = "source-name: SingleRow"]
  pub const SINGLE_ROW: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExcelVariant {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
