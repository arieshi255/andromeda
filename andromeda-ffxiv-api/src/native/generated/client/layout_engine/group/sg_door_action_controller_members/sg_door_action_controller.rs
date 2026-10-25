// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DoorState(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DoorState {
  #[doc = "source-name: Closed"]
  pub const CLOSED: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DoorState {
  #[doc = "source-name: Closing"]
  pub const CLOSING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DoorState {
  #[doc = "source-name: Open"]
  pub const OPEN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DoorState {
  #[doc = "source-name: Opening"]
  pub const OPENING: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DoorState {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
