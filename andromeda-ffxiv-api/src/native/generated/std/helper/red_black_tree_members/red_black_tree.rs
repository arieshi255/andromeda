// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.STD.Helper.RedBlackTree`3.Enumerator: missing-layout-oracle
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum Enumerator {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.STD.Helper.RedBlackTree`3.FindResult: missing-layout-oracle
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FindResult {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.STD.Helper.RedBlackTree`3.Node: missing-layout-oracle
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum Node {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TreeChild(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeChild {
  #[doc = "source-name: Left"]
  pub const LEFT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeChild {
  #[doc = "source-name: Right"]
  pub const RIGHT: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeChild {
  #[doc = "source-name: Unused"]
  pub const UNUSED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeChild {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.STD.Helper.RedBlackTree`3.TreeId: missing-layout-oracle
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum TreeId {}
