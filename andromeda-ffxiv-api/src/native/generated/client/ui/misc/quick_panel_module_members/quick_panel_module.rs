// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct QuickPanelFlag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelFlag {
  #[doc = "source-name: FirstTimeHelpSeen"]
  pub const FIRST_TIME_HELP_SEEN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelFlag {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelFlag {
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
pub struct QuickPanelSetting(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelSetting {
  #[doc = "source-name: ClosePanelUponExecutingActions"]
  pub const CLOSE_PANEL_UPON_EXECUTING_ACTIONS: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelSetting {
  #[doc = "source-name: DisableDraggingWithinCommandPanel"]
  pub const DISABLE_DRAGGING_WITHIN_COMMAND_PANEL: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelSetting {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelSetting {
  #[doc = "source-name: OpenPanelAtMouseCursorPosition"]
  pub const OPEN_PANEL_AT_MOUSE_CURSOR_POSITION: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuickPanelSetting {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
