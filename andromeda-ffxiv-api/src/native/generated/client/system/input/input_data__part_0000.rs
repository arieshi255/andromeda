// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GamepadInputsFilter(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadInputsFilter {
  #[doc = "source-name: LeftStick"]
  pub const LEFT_STICK: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadInputsFilter {
  #[doc = "source-name: RightStick"]
  pub const RIGHT_STICK: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadInputsFilter {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GamepadModifierFlag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadModifierFlag {
  #[doc = "source-name: L1"]
  pub const L1: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadModifierFlag {
  #[doc = "source-name: L2"]
  pub const L2: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadModifierFlag {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadModifierFlag {
  #[doc = "source-name: R1"]
  pub const R1: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadModifierFlag {
  #[doc = "source-name: R2"]
  pub const R2: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadModifierFlag {
  #[doc = "source-name: Select"]
  pub const SELECT: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadModifierFlag {
  #[doc = "source-name: Start"]
  pub const START: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GamepadModifierFlag {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InputData {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table: *mut crate::native::client::system::input::input_data_members::InputDataVirtualTable,
  #[doc = "source-name: GamepadInputs"]
  pub gamepad_inputs: crate::native::client::system::input::GamepadInputData,
  #[doc = "source-name: GamepadInputs2"]
  pub gamepad_inputs2: crate::native::client::system::input::GamepadInputData,
  #[doc = "source-name: UIFilteredCursorInputs"]
  pub ui_filtered_cursor_inputs: crate::native::client::system::input::CursorInputData,
  #[doc = "source-name: CursorInputs"]
  pub cursor_inputs: crate::native::client::system::input::CursorInputData,
  #[doc = "source-name: KeyboardInputs"]
  pub keyboard_inputs: crate::native::client::system::input::KeyboardInputData,
  #[doc = "source-name: CurrentGamepadModifier"]
  pub current_gamepad_modifier: crate::native::client::system::input::GamepadModifierFlag,
  #[doc = "source-name: CurrentKeyModifier"]
  pub current_key_modifier: crate::native::client::system::input::KeyModifierFlag,
  pub __pad_0: [u8; 22],
  #[doc = "source-name: CurrentMouseDragButtons"]
  pub current_mouse_drag_buttons: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: GamepadInputs2ButtonsChanged"]
  pub gamepad_inputs2_buttons_changed: u8,
  #[doc = "source-name: CursorPositionsChanged"]
  pub cursor_positions_changed: u8,
  #[doc = "source-name: KeyboardInputsChanged"]
  pub keyboard_inputs_changed: u8,
  #[doc = "source-name: UIFilteredCursorInputsButtonsChanged"]
  pub ui_filtered_cursor_inputs_buttons_changed: u8,
  #[doc = "source-name: GamepadInputsButtonsChanged"]
  pub gamepad_inputs_buttons_changed: u8,
  #[doc = "source-name: CurrentGamepadInputsFilter"]
  pub current_gamepad_inputs_filter: crate::native::client::system::input::GamepadInputsFilter,
  #[doc = "source-name: NumKeybinds"]
  pub num_keybinds: i32,
  #[doc = "source-name: Keybinds"]
  pub keybinds: *mut crate::native::client::system::input::Keybind,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: InputCodeModifiedCallback"]
  pub input_code_modified_callback:
    *mut crate::native::client::system::input::input_data_members::InputCodeModifiedInterface
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct InputId(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: ACCESSIBILITY_COLORBLIND"]
  pub const ACCESSIBILITY_COLORBLIND: Self = Self(486);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: ATTACK"]
  pub const ATTACK: Self = Self(347);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: AUTORUN_KEY"]
  pub const AUTORUN_KEY: Self = Self(349);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: AUTORUN_PAD"]
  pub const AUTORUN_PAD: Self = Self(350);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: BOTTOM"]
  pub const BOTTOM: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: BUDDY_TARGET"]
  pub const BUDDY_TARGET: Self = Self(473);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_BACKWARD"]
  pub const CAMERA_BACKWARD: Self = Self(343);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_DOWN"]
  pub const CAMERA_DOWN: Self = Self(329);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_FOCUS"]
  pub const CAMERA_FOCUS: Self = Self(341);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_FORWARD"]
  pub const CAMERA_FORWARD: Self = Self(342);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_LEFT"]
  pub const CAMERA_LEFT: Self = Self(330);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_LOAD"]
  pub const CAMERA_LOAD: Self = Self(338);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_LOOKING"]
  pub const CAMERA_LOOKING: Self = Self(434);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_MODE"]
  pub const CAMERA_MODE: Self = Self(335);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_MOUSE_CANCEL"]
  pub const CAMERA_MOUSE_CANCEL: Self = Self(340);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_MOUSE_OK"]
  pub const CAMERA_MOUSE_OK: Self = Self(339);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_RESET"]
  pub const CAMERA_RESET: Self = Self(336);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_RIGHT"]
  pub const CAMERA_RIGHT: Self = Self(331);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_SAVE"]
  pub const CAMERA_SAVE: Self = Self(337);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_UP"]
  pub const CAMERA_UP: Self = Self(328);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_ZOOMIN"]
  pub const CAMERA_ZOOMIN: Self = Self(332);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_ZOOMMODE"]
  pub const CAMERA_ZOOMMODE: Self = Self(334);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAMERA_ZOOMOUT"]
  pub const CAMERA_ZOOMOUT: Self = Self(333);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAM_TILT_DOWN"]
  pub const CAM_TILT_DOWN: Self = Self(431);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CAM_TILT_UP"]
  pub const CAM_TILT_UP: Self = Self(430);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CANCEL"]
  pub const CANCEL: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CHATLOG_VIEWERMODE"]
  pub const CHATLOG_VIEWERMODE: Self = Self(470);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CIRCLE_1"]
  pub const CIRCLE_1: Self = Self(357);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CIRCLE_2"]
  pub const CIRCLE_2: Self = Self(358);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CIRCLE_3"]
  pub const CIRCLE_3: Self = Self(359);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CIRCLE_4"]
  pub const CIRCLE_4: Self = Self(360);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CIRCLE_ALL"]
  pub const CIRCLE_ALL: Self = Self(353);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CIRCLE_ENEMY"]
  pub const CIRCLE_ENEMY: Self = Self(356);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CIRCLE_PARTY"]
  pub const CIRCLE_PARTY: Self = Self(355);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CIRCLE_PC"]
  pub const CIRCLE_PC: Self = Self(354);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_ALLIANCE"]
  pub const CMD_ALLIANCE: Self = Self(300);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_ALLIANCE_ALWAYS"]
  pub const CMD_ALLIANCE_ALWAYS: Self = Self(319);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_BEGINNER"]
  pub const CMD_BEGINNER: Self = Self(301);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_BEGINNER_ALWAYS"]
  pub const CMD_BEGINNER_ALWAYS: Self = Self(320);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CHAT"]
  pub const CMD_CHAT: Self = Self(281);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_COMMAND"]
  pub const CMD_COMMAND: Self = Self(282);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL"]
  pub const CMD_CWLINKSHELL: Self = Self(487);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_1"]
  pub const CMD_CWLINKSHELL_1: Self = Self(494);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_1_ALWAYS"]
  pub const CMD_CWLINKSHELL_1_ALWAYS: Self = Self(503);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_2"]
  pub const CMD_CWLINKSHELL_2: Self = Self(495);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_2_ALWAYS"]
  pub const CMD_CWLINKSHELL_2_ALWAYS: Self = Self(504);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_3"]
  pub const CMD_CWLINKSHELL_3: Self = Self(496);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_3_ALWAYS"]
  pub const CMD_CWLINKSHELL_3_ALWAYS: Self = Self(505);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_4"]
  pub const CMD_CWLINKSHELL_4: Self = Self(497);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_4_ALWAYS"]
  pub const CMD_CWLINKSHELL_4_ALWAYS: Self = Self(506);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_5"]
  pub const CMD_CWLINKSHELL_5: Self = Self(498);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_5_ALWAYS"]
  pub const CMD_CWLINKSHELL_5_ALWAYS: Self = Self(507);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_6"]
  pub const CMD_CWLINKSHELL_6: Self = Self(499);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_6_ALWAYS"]
  pub const CMD_CWLINKSHELL_6_ALWAYS: Self = Self(508);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_7"]
  pub const CMD_CWLINKSHELL_7: Self = Self(500);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_7_ALWAYS"]
  pub const CMD_CWLINKSHELL_7_ALWAYS: Self = Self(509);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_8"]
  pub const CMD_CWLINKSHELL_8: Self = Self(501);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_8_ALWAYS"]
  pub const CMD_CWLINKSHELL_8_ALWAYS: Self = Self(510);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_ALWAYS"]
  pub const CMD_CWLINKSHELL_ALWAYS: Self = Self(488);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_ALWAYS_REV"]
  pub const CMD_CWLINKSHELL_ALWAYS_REV: Self = Self(502);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_CWLINKSHELL_REV"]
  pub const CMD_CWLINKSHELL_REV: Self = Self(493);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_FREECOM"]
  pub const CMD_FREECOM: Self = Self(299);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_FREECOM_ALWAYS"]
  pub const CMD_FREECOM_ALWAYS: Self = Self(318);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL"]
  pub const CMD_LINKSHELL: Self = Self(287);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_1"]
  pub const CMD_LINKSHELL_1: Self = Self(289);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_1_ALWAYS"]
  pub const CMD_LINKSHELL_1_ALWAYS: Self = Self(308);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_2"]
  pub const CMD_LINKSHELL_2: Self = Self(290);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_2_ALWAYS"]
  pub const CMD_LINKSHELL_2_ALWAYS: Self = Self(309);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_3"]
  pub const CMD_LINKSHELL_3: Self = Self(291);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_3_ALWAYS"]
  pub const CMD_LINKSHELL_3_ALWAYS: Self = Self(310);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_4"]
  pub const CMD_LINKSHELL_4: Self = Self(292);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_4_ALWAYS"]
  pub const CMD_LINKSHELL_4_ALWAYS: Self = Self(311);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_5"]
  pub const CMD_LINKSHELL_5: Self = Self(293);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_5_ALWAYS"]
  pub const CMD_LINKSHELL_5_ALWAYS: Self = Self(312);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_6"]
  pub const CMD_LINKSHELL_6: Self = Self(294);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_6_ALWAYS"]
  pub const CMD_LINKSHELL_6_ALWAYS: Self = Self(313);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_7"]
  pub const CMD_LINKSHELL_7: Self = Self(295);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_7_ALWAYS"]
  pub const CMD_LINKSHELL_7_ALWAYS: Self = Self(314);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_8"]
  pub const CMD_LINKSHELL_8: Self = Self(296);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_8_ALWAYS"]
  pub const CMD_LINKSHELL_8_ALWAYS: Self = Self(315);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_ALWAYS"]
  pub const CMD_LINKSHELL_ALWAYS: Self = Self(306);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_REV"]
  pub const CMD_LINKSHELL_REV: Self = Self(288);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_LINKSHELL_REV_ALWAYS"]
  pub const CMD_LINKSHELL_REV_ALWAYS: Self = Self(307);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_PARTY"]
  pub const CMD_PARTY: Self = Self(286);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_PARTY_ALWAYS"]
  pub const CMD_PARTY_ALWAYS: Self = Self(305);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_REPLY"]
  pub const CMD_REPLY: Self = Self(283);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_REPLY_ALWAYS"]
  pub const CMD_REPLY_ALWAYS: Self = Self(302);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_REPLY_REV"]
  pub const CMD_REPLY_REV: Self = Self(284);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_REPLY_REV_ALWAYS"]
  pub const CMD_REPLY_REV_ALWAYS: Self = Self(303);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_SAY"]
  pub const CMD_SAY: Self = Self(285);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_SAY_ALWAYS"]
  pub const CMD_SAY_ALWAYS: Self = Self(304);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_SHOUT"]
  pub const CMD_SHOUT: Self = Self(297);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_SHOUT_ALWAYS"]
  pub const CMD_SHOUT_ALWAYS: Self = Self(316);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_YELL"]
  pub const CMD_YELL: Self = Self(298);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CMD_YELL_ALWAYS"]
  pub const CMD_YELL_ALWAYS: Self = Self(317);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: COPY"]
  pub const COPY: Self = Self(22);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: CTRL"]
  pub const CTRL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: DELETE"]
  pub const DELETE: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: DOWN"]
  pub const DOWN: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: ESC"]
  pub const ESC: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: FACE"]
  pub const FACE: Self = Self(344);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: GROUP_POSE"]
  pub const GROUP_POSE: Self = Self(456);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HIDE"]
  pub const HIDE: Self = Self(21);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HIDE_GUI"]
  pub const HIDE_GUI: Self = Self(44);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_10_0"]
  pub const HOTBAR_10_0: Self = Self(174);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_10_1"]
  pub const HOTBAR_10_1: Self = Self(165);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_10_2"]
  pub const HOTBAR_10_2: Self = Self(166);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_10_3"]
  pub const HOTBAR_10_3: Self = Self(167);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_10_4"]
  pub const HOTBAR_10_4: Self = Self(168);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_10_5"]
  pub const HOTBAR_10_5: Self = Self(169);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_10_6"]
  pub const HOTBAR_10_6: Self = Self(170);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_10_7"]
  pub const HOTBAR_10_7: Self = Self(171);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_10_8"]
  pub const HOTBAR_10_8: Self = Self(172);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_10_9"]
  pub const HOTBAR_10_9: Self = Self(173);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_10_A"]
  pub const HOTBAR_10_A: Self = Self(175);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_10_B"]
  pub const HOTBAR_10_B: Self = Self(176);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_1_0"]
  pub const HOTBAR_1_0: Self = Self(66);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_1_1"]
  pub const HOTBAR_1_1: Self = Self(57);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_1_2"]
  pub const HOTBAR_1_2: Self = Self(58);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_1_3"]
  pub const HOTBAR_1_3: Self = Self(59);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_1_4"]
  pub const HOTBAR_1_4: Self = Self(60);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_1_5"]
  pub const HOTBAR_1_5: Self = Self(61);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_1_6"]
  pub const HOTBAR_1_6: Self = Self(62);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_1_7"]
  pub const HOTBAR_1_7: Self = Self(63);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_1_8"]
  pub const HOTBAR_1_8: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_1_9"]
  pub const HOTBAR_1_9: Self = Self(65);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_1_A"]
  pub const HOTBAR_1_A: Self = Self(67);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_1_B"]
  pub const HOTBAR_1_B: Self = Self(68);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_2_0"]
  pub const HOTBAR_2_0: Self = Self(78);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_2_1"]
  pub const HOTBAR_2_1: Self = Self(69);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_2_2"]
  pub const HOTBAR_2_2: Self = Self(70);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_2_3"]
  pub const HOTBAR_2_3: Self = Self(71);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_2_4"]
  pub const HOTBAR_2_4: Self = Self(72);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_2_5"]
  pub const HOTBAR_2_5: Self = Self(73);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_2_6"]
  pub const HOTBAR_2_6: Self = Self(74);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_2_7"]
  pub const HOTBAR_2_7: Self = Self(75);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_2_8"]
  pub const HOTBAR_2_8: Self = Self(76);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_2_9"]
  pub const HOTBAR_2_9: Self = Self(77);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_2_A"]
  pub const HOTBAR_2_A: Self = Self(79);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_2_B"]
  pub const HOTBAR_2_B: Self = Self(80);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_3_0"]
  pub const HOTBAR_3_0: Self = Self(90);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_3_1"]
  pub const HOTBAR_3_1: Self = Self(81);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_3_2"]
  pub const HOTBAR_3_2: Self = Self(82);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_3_3"]
  pub const HOTBAR_3_3: Self = Self(83);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_3_4"]
  pub const HOTBAR_3_4: Self = Self(84);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_3_5"]
  pub const HOTBAR_3_5: Self = Self(85);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_3_6"]
  pub const HOTBAR_3_6: Self = Self(86);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_3_7"]
  pub const HOTBAR_3_7: Self = Self(87);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_3_8"]
  pub const HOTBAR_3_8: Self = Self(88);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_3_9"]
  pub const HOTBAR_3_9: Self = Self(89);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_3_A"]
  pub const HOTBAR_3_A: Self = Self(91);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_3_B"]
  pub const HOTBAR_3_B: Self = Self(92);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_4_0"]
  pub const HOTBAR_4_0: Self = Self(102);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_4_1"]
  pub const HOTBAR_4_1: Self = Self(93);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_4_2"]
  pub const HOTBAR_4_2: Self = Self(94);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_4_3"]
  pub const HOTBAR_4_3: Self = Self(95);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_4_4"]
  pub const HOTBAR_4_4: Self = Self(96);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_4_5"]
  pub const HOTBAR_4_5: Self = Self(97);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_4_6"]
  pub const HOTBAR_4_6: Self = Self(98);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_4_7"]
  pub const HOTBAR_4_7: Self = Self(99);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_4_8"]
  pub const HOTBAR_4_8: Self = Self(100);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_4_9"]
  pub const HOTBAR_4_9: Self = Self(101);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_4_A"]
  pub const HOTBAR_4_A: Self = Self(103);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_4_B"]
  pub const HOTBAR_4_B: Self = Self(104);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_5_0"]
  pub const HOTBAR_5_0: Self = Self(114);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_5_1"]
  pub const HOTBAR_5_1: Self = Self(105);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_5_2"]
  pub const HOTBAR_5_2: Self = Self(106);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_5_3"]
  pub const HOTBAR_5_3: Self = Self(107);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_5_4"]
  pub const HOTBAR_5_4: Self = Self(108);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_5_5"]
  pub const HOTBAR_5_5: Self = Self(109);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_5_6"]
  pub const HOTBAR_5_6: Self = Self(110);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_5_7"]
  pub const HOTBAR_5_7: Self = Self(111);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_5_8"]
  pub const HOTBAR_5_8: Self = Self(112);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_5_9"]
  pub const HOTBAR_5_9: Self = Self(113);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_5_A"]
  pub const HOTBAR_5_A: Self = Self(115);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_5_B"]
  pub const HOTBAR_5_B: Self = Self(116);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_6_0"]
  pub const HOTBAR_6_0: Self = Self(126);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_6_1"]
  pub const HOTBAR_6_1: Self = Self(117);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_6_2"]
  pub const HOTBAR_6_2: Self = Self(118);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_6_3"]
  pub const HOTBAR_6_3: Self = Self(119);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_6_4"]
  pub const HOTBAR_6_4: Self = Self(120);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_6_5"]
  pub const HOTBAR_6_5: Self = Self(121);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_6_6"]
  pub const HOTBAR_6_6: Self = Self(122);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_6_7"]
  pub const HOTBAR_6_7: Self = Self(123);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_6_8"]
  pub const HOTBAR_6_8: Self = Self(124);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_6_9"]
  pub const HOTBAR_6_9: Self = Self(125);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_6_A"]
  pub const HOTBAR_6_A: Self = Self(127);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_6_B"]
  pub const HOTBAR_6_B: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_7_0"]
  pub const HOTBAR_7_0: Self = Self(138);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_7_1"]
  pub const HOTBAR_7_1: Self = Self(129);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_7_2"]
  pub const HOTBAR_7_2: Self = Self(130);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_7_3"]
  pub const HOTBAR_7_3: Self = Self(131);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_7_4"]
  pub const HOTBAR_7_4: Self = Self(132);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_7_5"]
  pub const HOTBAR_7_5: Self = Self(133);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_7_6"]
  pub const HOTBAR_7_6: Self = Self(134);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_7_7"]
  pub const HOTBAR_7_7: Self = Self(135);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_7_8"]
  pub const HOTBAR_7_8: Self = Self(136);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_7_9"]
  pub const HOTBAR_7_9: Self = Self(137);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_7_A"]
  pub const HOTBAR_7_A: Self = Self(139);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_7_B"]
  pub const HOTBAR_7_B: Self = Self(140);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_8_0"]
  pub const HOTBAR_8_0: Self = Self(150);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_8_1"]
  pub const HOTBAR_8_1: Self = Self(141);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_8_2"]
  pub const HOTBAR_8_2: Self = Self(142);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_8_3"]
  pub const HOTBAR_8_3: Self = Self(143);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_8_4"]
  pub const HOTBAR_8_4: Self = Self(144);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_8_5"]
  pub const HOTBAR_8_5: Self = Self(145);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_8_6"]
  pub const HOTBAR_8_6: Self = Self(146);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_8_7"]
  pub const HOTBAR_8_7: Self = Self(147);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_8_8"]
  pub const HOTBAR_8_8: Self = Self(148);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_8_9"]
  pub const HOTBAR_8_9: Self = Self(149);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_8_A"]
  pub const HOTBAR_8_A: Self = Self(151);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_8_B"]
  pub const HOTBAR_8_B: Self = Self(152);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_9_0"]
  pub const HOTBAR_9_0: Self = Self(162);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_9_1"]
  pub const HOTBAR_9_1: Self = Self(153);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_9_2"]
  pub const HOTBAR_9_2: Self = Self(154);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_9_3"]
  pub const HOTBAR_9_3: Self = Self(155);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_9_4"]
  pub const HOTBAR_9_4: Self = Self(156);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_9_5"]
  pub const HOTBAR_9_5: Self = Self(157);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_9_6"]
  pub const HOTBAR_9_6: Self = Self(158);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_9_7"]
  pub const HOTBAR_9_7: Self = Self(159);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_9_8"]
  pub const HOTBAR_9_8: Self = Self(160);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_9_9"]
  pub const HOTBAR_9_9: Self = Self(161);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_9_A"]
  pub const HOTBAR_9_A: Self = Self(163);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_9_B"]
  pub const HOTBAR_9_B: Self = Self(164);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_CONTENTS_ACT_L"]
  pub const HOTBAR_CONTENTS_ACT_L: Self = Self(189);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_CONTENTS_ACT_R"]
  pub const HOTBAR_CONTENTS_ACT_R: Self = Self(190);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_DOWN"]
  pub const HOTBAR_DOWN: Self = Self(46);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_EX_0"]
  pub const HOTBAR_EX_0: Self = Self(186);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_EX_1"]
  pub const HOTBAR_EX_1: Self = Self(177);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_EX_2"]
  pub const HOTBAR_EX_2: Self = Self(178);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_EX_3"]
  pub const HOTBAR_EX_3: Self = Self(179);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_EX_4"]
  pub const HOTBAR_EX_4: Self = Self(180);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_EX_5"]
  pub const HOTBAR_EX_5: Self = Self(181);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_EX_6"]
  pub const HOTBAR_EX_6: Self = Self(182);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_EX_7"]
  pub const HOTBAR_EX_7: Self = Self(183);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_EX_8"]
  pub const HOTBAR_EX_8: Self = Self(184);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_EX_9"]
  pub const HOTBAR_EX_9: Self = Self(185);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_EX_A"]
  pub const HOTBAR_EX_A: Self = Self(187);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_EX_B"]
  pub const HOTBAR_EX_B: Self = Self(188);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_SET_1"]
  pub const HOTBAR_SET_1: Self = Self(47);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_SET_10"]
  pub const HOTBAR_SET_10: Self = Self(56);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_SET_2"]
  pub const HOTBAR_SET_2: Self = Self(48);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_SET_3"]
  pub const HOTBAR_SET_3: Self = Self(49);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_SET_4"]
  pub const HOTBAR_SET_4: Self = Self(50);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_SET_5"]
  pub const HOTBAR_SET_5: Self = Self(51);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_SET_6"]
  pub const HOTBAR_SET_6: Self = Self(52);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_SET_7"]
  pub const HOTBAR_SET_7: Self = Self(53);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_SET_8"]
  pub const HOTBAR_SET_8: Self = Self(54);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_SET_9"]
  pub const HOTBAR_SET_9: Self = Self(55);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_SET_EX"]
  pub const HOTBAR_SET_EX: Self = Self(447);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOTBAR_UP"]
  pub const HOTBAR_UP: Self = Self(45);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_CHANGE"]
  pub const HOT_PAD_CHANGE: Self = Self(193);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_CONTENT"]
  pub const HOT_PAD_CONTENT: Self = Self(210);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_LD"]
  pub const HOT_PAD_LD: Self = Self(197);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_LD_L"]
  pub const HOT_PAD_LD_L: Self = Self(205);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_LD_R"]
  pub const HOT_PAD_LD_R: Self = Self(214);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_LEFT_TRG"]
  pub const HOT_PAD_LEFT_TRG: Self = Self(191);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_LL"]
  pub const HOT_PAD_LL: Self = Self(194);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_LL_L"]
  pub const HOT_PAD_LL_L: Self = Self(202);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_LL_R"]
  pub const HOT_PAD_LL_R: Self = Self(211);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_LR"]
  pub const HOT_PAD_LR: Self = Self(196);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_LR_L"]
  pub const HOT_PAD_LR_L: Self = Self(204);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_LR_R"]
  pub const HOT_PAD_LR_R: Self = Self(213);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_LU"]
  pub const HOT_PAD_LU: Self = Self(195);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_LU_L"]
  pub const HOT_PAD_LU_L: Self = Self(203);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_LU_R"]
  pub const HOT_PAD_LU_R: Self = Self(212);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_RD"]
  pub const HOT_PAD_RD: Self = Self(201);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_RD_L"]
  pub const HOT_PAD_RD_L: Self = Self(209);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_RD_R"]
  pub const HOT_PAD_RD_R: Self = Self(218);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_RIGHT_TRG"]
  pub const HOT_PAD_RIGHT_TRG: Self = Self(192);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_RL"]
  pub const HOT_PAD_RL: Self = Self(198);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_RL_L"]
  pub const HOT_PAD_RL_L: Self = Self(206);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_RL_R"]
  pub const HOT_PAD_RL_R: Self = Self(215);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_RR"]
  pub const HOT_PAD_RR: Self = Self(200);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_RR_L"]
  pub const HOT_PAD_RR_L: Self = Self(208);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_RR_R"]
  pub const HOT_PAD_RR_R: Self = Self(217);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_RU"]
  pub const HOT_PAD_RU: Self = Self(199);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_RU_L"]
  pub const HOT_PAD_RU_L: Self = Self(207);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_RU_R"]
  pub const HOT_PAD_RU_R: Self = Self(216);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_TOPAGE1"]
  pub const HOT_PAD_TOPAGE1: Self = Self(219);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_TOPAGE2"]
  pub const HOT_PAD_TOPAGE2: Self = Self(220);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_TOPAGE3"]
  pub const HOT_PAD_TOPAGE3: Self = Self(221);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_TOPAGE4"]
  pub const HOT_PAD_TOPAGE4: Self = Self(222);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_TOPAGE5"]
  pub const HOT_PAD_TOPAGE5: Self = Self(223);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_TOPAGE6"]
  pub const HOT_PAD_TOPAGE6: Self = Self(224);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_TOPAGE7"]
  pub const HOT_PAD_TOPAGE7: Self = Self(225);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HOT_PAD_TOPAGE8"]
  pub const HOT_PAD_TOPAGE8: Self = Self(226);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HUDLAYOUT_SET1"]
  pub const HUDLAYOUT_SET1: Self = Self(466);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HUDLAYOUT_SET2"]
  pub const HUDLAYOUT_SET2: Self = Self(467);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HUDLAYOUT_SET3"]
  pub const HUDLAYOUT_SET3: Self = Self(468);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: HUDLAYOUT_SET4"]
  pub const HUDLAYOUT_SET4: Self = Self(469);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: IDLING_CAMERA"]
  pub const IDLING_CAMERA: Self = Self(457);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: JUMP"]
  pub const JUMP: Self = Self(348);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: KEY_SCREENSHOT"]
  pub const KEY_SCREENSHOT: Self = Self(555);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: LEFT"]
  pub const LEFT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MACRO_FORCED_OUTAGE"]
  pub const MACRO_FORCED_OUTAGE: Self = Self(445);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MASTER_VOLUME_MUTE"]
  pub const MASTER_VOLUME_MUTE: Self = Self(459);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU"]
  pub const MENU: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_ACCESSIBILITY_FILTER"]
  pub const MENU_ACCESSIBILITY_FILTER: Self = Self(444);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_ACHIVE"]
  pub const MENU_ACHIVE: Self = Self(246);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_ACTION"]
  pub const MENU_ACTION: Self = Self(244);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_ADVENTURE_NOTEBOOK"]
  pub const MENU_ADVENTURE_NOTEBOOK: Self = Self(442);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_AETHER_CURRENT"]
  pub const MENU_AETHER_CURRENT: Self = Self(454);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_ALERM"]
  pub const MENU_ALERM: Self = Self(490);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_AOZ"]
  pub const MENU_AOZ: Self = Self(491);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_ARMORY"]
  pub const MENU_ARMORY: Self = Self(261);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_BAG"]
  pub const MENU_BAG: Self = Self(251);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_BANNER_LIST"]
  pub const MENU_BANNER_LIST: Self = Self(515);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_BEGINNERS_MANSION"]
  pub const MENU_BEGINNERS_MANSION: Self = Self(464);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_BEGINNER_CHANNEL_LIST"]
  pub const MENU_BEGINNER_CHANNEL_LIST: Self = Self(465);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_BLACK_LIST"]
  pub const MENU_BLACK_LIST: Self = Self(274);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_BUDDY"]
  pub const MENU_BUDDY: Self = Self(267);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_BUDDY_BAG"]
  pub const MENU_BUDDY_BAG: Self = Self(480);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_CHARA_CARD"]
  pub const MENU_CHARA_CARD: Self = Self(517);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_CIRCLE_LIST"]
  pub const MENU_CIRCLE_LIST: Self = Self(277);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_CIRCLE_RECRUIT"]
  pub const MENU_CIRCLE_RECRUIT: Self = Self(278);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_CONFIG"]
  pub const MENU_CONFIG: Self = Self(241);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_CONTACTLIST"]
  pub const MENU_CONTACTLIST: Self = Self(472);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_CONTENT"]
  pub const MENU_CONTENT: Self = Self(242);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_CONTENTS_GENERAL"]
  pub const MENU_CONTENTS_GENERAL: Self = Self(461);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_CONTENTS_NOTEBOOK"]
  pub const MENU_CONTENTS_NOTEBOOK: Self = Self(437);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_CONTENTS_REPLAY"]
  pub const MENU_CONTENTS_REPLAY: Self = Self(481);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_CONTENT_INFO"]
  pub const MENU_CONTENT_INFO: Self = Self(266);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_COUNTDOWN"]
  pub const MENU_COUNTDOWN: Self = Self(471);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_CRAFT"]
  pub const MENU_CRAFT: Self = Self(252);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_CURRENCY"]
  pub const MENU_CURRENCY: Self = Self(455);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_CWLINKSHELL"]
  pub const MENU_CWLINKSHELL: Self = Self(489);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_EMOTE"]
  pub const MENU_EMOTE: Self = Self(254);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_EVENT_BAG"]
  pub const MENU_EVENT_BAG: Self = Self(275);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_FACE_ACCESSORY"]
  pub const MENU_FACE_ACCESSORY: Self = Self(519);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_FAITH"]
  pub const MENU_FAITH: Self = Self(511);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_FATE_PROGRESS"]
  pub const MENU_FATE_PROGRESS: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_FIELD_MARK"]
  pub const MENU_FIELD_MARK: Self = Self(435);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_FISH"]
  pub const MENU_FISH: Self = Self(239);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_FISH_GUIDE"]
  pub const MENU_FISH_GUIDE: Self = Self(269);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_FREECOM"]
  pub const MENU_FREECOM: Self = Self(245);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_FRIEND_LIST"]
  pub const MENU_FRIEND_LIST: Self = Self(273);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_GATHER"]
  pub const MENU_GATHER: Self = Self(248);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_GEAR_SET"]
  pub const MENU_GEAR_SET: Self = Self(458);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_GOLD_SAUCER"]
  pub const MENU_GOLD_SAUCER: Self = Self(453);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_GROUND_MOUNT_SPEED"]
  pub const MENU_GROUND_MOUNT_SPEED: Self = Self(477);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_HOUSING"]
  pub const MENU_HOUSING: Self = Self(432);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_HOWTO"]
  pub const MENU_HOWTO: Self = Self(263);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_JOURNAL"]
  pub const MENU_JOURNAL: Self = Self(247);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_KEYBIND"]
  pub const MENU_KEYBIND: Self = Self(264);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_LAYOUT"]
  pub const MENU_LAYOUT: Self = Self(258);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_LFG"]
  pub const MENU_LFG: Self = Self(276);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_LINKSHELL"]
  pub const MENU_LINKSHELL: Self = Self(249);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_LOGCOLOR"]
  pub const MENU_LOGCOLOR: Self = Self(265);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_MACRO"]
  pub const MENU_MACRO: Self = Self(259);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_MAIN"]
  pub const MENU_MAIN: Self = Self(237);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_MAP"]
  pub const MENU_MAP: Self = Self(253);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_MARK"]
  pub const MENU_MARK: Self = Self(257);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_MCGUFFIN"]
  pub const MENU_MCGUFFIN: Self = Self(279);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InputId {
  #[doc = "source-name: MENU_MINION_NOTEBOOK"]
  pub const MENU_MINION_NOTEBOOK: Self = Self(441);
}
