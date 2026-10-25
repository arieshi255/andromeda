// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ModeUpdateOp {
  #[doc = "source-name: Type"]
  pub type_: crate::native::client::system::framework::environment_manager_members::ModeUpdateOpType,
  #[doc = "source-name: Param1"]
  pub param1: i16,
  #[doc = "source-name: Param2"]
  pub param2: i16,
  #[doc = "source-name: Param3"]
  pub param3: i16,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ModeUpdateOpType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModeUpdateOpType {
  #[doc = "source-name: Delay"]
  pub const DELAY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModeUpdateOpType {
  #[doc = "source-name: MakeBorderless"]
  pub const MAKE_BORDERLESS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModeUpdateOpType {
  #[doc = "source-name: MakeFullscreen"]
  pub const MAKE_FULLSCREEN: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModeUpdateOpType {
  #[doc = "source-name: MakeWindowed"]
  pub const MAKE_WINDOWED: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModeUpdateOpType {
  #[doc = "source-name: MakeWindowedAndResize"]
  pub const MAKE_WINDOWED_AND_RESIZE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModeUpdateOpType {
  #[doc = "source-name: Resize"]
  pub const RESIZE: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModeUpdateOpType {
  #[doc = "source-name: WaitUntilDeviceReady"]
  pub const WAIT_UNTIL_DEVICE_READY: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModeUpdateOpType {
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
pub struct SoundChannel(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundChannel {
  #[doc = "source-name: All"]
  pub const ALL: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundChannel {
  #[doc = "source-name: BGM"]
  pub const BGM: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundChannel {
  #[doc = "source-name: Environment"]
  pub const ENVIRONMENT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundChannel {
  #[doc = "source-name: Perform"]
  pub const PERFORM: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundChannel {
  #[doc = "source-name: SoundEffects"]
  pub const SOUND_EFFECTS: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundChannel {
  #[doc = "source-name: System"]
  pub const SYSTEM: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundChannel {
  #[doc = "source-name: Voice"]
  pub const VOICE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SoundChannel {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
