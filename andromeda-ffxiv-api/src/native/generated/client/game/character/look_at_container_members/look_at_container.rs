// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BannerCameraFollowFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerCameraFollowFlags {
  #[doc = "source-name: Eyes"]
  pub const EYES: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerCameraFollowFlags {
  #[doc = "source-name: Head"]
  pub const HEAD: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerCameraFollowFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BannerCameraFollowFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
