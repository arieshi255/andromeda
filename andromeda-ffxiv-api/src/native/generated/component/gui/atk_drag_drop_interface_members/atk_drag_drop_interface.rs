// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FlyBackAnimationData {
  #[doc = "source-name: X"]
  pub x: f32,
  #[doc = "source-name: Y"]
  pub y: f32,
  #[doc = "source-name: Time"]
  pub time: f32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SoundEffectSuppression(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundEffectSuppression {
  #[doc = "source-name: Insert"]
  pub const INSERT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundEffectSuppression {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundEffectSuppression {
  #[doc = "source-name: PickUp"]
  pub const PICK_UP: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundEffectSuppression {
  #[doc = "source-name: Reset"]
  pub const RESET: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundEffectSuppression {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
