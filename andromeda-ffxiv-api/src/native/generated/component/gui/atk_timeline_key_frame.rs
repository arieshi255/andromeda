// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AtkTimelineInterpolation(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineInterpolation {
  #[doc = "source-name: Linear"]
  pub const LINEAR: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineInterpolation {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineInterpolation {
  #[doc = "source-name: Smooth"]
  pub const SMOOTH: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineInterpolation {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AtkTimelineKeyFrame {
  #[doc = "source-name: SpeedCoefficient1"]
  pub speed_coefficient1: f32,
  #[doc = "source-name: SpeedCoefficient2"]
  pub speed_coefficient2: f32,
  #[doc = "source-name: FrameIdx"]
  pub frame_idx: u16,
  #[doc = "source-name: Interpolation"]
  pub interpolation: crate::native::component::gui::AtkTimelineInterpolation,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: Value"]
  pub value: crate::native::component::gui::AtkTimelineKeyValue
}
