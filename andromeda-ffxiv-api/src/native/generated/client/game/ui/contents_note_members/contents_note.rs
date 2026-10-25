// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ContentsNoteState(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsNoteState {
  #[doc = "source-name: Invalid"]
  pub const INVALID: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsNoteState {
  #[doc = "source-name: Loaded"]
  pub const LOADED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsNoteState {
  #[doc = "source-name: Requested"]
  pub const REQUESTED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsNoteState {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
