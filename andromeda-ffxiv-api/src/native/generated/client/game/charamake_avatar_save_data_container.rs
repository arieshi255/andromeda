// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharamakeAvatarSaveDataContainer {
  #[doc = "source-name: Release"]
  pub release: crate::native::client::game::charamake_avatar_save_data_container_members::FixedContainer,
  #[doc = "source-name: Beta"]
  pub beta: crate::native::client::game::charamake_avatar_save_data_container_members::FixedContainer,
  #[doc = "source-name: Benchmark"]
  pub benchmark: crate::native::client::game::charamake_avatar_save_data_container_members::FixedContainer,
  #[doc = "source-name: FreeTrial"]
  pub free_trial: crate::native::client::game::charamake_avatar_save_data_container_members::FreeTrialContainer,
  #[doc = "source-name: Variable"]
  pub variable: crate::native::client::game::charamake_avatar_save_data_container_members::VariableContainer,
  pub __tail: [u8; 112]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SavedAppearanceSlotStatus(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SavedAppearanceSlotStatus {
  #[doc = "source-name: Empty"]
  pub const EMPTY: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SavedAppearanceSlotStatus {
  #[doc = "source-name: InvalidCustomizeData"]
  pub const INVALID_CUSTOMIZE_DATA: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SavedAppearanceSlotStatus {
  #[doc = "source-name: InvalidVersion"]
  pub const INVALID_VERSION: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SavedAppearanceSlotStatus {
  #[doc = "source-name: Valid"]
  pub const VALID: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SavedAppearanceSlotStatus {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
