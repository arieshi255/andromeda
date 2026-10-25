// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct AchievementBitmap {
  #[doc = "source-name: _bits"]
  pub _bits: [u8; 510]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AchievementState(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AchievementState {
  #[doc = "source-name: Invalid"]
  pub const INVALID: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AchievementState {
  #[doc = "source-name: Loaded"]
  pub const LOADED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AchievementState {
  #[doc = "source-name: Requested"]
  pub const REQUESTED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AchievementState {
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
pub struct NearCompletionAchievementSlot(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NearCompletionAchievementSlot {
  #[doc = "source-name: AchievementAddon"]
  pub const ACHIEVEMENT_ADDON: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NearCompletionAchievementSlot {
  #[doc = "source-name: LoginNotification"]
  pub const LOGIN_NOTIFICATION: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NearCompletionAchievementSlot {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
