// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Alignment(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Alignment {
  #[doc = "source-name: Center"]
  pub const CENTER: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Alignment {
  #[doc = "source-name: Left"]
  pub const LEFT: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Alignment {
  #[doc = "source-name: Right"]
  pub const RIGHT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Alignment {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ListPanelEntry {
  #[doc = "source-name: Node"]
  pub node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Alignment"]
  pub alignment: crate::native::client::ui::list_panel_members::Alignment,
  #[doc = "source-name: TopSpacing"]
  pub top_spacing: u16,
  #[doc = "source-name: Height"]
  pub height: u16
}
