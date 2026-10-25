// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct IdleCamFlag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCamFlag {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCamFlag {
  #[doc = "source-name: Paused"]
  pub const PAUSED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCamFlag {
  #[doc = "source-name: SwitchingEnabled"]
  pub const SWITCHING_ENABLED: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCamFlag {
  #[doc = "source-name: Waiting"]
  pub const WAITING: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCamFlag {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
