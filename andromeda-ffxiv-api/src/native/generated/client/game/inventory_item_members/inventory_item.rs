// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ItemFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlags {
  #[doc = "source-name: Collectable"]
  pub const COLLECTABLE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlags {
  #[doc = "source-name: CompanyCrestApplied"]
  pub const COMPANY_CREST_APPLIED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlags {
  #[doc = "source-name: HighQuality"]
  pub const HIGH_QUALITY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlags {
  #[doc = "source-name: Relic"]
  pub const RELIC: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
