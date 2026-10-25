// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ItemWearableIcon(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemWearableIcon {
  #[doc = "source-name: Impossible"]
  pub const IMPOSSIBLE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemWearableIcon {
  #[doc = "source-name: Unavailable"]
  pub const UNAVAILABLE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemWearableIcon {
  #[doc = "source-name: Wearable"]
  pub const WEARABLE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ItemWearableIcon {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
