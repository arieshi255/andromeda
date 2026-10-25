// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct UIInputData {
  pub __storage: [u8; 2608]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIInputData {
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
impl UIInputData {
  #[doc = "source-name: UserFileEvent"]
  pub const USER_FILE_EVENT_OFFSET: usize = 2512;
  #[doc = "source-name: UserFileEvent"]
  pub unsafe fn user_file_event(&self) -> crate::native::client::ui::misc::user_file_manager_members::UserFileEvent {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::USER_FILE_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: UserFileEvent"]
  pub unsafe fn set_user_file_event(
    &mut self,
    value: crate::native::client::ui::misc::user_file_manager_members::UserFileEvent
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::USER_FILE_EVENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIInputData {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::ui_input_data_members::UIInputDataVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::ui_input_data_members::UIInputDataVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIInputData {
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
impl UIInputData {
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
impl UIInputData {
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
impl UIInputData {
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
impl UIInputData {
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
impl UIInputData {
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
impl UIInputData {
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
impl UIInputData {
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
impl UIInputData {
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
impl UIInputData {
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
impl UIInputData {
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
impl UIInputData {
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
impl UIInputData {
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
impl UIInputData {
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
impl UIInputData {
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
impl UIInputData {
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
impl UIInputData {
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
impl UIInputData {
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
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIInputData {
  #[doc = "source-name: UserFileEvent.CharacterContentId"]
  pub const BASE_USER_FILE_EVENT_CHARACTER_CONTENT_ID_OFFSET: usize = 2520;
  #[doc = "source-name: UserFileEvent.CharacterContentId"]
  pub unsafe fn base_user_file_event_character_content_id_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_CHARACTER_CONTENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIInputData {
  #[doc = "source-name: UserFileEvent.HasChanges"]
  pub const BASE_USER_FILE_EVENT_HAS_CHANGES_OFFSET: usize = 2580;
  #[doc = "source-name: UserFileEvent.HasChanges"]
  pub unsafe fn base_user_file_event_has_changes_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_HAS_CHANGES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIInputData {
  #[doc = "source-name: UserFileEvent.IsSavePending"]
  pub const BASE_USER_FILE_EVENT_IS_SAVE_PENDING_OFFSET: usize = 2581;
  #[doc = "source-name: UserFileEvent.IsSavePending"]
  pub unsafe fn base_user_file_event_is_save_pending_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_IS_SAVE_PENDING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIInputData {
  #[doc = "source-name: UserFileEvent.IsVirtual"]
  pub const BASE_USER_FILE_EVENT_IS_VIRTUAL_OFFSET: usize = 2582;
  #[doc = "source-name: UserFileEvent.IsVirtual"]
  pub unsafe fn base_user_file_event_is_virtual_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_IS_VIRTUAL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIInputData {
  #[doc = "source-name: UserFileEvent.TempDataBytesWritten"]
  pub const BASE_USER_FILE_EVENT_TEMP_DATA_BYTES_WRITTEN_OFFSET: usize = 2544;
  #[doc = "source-name: UserFileEvent.TempDataBytesWritten"]
  pub unsafe fn base_user_file_event_temp_data_bytes_written_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_TEMP_DATA_BYTES_WRITTEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIInputData {
  #[doc = "source-name: UserFileEvent.TempDataPtr"]
  pub const BASE_USER_FILE_EVENT_TEMP_DATA_PTR_OFFSET: usize = 2536;
  #[doc = "source-name: UserFileEvent.TempDataPtr"]
  pub unsafe fn base_user_file_event_temp_data_ptr_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_TEMP_DATA_PTR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIInputData {
  #[doc = "source-name: UserFileEvent.Unk3C"]
  pub const BASE_USER_FILE_EVENT_UNK3C_OFFSET: usize = 2572;
  #[doc = "source-name: UserFileEvent.Unk3C"]
  pub unsafe fn base_user_file_event_unk3c_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_UNK3C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIInputData {
  #[doc = "source-name: UserFileEvent.Unk40"]
  pub const BASE_USER_FILE_EVENT_UNK40_OFFSET: usize = 2576;
  #[doc = "source-name: UserFileEvent.Unk40"]
  pub unsafe fn base_user_file_event_unk40_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_UNK40_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIInputData {
  #[doc = "source-name: UserFileEvent.UserFileManager"]
  pub const BASE_USER_FILE_EVENT_USER_FILE_MANAGER_OFFSET: usize = 2528;
  #[doc = "source-name: UserFileEvent.UserFileManager"]
  pub unsafe fn base_user_file_event_user_file_manager_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_USER_FILE_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIInputData {
  #[doc = "source-name: UserFileEvent.VirtualTable"]
  pub const BASE_USER_FILE_EVENT_VIRTUAL_TABLE_OFFSET: usize = 2512;
  #[doc = "source-name: UserFileEvent.VirtualTable"]  pub unsafe fn base_user_file_event_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::misc::user_file_manager_members::user_file_event_members::UserFileEventVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIInputData {
  #[doc = "source-name: UserFileEvent._fileName"]
  pub const BASE_USER_FILE_EVENT__FILE_NAME_OFFSET: usize = 2560;
  #[doc = "source-name: UserFileEvent._fileName"]
  pub unsafe fn base_user_file_event__file_name_ptr(&self) -> *const [u8; 12] {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT__FILE_NAME_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::UIInputData {
  /// source-name: FilterDragInputs
  /// Generated native callable for FilterDragInputs.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn filter_drag_inputs_1f17aeaad5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1f17aeaad5c4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::UIInputData {
  /// source-name: FilterGamepadInputs
  /// Generated native callable for FilterGamepadInputs.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn filter_gamepad_inputs_ccaad929aa<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ccaad929aa3d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}