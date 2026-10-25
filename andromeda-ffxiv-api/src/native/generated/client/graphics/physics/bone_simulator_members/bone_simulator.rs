// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PhysicsGroup(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PhysicsGroup {
  #[doc = "source-name: Chest"]
  pub const CHEST: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PhysicsGroup {
  #[doc = "source-name: Clothing"]
  pub const CLOTHING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PhysicsGroup {
  #[doc = "source-name: Earrings"]
  pub const EARRINGS: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PhysicsGroup {
  #[doc = "source-name: Ears"]
  pub const EARS: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PhysicsGroup {
  #[doc = "source-name: HairA"]
  pub const HAIR_A: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PhysicsGroup {
  #[doc = "source-name: HairB"]
  pub const HAIR_B: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PhysicsGroup {
  #[doc = "source-name: HairC"]
  pub const HAIR_C: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PhysicsGroup {
  #[doc = "source-name: HairD"]
  pub const HAIR_D: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PhysicsGroup {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
