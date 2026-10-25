// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PlatformId(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlatformId {
  #[doc = "source-name: Lys"]
  pub const LYS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlatformId {
  #[doc = "source-name: PS3"]
  pub const PS3: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlatformId {
  #[doc = "source-name: PS4"]
  pub const PS4: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlatformId {
  #[doc = "source-name: PS5"]
  pub const PS5: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlatformId {
  #[doc = "source-name: Win32"]
  pub const WIN32: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlatformId {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
