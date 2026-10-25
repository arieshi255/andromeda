// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MouseRestrictionFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseRestrictionFlags {
  #[doc = "source-name: DisableDraggingWithinCommandPanel"]
  pub const DISABLE_DRAGGING_WITHIN_COMMAND_PANEL: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseRestrictionFlags {
  #[doc = "source-name: NoRestriction"]
  pub const NO_RESTRICTION: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseRestrictionFlags {
  #[doc = "source-name: OpenPanelAtMouseCursorPosition"]
  pub const OPEN_PANEL_AT_MOUSE_CURSOR_POSITION: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseRestrictionFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
