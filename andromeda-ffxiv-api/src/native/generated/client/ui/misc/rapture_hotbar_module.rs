// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CrossHotbarFlags(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossHotbarFlags {
  #[doc = "source-name: Active"]
  pub const ACTIVE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossHotbarFlags {
  #[doc = "source-name: ChangeSetActive"]
  pub const CHANGE_SET_ACTIVE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossHotbarFlags {
  #[doc = "source-name: EditMode"]
  pub const EDIT_MODE: Self = Self(32768);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossHotbarFlags {
  #[doc = "source-name: ExpandedHoldLeftFocus"]
  pub const EXPANDED_HOLD_LEFT_FOCUS: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossHotbarFlags {
  #[doc = "source-name: ExpandedHoldRightFocus"]
  pub const EXPANDED_HOLD_RIGHT_FOCUS: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossHotbarFlags {
  #[doc = "source-name: FadeRestOfScreen"]
  pub const FADE_REST_OF_SCREEN: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossHotbarFlags {
  #[doc = "source-name: LeftSideFocus"]
  pub const LEFT_SIDE_FOCUS: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossHotbarFlags {
  #[doc = "source-name: LeftSideHoldFocus"]
  pub const LEFT_SIDE_HOLD_FOCUS: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossHotbarFlags {
  #[doc = "source-name: LeftSideToggleFocus"]
  pub const LEFT_SIDE_TOGGLE_FOCUS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossHotbarFlags {
  #[doc = "source-name: PetHotbarActive"]
  pub const PET_HOTBAR_ACTIVE: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossHotbarFlags {
  #[doc = "source-name: RightSideFocus"]
  pub const RIGHT_SIDE_FOCUS: Self = Self(40);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossHotbarFlags {
  #[doc = "source-name: RightSideHoldFocus"]
  pub const RIGHT_SIDE_HOLD_FOCUS: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossHotbarFlags {
  #[doc = "source-name: RightSideToggleFocus"]
  pub const RIGHT_SIDE_TOGGLE_FOCUS: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossHotbarFlags {
  #[doc = "source-name: WXHBLeftFocus"]
  pub const WXHB_LEFT_FOCUS: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossHotbarFlags {
  #[doc = "source-name: WXHBRightFocus"]
  pub const WXHB_RIGHT_FOCUS: Self = Self(16384);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CrossHotbarFlags {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}
