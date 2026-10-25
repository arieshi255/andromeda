// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct QueueContentType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueContentType {
  #[doc = "source-name: None4"]
  pub const NONE4: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueContentType {
  #[doc = "source-name: None5"]
  pub const NONE5: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueContentType {
  #[doc = "source-name: PlayersAndWaitTime"]
  pub const PLAYERS_AND_WAIT_TIME: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueContentType {
  #[doc = "source-name: PositionAndWaitTime"]
  pub const POSITION_AND_WAIT_TIME: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueContentType {
  #[doc = "source-name: THDAndWaitTime"]
  pub const THD_AND_WAIT_TIME: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueContentType {
  #[doc = "source-name: WaitTime"]
  pub const WAIT_TIME: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueContentType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
