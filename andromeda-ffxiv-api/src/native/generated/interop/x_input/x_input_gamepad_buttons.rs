// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct XInputGamepadButtons(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl XInputGamepadButtons {
  #[doc = "source-name: A"]
  pub const A: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl XInputGamepadButtons {
  #[doc = "source-name: B"]
  pub const B: Self = Self(8192);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl XInputGamepadButtons {
  #[doc = "source-name: BACK"]
  pub const BACK: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl XInputGamepadButtons {
  #[doc = "source-name: DPAD_DOWN"]
  pub const DPAD_DOWN: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl XInputGamepadButtons {
  #[doc = "source-name: DPAD_LEFT"]
  pub const DPAD_LEFT: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl XInputGamepadButtons {
  #[doc = "source-name: DPAD_RIGHT"]
  pub const DPAD_RIGHT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl XInputGamepadButtons {
  #[doc = "source-name: DPAD_UP"]
  pub const DPAD_UP: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl XInputGamepadButtons {
  #[doc = "source-name: LEFT_SHOULDER"]
  pub const LEFT_SHOULDER: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl XInputGamepadButtons {
  #[doc = "source-name: LEFT_THUMB"]
  pub const LEFT_THUMB: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl XInputGamepadButtons {
  #[doc = "source-name: RIGHT_SHOULDER"]
  pub const RIGHT_SHOULDER: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl XInputGamepadButtons {
  #[doc = "source-name: RIGHT_THUMB"]
  pub const RIGHT_THUMB: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl XInputGamepadButtons {
  #[doc = "source-name: START"]
  pub const START: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl XInputGamepadButtons {
  #[doc = "source-name: X"]
  pub const X: Self = Self(16384);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl XInputGamepadButtons {
  #[doc = "source-name: Y"]
  pub const Y: Self = Self(32768);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl XInputGamepadButtons {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}
