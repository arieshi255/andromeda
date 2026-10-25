// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkTimelineKeyGroup {
  #[doc = "source-name: KeyFrameCount"]
  pub key_frame_count: u16,
  #[doc = "source-name: Type"]
  pub type_: crate::native::component::gui::AtkTimelineKeyGroupType,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: KeyFrames"]
  pub key_frames: *mut crate::native::component::gui::AtkTimelineKeyFrame
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AtkTimelineKeyGroupType(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyGroupType {
  #[doc = "source-name: Byte"]
  pub const BYTE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyGroupType {
  #[doc = "source-name: Float"]
  pub const FLOAT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyGroupType {
  #[doc = "source-name: Float2"]
  pub const FLOAT2: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyGroupType {
  #[doc = "source-name: Label"]
  pub const LABEL: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyGroupType {
  #[doc = "source-name: NodeTint"]
  pub const NODE_TINT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyGroupType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(65535);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyGroupType {
  #[doc = "source-name: RGB"]
  pub const RGB: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyGroupType {
  #[doc = "source-name: Short"]
  pub const SHORT: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyGroupType {
  #[doc = "source-name: UShort"]
  pub const U_SHORT: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTimelineKeyGroupType {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}
