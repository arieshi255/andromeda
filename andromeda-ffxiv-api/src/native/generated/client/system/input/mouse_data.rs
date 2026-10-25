// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct CursorInputData {
  #[doc = "source-name: PositionX"]
  pub position_x: i32,
  #[doc = "source-name: PositionY"]
  pub position_y: i32,
  #[doc = "source-name: MouseWheel"]
  pub mouse_wheel: i32,
  #[doc = "source-name: MouseButtonHeldFlags"]
  pub mouse_button_held_flags: crate::native::client::system::input::MouseButtonFlags,
  #[doc = "source-name: MouseButtonPressedFlags"]
  pub mouse_button_pressed_flags: crate::native::client::system::input::MouseButtonFlags,
  #[doc = "source-name: MouseButtonReleasedFlags"]
  pub mouse_button_released_flags: crate::native::client::system::input::MouseButtonFlags,
  #[doc = "source-name: MouseButtonHeldThrottledFlags"]
  pub mouse_button_held_throttled_flags: crate::native::client::system::input::MouseButtonFlags,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: DeltaX"]
  pub delta_x: i32,
  #[doc = "source-name: DeltaY"]
  pub delta_y: i32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: IsGameWindowFocused"]
  pub is_game_window_focused: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MouseButtonFlags(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseButtonFlags {
  #[doc = "source-name: LBUTTON"]
  pub const LBUTTON: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseButtonFlags {
  #[doc = "source-name: MBUTTON"]
  pub const MBUTTON: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseButtonFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseButtonFlags {
  #[doc = "source-name: RBUTTON"]
  pub const RBUTTON: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseButtonFlags {
  #[doc = "source-name: XBUTTON1"]
  pub const XBUTTON1: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseButtonFlags {
  #[doc = "source-name: XBUTTON2"]
  pub const XBUTTON2: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MouseButtonFlags {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
