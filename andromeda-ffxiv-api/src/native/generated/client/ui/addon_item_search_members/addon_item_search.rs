// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SearchMode(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SearchMode {
  #[doc = "source-name: ArmsFilter"]
  pub const ARMS_FILTER: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SearchMode {
  #[doc = "source-name: EquipmentFilter"]
  pub const EQUIPMENT_FILTER: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SearchMode {
  #[doc = "source-name: Favorites"]
  pub const FAVORITES: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SearchMode {
  #[doc = "source-name: HousingFilter"]
  pub const HOUSING_FILTER: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SearchMode {
  #[doc = "source-name: ItemsFilter"]
  pub const ITEMS_FILTER: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SearchMode {
  #[doc = "source-name: Normal"]
  pub const NORMAL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SearchMode {
  #[doc = "source-name: Unset"]
  pub const UNSET: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SearchMode {
  #[doc = "source-name: Wishlist"]
  pub const WISHLIST: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SearchMode {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
