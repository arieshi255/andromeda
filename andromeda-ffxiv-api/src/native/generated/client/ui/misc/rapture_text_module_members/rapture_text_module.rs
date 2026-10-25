// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FormatAddonTextApplyMode(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FormatAddonTextApplyMode {
  #[doc = "source-name: Formatted"]
  pub const FORMATTED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FormatAddonTextApplyMode {
  #[doc = "source-name: Normalized"]
  pub const NORMALIZED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FormatAddonTextApplyMode {
  #[doc = "source-name: Raw"]
  pub const RAW: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FormatAddonTextApplyMode {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SheetRedirectFlags(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetRedirectFlags {
  #[doc = "source-name: Action"]
  pub const ACTION: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetRedirectFlags {
  #[doc = "source-name: ActionSheet"]
  pub const ACTION_SHEET: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetRedirectFlags {
  #[doc = "source-name: Collectible"]
  pub const COLLECTIBLE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetRedirectFlags {
  #[doc = "source-name: EventItem"]
  pub const EVENT_ITEM: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetRedirectFlags {
  #[doc = "source-name: HighQuality"]
  pub const HIGH_QUALITY: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetRedirectFlags {
  #[doc = "source-name: Item"]
  pub const ITEM: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetRedirectFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SheetRedirectFlags {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
