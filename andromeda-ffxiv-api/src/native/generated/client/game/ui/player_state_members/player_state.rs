// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WeeklyBingoTaskStatus(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeeklyBingoTaskStatus {
  #[doc = "source-name: Claimable"]
  pub const CLAIMABLE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeeklyBingoTaskStatus {
  #[doc = "source-name: Claimed"]
  pub const CLAIMED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeeklyBingoTaskStatus {
  #[doc = "source-name: Open"]
  pub const OPEN: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WeeklyBingoTaskStatus {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
