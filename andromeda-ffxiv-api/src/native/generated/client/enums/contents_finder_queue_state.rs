// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ContentsFinderQueueState(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsFinderQueueState {
  #[doc = "source-name: Accepted"]
  pub const ACCEPTED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsFinderQueueState {
  #[doc = "source-name: InContent"]
  pub const IN_CONTENT: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsFinderQueueState {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsFinderQueueState {
  #[doc = "source-name: Pending"]
  pub const PENDING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsFinderQueueState {
  #[doc = "source-name: Queued"]
  pub const QUEUED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsFinderQueueState {
  #[doc = "source-name: Ready"]
  pub const READY: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsFinderQueueState {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
