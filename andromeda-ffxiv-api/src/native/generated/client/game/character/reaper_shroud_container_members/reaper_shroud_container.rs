// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ShroudFlags(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShroudFlags {
  #[doc = "source-name: ShroudActive"]
  pub const SHROUD_ACTIVE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShroudFlags {
  #[doc = "source-name: ShroudAttacking"]
  pub const SHROUD_ATTACKING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShroudFlags {
  #[doc = "source-name: ShroudLoading"]
  pub const SHROUD_LOADING: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShroudFlags {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
