// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GamepadButtonsFlags(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: Circle"]
  pub const CIRCLE: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: Cross"]
  pub const CROSS: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: DPadDown"]
  pub const D_PAD_DOWN: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: DPadLeft"]
  pub const D_PAD_LEFT: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: DPadRight"]
  pub const D_PAD_RIGHT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: DPadUp"]
  pub const D_PAD_UP: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: L1"]
  pub const L1: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: L2"]
  pub const L2: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: L3"]
  pub const L3: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: R1"]
  pub const R1: Self = Self(2048);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: R2"]
  pub const R2: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: R3"]
  pub const R3: Self = Self(8192);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: Select"]
  pub const SELECT: Self = Self(16384);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: Square"]
  pub const SQUARE: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: Start"]
  pub const START: Self = Self(32768);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  #[doc = "source-name: Triangle"]
  pub const TRIANGLE: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadButtonsFlags {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct GamepadInputData {
  #[doc = "source-name: LeftStickX"]
  pub left_stick_x: i32,
  #[doc = "source-name: LeftStickY"]
  pub left_stick_y: i32,
  #[doc = "source-name: RightStickX"]
  pub right_stick_x: i32,
  #[doc = "source-name: RightStickY"]
  pub right_stick_y: i32,
  #[doc = "source-name: Buttons"]
  pub buttons: crate::native::client::system::input::GamepadButtonsFlags,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: ButtonsPressed"]
  pub buttons_pressed: crate::native::client::system::input::GamepadButtonsFlags,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: ButtonsReleased"]
  pub buttons_released: crate::native::client::system::input::GamepadButtonsFlags,
  pub __pad_2: [u8; 6],
  #[doc = "source-name: ButtonsRepeat"]
  pub buttons_repeat: crate::native::client::system::input::GamepadButtonsFlags,
  pub __pad_3: [u8; 2],
  #[doc = "source-name: Square"]
  pub square: f32,
  #[doc = "source-name: Cross"]
  pub cross: f32,
  #[doc = "source-name: Circle"]
  pub circle: f32,
  #[doc = "source-name: Triangle"]
  pub triangle: f32,
  #[doc = "source-name: L1"]
  pub l1: f32,
  #[doc = "source-name: R1"]
  pub r1: f32,
  #[doc = "source-name: L2"]
  pub l2: f32,
  #[doc = "source-name: R2"]
  pub r2: f32,
  pub __pad_4: [u8; 4],
  #[doc = "source-name: Start"]
  pub start: f32,
  #[doc = "source-name: L3"]
  pub l3: f32,
  #[doc = "source-name: R3"]
  pub r3: f32,
  #[doc = "source-name: PSButton"]
  pub ps_button: f32,
  #[doc = "source-name: Select"]
  pub select: f32,
  #[doc = "source-name: MuteButton"]
  pub mute_button: f32,
  pub __pad_5: [u8; 68],
  #[doc = "source-name: LeftStickLeft"]
  pub left_stick_left: f32,
  #[doc = "source-name: LeftStickRight"]
  pub left_stick_right: f32,
  pub __pad_6: [u8; 24],
  #[doc = "source-name: LeftStickUp"]
  pub left_stick_up: f32,
  #[doc = "source-name: LeftStickDown"]
  pub left_stick_down: f32,
  pub __pad_7: [u8; 24],
  #[doc = "source-name: RightStickLeft"]
  pub right_stick_left: f32,
  #[doc = "source-name: RightStickRight"]
  pub right_stick_right: f32,
  pub __pad_8: [u8; 88],
  #[doc = "source-name: RightStickUp"]
  pub right_stick_up: f32,
  #[doc = "source-name: RightStickDown"]
  pub right_stick_down: f32,
  pub __pad_9: [u8; 56],
  #[doc = "source-name: DPadLeft"]
  pub d_pad_left: f32,
  #[doc = "source-name: DPadRight"]
  pub d_pad_right: f32,
  #[doc = "source-name: DPadUp"]
  pub d_pad_up: f32,
  #[doc = "source-name: DPadDown"]
  pub d_pad_down: f32,
  pub __tail: [u8; 184]
}
