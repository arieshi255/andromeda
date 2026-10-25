// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkInputData {
  pub __storage: [u8; 2512]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData"]
  pub const INPUT_DATA_OFFSET: usize = 0;
  #[doc = "source-name: InputData"]
  pub unsafe fn input_data(&self) -> crate::native::client::system::input::InputData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INPUT_DATA_OFFSET).cast())
  }
  #[doc = "source-name: InputData"]
  pub unsafe fn set_input_data(&mut self, value: crate::native::client::system::input::InputData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INPUT_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_input_data_members::AtkInputDataVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_input_data_members::AtkInputDataVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.CurrentGamepadInputsFilter"]
  pub const BASE_INPUT_DATA_CURRENT_GAMEPAD_INPUTS_FILTER_OFFSET: usize = 2483;
  #[doc = "source-name: InputData.CurrentGamepadInputsFilter"]
  pub unsafe fn base_input_data_current_gamepad_inputs_filter_ptr(
    &self
  ) -> *const crate::native::client::system::input::GamepadInputsFilter {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_CURRENT_GAMEPAD_INPUTS_FILTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.CurrentGamepadModifier"]
  pub const BASE_INPUT_DATA_CURRENT_GAMEPAD_MODIFIER_OFFSET: usize = 2452;
  #[doc = "source-name: InputData.CurrentGamepadModifier"]
  pub unsafe fn base_input_data_current_gamepad_modifier_ptr(
    &self
  ) -> *const crate::native::client::system::input::GamepadModifierFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_CURRENT_GAMEPAD_MODIFIER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.CurrentKeyModifier"]
  pub const BASE_INPUT_DATA_CURRENT_KEY_MODIFIER_OFFSET: usize = 2453;
  #[doc = "source-name: InputData.CurrentKeyModifier"]
  pub unsafe fn base_input_data_current_key_modifier_ptr(
    &self
  ) -> *const crate::native::client::system::input::KeyModifierFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_CURRENT_KEY_MODIFIER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.CurrentMouseDragButtons"]
  pub const BASE_INPUT_DATA_CURRENT_MOUSE_DRAG_BUTTONS_OFFSET: usize = 2476;
  #[doc = "source-name: InputData.CurrentMouseDragButtons"]
  pub unsafe fn base_input_data_current_mouse_drag_buttons_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_CURRENT_MOUSE_DRAG_BUTTONS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.CursorInputs"]
  pub const BASE_INPUT_DATA_CURSOR_INPUTS_OFFSET: usize = 1232;
  #[doc = "source-name: InputData.CursorInputs"]
  pub unsafe fn base_input_data_cursor_inputs_ptr(
    &self
  ) -> *const crate::native::client::system::input::CursorInputData {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_CURSOR_INPUTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.CursorPositionsChanged"]
  pub const BASE_INPUT_DATA_CURSOR_POSITIONS_CHANGED_OFFSET: usize = 2479;
  #[doc = "source-name: InputData.CursorPositionsChanged"]
  pub unsafe fn base_input_data_cursor_positions_changed_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_CURSOR_POSITIONS_CHANGED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.GamepadInputs"]
  pub const BASE_INPUT_DATA_GAMEPAD_INPUTS_OFFSET: usize = 8;
  #[doc = "source-name: InputData.GamepadInputs"]
  pub unsafe fn base_input_data_gamepad_inputs_ptr(
    &self
  ) -> *const crate::native::client::system::input::GamepadInputData {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_GAMEPAD_INPUTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.GamepadInputs2"]
  pub const BASE_INPUT_DATA_GAMEPAD_INPUTS2_OFFSET: usize = 596;
  #[doc = "source-name: InputData.GamepadInputs2"]
  pub unsafe fn base_input_data_gamepad_inputs2_ptr(
    &self
  ) -> *const crate::native::client::system::input::GamepadInputData {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_GAMEPAD_INPUTS2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.GamepadInputs2ButtonsChanged"]
  pub const BASE_INPUT_DATA_GAMEPAD_INPUTS2_BUTTONS_CHANGED_OFFSET: usize = 2478;
  #[doc = "source-name: InputData.GamepadInputs2ButtonsChanged"]
  pub unsafe fn base_input_data_gamepad_inputs2_buttons_changed_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_GAMEPAD_INPUTS2_BUTTONS_CHANGED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.GamepadInputsButtonsChanged"]
  pub const BASE_INPUT_DATA_GAMEPAD_INPUTS_BUTTONS_CHANGED_OFFSET: usize = 2482;
  #[doc = "source-name: InputData.GamepadInputsButtonsChanged"]
  pub unsafe fn base_input_data_gamepad_inputs_buttons_changed_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_GAMEPAD_INPUTS_BUTTONS_CHANGED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.InputCodeModifiedCallback"]
  pub const BASE_INPUT_DATA_INPUT_CODE_MODIFIED_CALLBACK_OFFSET: usize = 2504;
  #[doc = "source-name: InputData.InputCodeModifiedCallback"]
  pub unsafe fn base_input_data_input_code_modified_callback_ptr(
    &self
  ) -> *const *mut crate::native::client::system::input::input_data_members::InputCodeModifiedInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_INPUT_CODE_MODIFIED_CALLBACK_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.Keybinds"]
  pub const BASE_INPUT_DATA_KEYBINDS_OFFSET: usize = 2488;
  #[doc = "source-name: InputData.Keybinds"]
  pub unsafe fn base_input_data_keybinds_ptr(&self) -> *const *mut crate::native::client::system::input::Keybind {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_KEYBINDS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.KeyboardInputs"]
  pub const BASE_INPUT_DATA_KEYBOARD_INPUTS_OFFSET: usize = 1280;
  #[doc = "source-name: InputData.KeyboardInputs"]
  pub unsafe fn base_input_data_keyboard_inputs_ptr(
    &self
  ) -> *const crate::native::client::system::input::KeyboardInputData {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_KEYBOARD_INPUTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.KeyboardInputsChanged"]
  pub const BASE_INPUT_DATA_KEYBOARD_INPUTS_CHANGED_OFFSET: usize = 2480;
  #[doc = "source-name: InputData.KeyboardInputsChanged"]
  pub unsafe fn base_input_data_keyboard_inputs_changed_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_KEYBOARD_INPUTS_CHANGED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.NumKeybinds"]
  pub const BASE_INPUT_DATA_NUM_KEYBINDS_OFFSET: usize = 2484;
  #[doc = "source-name: InputData.NumKeybinds"]
  pub unsafe fn base_input_data_num_keybinds_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_NUM_KEYBINDS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.UIFilteredCursorInputs"]
  pub const BASE_INPUT_DATA_UI_FILTERED_CURSOR_INPUTS_OFFSET: usize = 1184;
  #[doc = "source-name: InputData.UIFilteredCursorInputs"]
  pub unsafe fn base_input_data_ui_filtered_cursor_inputs_ptr(
    &self
  ) -> *const crate::native::client::system::input::CursorInputData {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_UI_FILTERED_CURSOR_INPUTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.UIFilteredCursorInputsButtonsChanged"]
  pub const BASE_INPUT_DATA_UI_FILTERED_CURSOR_INPUTS_BUTTONS_CHANGED_OFFSET: usize = 2481;
  #[doc = "source-name: InputData.UIFilteredCursorInputsButtonsChanged"]
  pub unsafe fn base_input_data_ui_filtered_cursor_inputs_buttons_changed_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_UI_FILTERED_CURSOR_INPUTS_BUTTONS_CHANGED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkInputData {
  #[doc = "source-name: InputData.VirtualTable"]
  pub const BASE_INPUT_DATA_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: InputData.VirtualTable"]
  pub unsafe fn base_input_data_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::input::input_data_members::InputDataVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_INPUT_DATA_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
