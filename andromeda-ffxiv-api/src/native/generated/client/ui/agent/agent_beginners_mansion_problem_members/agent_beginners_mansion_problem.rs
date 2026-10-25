// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RoleType(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RoleType {
  #[doc = "source-name: DPS"]
  pub const DPS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RoleType {
  #[doc = "source-name: Healer"]
  pub const HEALER: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RoleType {
  #[doc = "source-name: Tank"]
  pub const TANK: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RoleType {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TutorialCategory(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TutorialCategory {
  #[doc = "source-name: DPS"]
  pub const DPS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TutorialCategory {
  #[doc = "source-name: Gimmick"]
  pub const GIMMICK: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TutorialCategory {
  #[doc = "source-name: Healer"]
  pub const HEALER: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TutorialCategory {
  #[doc = "source-name: Tank"]
  pub const TANK: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TutorialCategory {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
