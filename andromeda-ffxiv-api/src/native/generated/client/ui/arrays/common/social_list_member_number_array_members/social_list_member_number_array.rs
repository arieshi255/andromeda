// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SocialMemberLanguage(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialMemberLanguage {
  #[doc = "source-name: English"]
  pub const ENGLISH: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialMemberLanguage {
  #[doc = "source-name: French"]
  pub const FRENCH: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialMemberLanguage {
  #[doc = "source-name: German"]
  pub const GERMAN: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialMemberLanguage {
  #[doc = "source-name: Japanese"]
  pub const JAPANESE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SocialMemberLanguage {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
