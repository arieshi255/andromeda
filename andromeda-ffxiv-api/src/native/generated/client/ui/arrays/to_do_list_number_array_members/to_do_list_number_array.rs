// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BarColor(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BarColor {
  #[doc = "source-name: Blue"]
  pub const BLUE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BarColor {
  #[doc = "source-name: Green"]
  pub const GREEN: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BarColor {
  #[doc = "source-name: Red"]
  pub const RED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BarColor {
  #[doc = "source-name: White"]
  pub const WHITE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BarColor {
  #[doc = "source-name: Yellow"]
  pub const YELLOW: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BarColor {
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
pub struct CheckboxButtonFlags(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CheckboxButtonFlags {
  #[doc = "source-name: AsCheckbox"]
  pub const AS_CHECKBOX: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CheckboxButtonFlags {
  #[doc = "source-name: Show"]
  pub const SHOW: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CheckboxButtonFlags {
  #[doc = "source-name: Toggled"]
  pub const TOGGLED: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CheckboxButtonFlags {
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
pub struct ObjectiveType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  #[doc = "source-name: Bar"]
  pub const BAR: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  #[doc = "source-name: ColorableBar"]
  pub const COLORABLE_BAR: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  #[doc = "source-name: Fraction"]
  pub const FRACTION: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  #[doc = "source-name: FractionBar"]
  pub const FRACTION_BAR: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  #[doc = "source-name: JoinButton"]
  pub const JOIN_BUTTON: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  #[doc = "source-name: LargeBlueText"]
  pub const LARGE_BLUE_TEXT: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  #[doc = "source-name: LargeGrayFraction"]
  pub const LARGE_GRAY_FRACTION: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  #[doc = "source-name: LargeGrayNumber"]
  pub const LARGE_GRAY_NUMBER: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  #[doc = "source-name: LargeGrayText"]
  pub const LARGE_GRAY_TEXT: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  #[doc = "source-name: LargeTimeRemaining"]
  pub const LARGE_TIME_REMAINING: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  #[doc = "source-name: LongBar"]
  pub const LONG_BAR: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  #[doc = "source-name: Number"]
  pub const NUMBER: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  #[doc = "source-name: ProgressBar"]
  pub const PROGRESS_BAR: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  #[doc = "source-name: QuestTitle"]
  pub const QUEST_TITLE: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  #[doc = "source-name: Text"]
  pub const TEXT: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  #[doc = "source-name: TimeRemaining"]
  pub const TIME_REMAINING: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectiveType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
