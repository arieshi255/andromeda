// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Balloon {
  #[doc = "source-name: DefaultBalloonId"]
  pub default_balloon_id: u16,
  #[doc = "source-name: NowPlayingBalloonId"]
  pub now_playing_balloon_id: u16,
  #[doc = "source-name: PlayTimer"]
  pub play_timer: f32,
  #[doc = "source-name: Type"]
  pub type_: crate::native::client::game::BalloonType,
  #[doc = "source-name: State"]
  pub state: crate::native::client::game::BalloonState,
  #[doc = "source-name: Text"]
  pub text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: UnkBool"]
  pub unk_bool: u8,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BalloonState(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalloonState {
  #[doc = "source-name: Active"]
  pub const ACTIVE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalloonState {
  #[doc = "source-name: Closing"]
  pub const CLOSING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalloonState {
  #[doc = "source-name: Inactive"]
  pub const INACTIVE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalloonState {
  #[doc = "source-name: Waiting"]
  pub const WAITING: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalloonState {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BalloonType(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalloonType {
  #[doc = "source-name: Timer"]
  pub const TIMER: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalloonType {
  #[doc = "source-name: Unknown"]
  pub const UNKNOWN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BalloonType {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
