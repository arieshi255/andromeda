// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ViewType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ViewType {
  #[doc = "source-name: Favorites"]
  pub const FAVORITES: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ViewType {
  #[doc = "source-name: Normal"]
  pub const NORMAL: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ViewType {
  #[doc = "source-name: Search"]
  pub const SEARCH: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ViewType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
