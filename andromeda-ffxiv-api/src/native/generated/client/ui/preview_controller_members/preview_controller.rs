// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DragButtonType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragButtonType {
  #[doc = "source-name: LeftClick"]
  pub const LEFT_CLICK: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragButtonType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragButtonType {
  #[doc = "source-name: RightClick"]
  pub const RIGHT_CLICK: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragButtonType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
