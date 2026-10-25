// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct HudJobType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudJobType {
  #[doc = "source-name: CombatJob"]
  pub const COMBAT_JOB: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudJobType {
  #[doc = "source-name: CrafterJob"]
  pub const CRAFTER_JOB: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudJobType {
  #[doc = "source-name: GathererJob"]
  pub const GATHERER_JOB: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudJobType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct HudStatusElementLayout(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStatusElementLayout {
  #[doc = "source-name: FourElements"]
  pub const FOUR_ELEMENTS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStatusElementLayout {
  #[doc = "source-name: OneElement"]
  pub const ONE_ELEMENT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStatusElementLayout {
  #[doc = "source-name: ThreeElements"]
  pub const THREE_ELEMENTS: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudStatusElementLayout {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
