// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct AgentContextUpdateChecker {
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BlockFunctionsFlag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlockFunctionsFlag {
  #[doc = "source-name: Blacklisted"]
  pub const BLACKLISTED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlockFunctionsFlag {
  #[doc = "source-name: Muted"]
  pub const MUTED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlockFunctionsFlag {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlockFunctionsFlag {
  #[doc = "source-name: TermFiltered"]
  pub const TERM_FILTERED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlockFunctionsFlag {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
