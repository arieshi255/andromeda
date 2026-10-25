// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct SelectedMinionInfo {
  #[doc = "source-name: MinionId"]
  pub minion_id: u16,
  #[doc = "source-name: TabIndex"]
  pub tab_index: u8,
  #[doc = "source-name: SlotIndex"]
  pub slot_index: u8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ViewType(pub u8);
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
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
