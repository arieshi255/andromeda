// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentTextInput {
  pub __storage: [u8; 1544]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase"]
  pub const ATK_COMPONENT_INPUT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentInputBase"]
  pub unsafe fn atk_component_input_base(&self) -> crate::native::component::gui::AtkComponentInputBase {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ATK_COMPONENT_INPUT_BASE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AtkComponentInputBase"]
  pub unsafe fn set_atk_component_input_base(&mut self, value: crate::native::component::gui::AtkComponentInputBase) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_COMPONENT_INPUT_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkHistoryIndex"]
  pub const ATK_HISTORY_INDEX_OFFSET: usize = 626;
  #[doc = "source-name: AtkHistoryIndex"]
  pub unsafe fn atk_history_index(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_HISTORY_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: AtkHistoryIndex"]
  pub unsafe fn set_atk_history_index(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_HISTORY_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkTextInputEventInterface"]
  pub const ATK_TEXT_INPUT_EVENT_INTERFACE_OFFSET: usize = 480;
  #[doc = "source-name: AtkTextInputEventInterface"]
  pub unsafe fn atk_text_input_event_interface(
    &self
  ) -> crate::native::component::gui::atk_text_input_members::AtkTextInputEventInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ATK_TEXT_INPUT_EVENT_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AtkTextInputEventInterface"]
  pub unsafe fn set_atk_text_input_event_interface(
    &mut self,
    value: crate::native::component::gui::atk_text_input_members::AtkTextInputEventInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_TEXT_INPUT_EVENT_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AutoTranslateMenuBackground"]
  pub const AUTO_TRANSLATE_MENU_BACKGROUND_OFFSET: usize = 1080;
  #[doc = "source-name: AutoTranslateMenuBackground"]
  pub unsafe fn auto_translate_menu_background(&self) -> *mut crate::native::component::gui::AtkNineGridNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::AUTO_TRANSLATE_MENU_BACKGROUND_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AutoTranslateMenuBackground"]
  pub unsafe fn set_auto_translate_menu_background(
    &mut self,
    value: *mut crate::native::component::gui::AtkNineGridNode
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AUTO_TRANSLATE_MENU_BACKGROUND_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AutoTranslateMenuNode"]
  pub const AUTO_TRANSLATE_MENU_NODE_OFFSET: usize = 984;
  #[doc = "source-name: AutoTranslateMenuNode"]
  pub unsafe fn auto_translate_menu_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::AUTO_TRANSLATE_MENU_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AutoTranslateMenuNode"]
  pub unsafe fn set_auto_translate_menu_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AUTO_TRANSLATE_MENU_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AutoTranslateMenuPageInfoTextNode"]
  pub const AUTO_TRANSLATE_MENU_PAGE_INFO_TEXT_NODE_OFFSET: usize = 1072;
  #[doc = "source-name: AutoTranslateMenuPageInfoTextNode"]
  pub unsafe fn auto_translate_menu_page_info_text_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::AUTO_TRANSLATE_MENU_PAGE_INFO_TEXT_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AutoTranslateMenuPageInfoTextNode"]
  pub unsafe fn set_auto_translate_menu_page_info_text_node(
    &mut self,
    value: *mut crate::native::component::gui::AtkTextNode
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AUTO_TRANSLATE_MENU_PAGE_INFO_TEXT_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AvailableCharsTextNode"]
  pub const AVAILABLE_CHARS_TEXT_NODE_OFFSET: usize = 968;
  #[doc = "source-name: AvailableCharsTextNode"]
  pub unsafe fn available_chars_text_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::AVAILABLE_CHARS_TEXT_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AvailableCharsTextNode"]
  pub unsafe fn set_available_chars_text_node(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AVAILABLE_CHARS_TEXT_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AvailableLines"]
  pub const AVAILABLE_LINES_OFFSET: usize = 856;
  #[doc = "source-name: AvailableLines"]
  pub unsafe fn available_lines(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AVAILABLE_LINES_OFFSET).cast())
  }
  #[doc = "source-name: AvailableLines"]
  pub unsafe fn set_available_lines(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AVAILABLE_LINES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AvailableLinesTextNode"]
  pub const AVAILABLE_LINES_TEXT_NODE_OFFSET: usize = 960;
  #[doc = "source-name: AvailableLinesTextNode"]
  pub unsafe fn available_lines_text_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::AVAILABLE_LINES_TEXT_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AvailableLinesTextNode"]
  pub unsafe fn set_available_lines_text_node(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AVAILABLE_LINES_TEXT_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: CompletionOffset"]
  pub const COMPLETION_OFFSET_OFFSET: usize = 992;
  #[doc = "source-name: CompletionOffset"]
  pub unsafe fn completion_offset(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPLETION_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: CompletionOffset"]
  pub unsafe fn set_completion_offset(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPLETION_OFFSET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: ComponentTextData"]
  pub const COMPONENT_TEXT_DATA_OFFSET: usize = 496;
  #[doc = "source-name: ComponentTextData"]
  pub unsafe fn component_text_data(&self) -> crate::native::component::gui::AtkUldComponentDataTextInput {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPONENT_TEXT_DATA_OFFSET).cast())
  }
  #[doc = "source-name: ComponentTextData"]
  pub unsafe fn set_component_text_data(&mut self, value: crate::native::component::gui::AtkUldComponentDataTextInput) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPONENT_TEXT_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: ContainingAddon2"]
  pub const CONTAINING_ADDON2_OFFSET: usize = 976;
  #[doc = "source-name: ContainingAddon2"]
  pub unsafe fn containing_addon2(&self) -> *mut crate::native::component::gui::AtkUnitBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINING_ADDON2_OFFSET).cast())
  }
  #[doc = "source-name: ContainingAddon2"]
  pub unsafe fn set_containing_addon2(&mut self, value: *mut crate::native::component::gui::AtkUnitBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTAINING_ADDON2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: EnableFocusSounds"]
  pub const ENABLE_FOCUS_SOUNDS_OFFSET: usize = 638;
  #[doc = "source-name: EnableFocusSounds"]
  pub unsafe fn enable_focus_sounds(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENABLE_FOCUS_SOUNDS_OFFSET).cast())
  }
  #[doc = "source-name: EnableFocusSounds"]
  pub unsafe fn set_enable_focus_sounds(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ENABLE_FOCUS_SOUNDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: EnableTabCallback"]
  pub const ENABLE_TAB_CALLBACK_OFFSET: usize = 637;
  #[doc = "source-name: EnableTabCallback"]
  pub unsafe fn enable_tab_callback(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENABLE_TAB_CALLBACK_OFFSET).cast())
  }
  #[doc = "source-name: EnableTabCallback"]
  pub unsafe fn set_enable_tab_callback(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ENABLE_TAB_CALLBACK_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: Enabled"]
  pub const ENABLED_OFFSET: usize = 632;
  #[doc = "source-name: Enabled"]
  pub unsafe fn enabled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENABLED_OFFSET).cast())
  }
  #[doc = "source-name: Enabled"]
  pub unsafe fn set_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENABLED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: HandlerValues"]
  pub const HANDLER_VALUES_OFFSET: usize = 1328;
  #[doc = "source-name: HandlerValues"]
  pub unsafe fn handler_values(
    &self
  ) -> crate::native::component::gui::atk_component_text_input_members::TextInputHandlerValues {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HANDLER_VALUES_OFFSET).cast())
  }
  #[doc = "source-name: HandlerValues"]
  pub unsafe fn set_handler_values(
    &mut self,
    value: crate::native::component::gui::atk_component_text_input_members::TextInputHandlerValues
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HANDLER_VALUES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: HighlightedAutoTranslateOptionColorPrefix"]
  pub const HIGHLIGHTED_AUTO_TRANSLATE_OPTION_COLOR_PREFIX_OFFSET: usize = 1112;
  #[doc = "source-name: HighlightedAutoTranslateOptionColorPrefix"]
  pub unsafe fn highlighted_auto_translate_option_color_prefix(
    &self
  ) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HIGHLIGHTED_AUTO_TRANSLATE_OPTION_COLOR_PREFIX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HighlightedAutoTranslateOptionColorPrefix"]
  pub unsafe fn set_highlighted_auto_translate_option_color_prefix(
    &mut self,
    value: crate::native::client::system::string::Utf8String
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HIGHLIGHTED_AUTO_TRANSLATE_OPTION_COLOR_PREFIX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: HighlightedAutoTranslateOptionColorSuffix"]
  pub const HIGHLIGHTED_AUTO_TRANSLATE_OPTION_COLOR_SUFFIX_OFFSET: usize = 1216;
  #[doc = "source-name: HighlightedAutoTranslateOptionColorSuffix"]
  pub unsafe fn highlighted_auto_translate_option_color_suffix(
    &self
  ) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HIGHLIGHTED_AUTO_TRANSLATE_OPTION_COLOR_SUFFIX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HighlightedAutoTranslateOptionColorSuffix"]
  pub unsafe fn set_highlighted_auto_translate_option_color_suffix(
    &mut self,
    value: crate::native::client::system::string::Utf8String
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HIGHLIGHTED_AUTO_TRANSLATE_OPTION_COLOR_SUFFIX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: InputSanitizationFlags"]
  pub const INPUT_SANITIZATION_FLAGS_OFFSET: usize = 620;
  #[doc = "source-name: InputSanitizationFlags"]
  pub unsafe fn input_sanitization_flags(&self) -> crate::native::client::system::string::AllowedEntities {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INPUT_SANITIZATION_FLAGS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InputSanitizationFlags"]
  pub unsafe fn set_input_sanitization_flags(&mut self, value: crate::native::client::system::string::AllowedEntities) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INPUT_SANITIZATION_FLAGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: SoftKeyboardInputInterface"]
  pub const SOFT_KEYBOARD_INPUT_INTERFACE_OFFSET: usize = 488;
  #[doc = "source-name: SoftKeyboardInputInterface"]
  pub unsafe fn soft_keyboard_input_interface(
    &self
  ) -> crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SOFT_KEYBOARD_INPUT_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SoftKeyboardInputInterface"]
  pub unsafe fn set_soft_keyboard_input_interface(
    &mut self,
    value: crate::native::client::system::input::soft_keyboard_device_interface_members::SoftKeyboardInputInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SOFT_KEYBOARD_INPUT_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: UnkText01"]
  pub const UNK_TEXT01_OFFSET: usize = 648;
  #[doc = "source-name: UnkText01"]
  pub unsafe fn unk_text01(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_TEXT01_OFFSET).cast())
  }
  #[doc = "source-name: UnkText01"]
  pub unsafe fn set_unk_text01(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_TEXT01_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: UnkText02"]
  pub const UNK_TEXT02_OFFSET: usize = 752;
  #[doc = "source-name: UnkText02"]
  pub unsafe fn unk_text02(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_TEXT02_OFFSET).cast())
  }
  #[doc = "source-name: UnkText02"]
  pub unsafe fn set_unk_text02(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_TEXT02_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_component_text_input_members::AtkComponentTextInputVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_text_input_members::AtkComponentTextInputVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: _autoTranslateMenuButtons"]
  pub const _AUTO_TRANSLATE_MENU_BUTTONS_OFFSET: usize = 1000;
  #[doc = "source-name: _autoTranslateMenuButtons"]
  pub unsafe fn _auto_translate_menu_buttons(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbutton; 9] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_AUTO_TRANSLATE_MENU_BUTTONS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _autoTranslateMenuButtons"]
  pub unsafe fn set__auto_translate_menu_buttons(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbutton; 9]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_AUTO_TRANSLATE_MENU_BUTTONS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.AtkComponentBase"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_ATK_COMPONENT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentInputBase.AtkComponentBase"]
  pub unsafe fn base_atk_component_input_base_atk_component_base_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkComponentBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_ATK_COMPONENT_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.AtkResNode"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_ATK_RES_NODE_OFFSET: usize = 160;
  #[doc = "source-name: AtkComponentInputBase.AtkResNode"]
  pub unsafe fn base_atk_component_input_base_atk_res_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_ATK_RES_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.AtkTextNode"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_ATK_TEXT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: AtkComponentInputBase.AtkTextNode"]
  pub unsafe fn base_atk_component_input_base_atk_text_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkTextNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_ATK_TEXT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.Callback"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_CALLBACK_OFFSET: usize = 440;
  #[doc = "source-name: AtkComponentInputBase.Callback"]
  pub unsafe fn base_atk_component_input_base_callback_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_CALLBACK_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.CallbackEventKind"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_CALLBACK_EVENT_KIND_OFFSET: usize = 448;
  #[doc = "source-name: AtkComponentInputBase.CallbackEventKind"]
  pub unsafe fn base_atk_component_input_base_callback_event_kind_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_CALLBACK_EVENT_KIND_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.CollisionNode"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_COLLISION_NODE_OFFSET: usize = 216;
  #[doc = "source-name: AtkComponentInputBase.CollisionNode"]
  pub unsafe fn base_atk_component_input_base_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.ComponentFlags"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_COMPONENT_FLAGS_OFFSET: usize = 152;
  #[doc = "source-name: AtkComponentInputBase.ComponentFlags"]
  pub unsafe fn base_atk_component_input_base_component_flags_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_COMPONENT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.CursorContainer"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_CURSOR_CONTAINER_OFFSET: usize = 208;
  #[doc = "source-name: AtkComponentInputBase.CursorContainer"]
  pub unsafe fn base_atk_component_input_base_cursor_container_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_CURSOR_CONTAINER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.CursorNavigationInfo"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_CURSOR_NAVIGATION_INFO_OFFSET: usize = 180;
  #[doc = "source-name: AtkComponentInputBase.CursorNavigationInfo"]
  pub unsafe fn base_atk_component_input_base_cursor_navigation_info_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkCursorNavigationInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_CURSOR_NAVIGATION_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.CursorPos"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_CURSOR_POS_OFFSET: usize = 460;
  #[doc = "source-name: AtkComponentInputBase.CursorPos"]
  pub unsafe fn base_atk_component_input_base_cursor_pos_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_CURSOR_POS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.EvaluatedString"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_EVALUATED_STRING_OFFSET: usize = 224;
  #[doc = "source-name: AtkComponentInputBase.EvaluatedString"]
  pub unsafe fn base_atk_component_input_base_evaluated_string_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_EVALUATED_STRING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.InputDataBase"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_INPUT_DATA_BASE_OFFSET: usize = 464;
  #[doc = "source-name: AtkComponentInputBase.InputDataBase"]
  pub unsafe fn base_atk_component_input_base_input_data_base_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUldComponentDataInputBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_INPUT_DATA_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.IsActive"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_IS_ACTIVE_OFFSET: usize = 192;
  #[doc = "source-name: AtkComponentInputBase.IsActive"]
  pub unsafe fn base_atk_component_input_base_is_active_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_IS_ACTIVE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.OwnerAddon"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_OWNER_ADDON_OFFSET: usize = 432;
  #[doc = "source-name: AtkComponentInputBase.OwnerAddon"]
  pub unsafe fn base_atk_component_input_base_owner_addon_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkUnitBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_OWNER_ADDON_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.OwnerNode"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_OWNER_NODE_OFFSET: usize = 168;
  #[doc = "source-name: AtkComponentInputBase.OwnerNode"]
  pub unsafe fn base_atk_component_input_base_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.RawString"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_RAW_STRING_OFFSET: usize = 328;
  #[doc = "source-name: AtkComponentInputBase.RawString"]
  pub unsafe fn base_atk_component_input_base_raw_string_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_RAW_STRING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.SelectionEnd"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_SELECTION_END_OFFSET: usize = 456;
  #[doc = "source-name: AtkComponentInputBase.SelectionEnd"]
  pub unsafe fn base_atk_component_input_base_selection_end_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_SELECTION_END_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.SelectionStart"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_SELECTION_START_OFFSET: usize = 452;
  #[doc = "source-name: AtkComponentInputBase.SelectionStart"]
  pub unsafe fn base_atk_component_input_base_selection_start_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_SELECTION_START_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.SoundEffectId"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_SOUND_EFFECT_ID_OFFSET: usize = 176;
  #[doc = "source-name: AtkComponentInputBase.SoundEffectId"]
  pub unsafe fn base_atk_component_input_base_sound_effect_id_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.UldManager"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_ULD_MANAGER_OFFSET: usize = 8;
  #[doc = "source-name: AtkComponentInputBase.UldManager"]
  pub unsafe fn base_atk_component_input_base_uld_manager_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkComponentInputBase.VirtualTable"]
  pub const BASE_ATK_COMPONENT_INPUT_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentInputBase.VirtualTable"]
  pub unsafe fn base_atk_component_input_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_component_input_base_members::AtkComponentInputBaseVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_INPUT_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: AtkTextInputEventInterface.VirtualTable"]
  pub const BASE_ATK_TEXT_INPUT_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 480;
  #[doc = "source-name: AtkTextInputEventInterface.VirtualTable"]  pub unsafe fn base_atk_text_input_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::component::gui::atk_text_input_members::atk_text_input_event_interface_members::AtkTextInputEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_TEXT_INPUT_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTextInput {
  #[doc = "source-name: SoftKeyboardInputInterface.VirtualTable"]
  pub const BASE_SOFT_KEYBOARD_INPUT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 488;
  #[doc = "source-name: SoftKeyboardInputInterface.VirtualTable"]  pub unsafe fn base_soft_keyboard_input_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::system::input::soft_keyboard_device_interface_members::soft_keyboard_input_interface_members::SoftKeyboardInputInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_SOFT_KEYBOARD_INPUT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTextInput {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_4944e936c5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentTextInput, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4944e936c58c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentTextInput =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTextInput {
  /// source-name: HasEvaluatedText
  /// Generated native callable for HasEvaluatedText.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn has_evaluated_text_fa9e29a667<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fa9e29a6670c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTextInput {
  /// source-name: SetAtkHistoryIndex
  /// Generated native callable for SetAtkHistoryIndex.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_atk_history_index_adcda586d9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_adcda586d9c8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTextInput {
  /// source-name: SetFontSize
  /// Generated native callable for SetFontSize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_font_size_5f413313c3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    font_size: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5f413313c301>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, font_size) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTextInput {
  /// source-name: SetMaxByte
  /// Generated native callable for SetMaxByte.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_max_byte_9e82c779b1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    max_byte: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9e82c779b1eb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, max_byte) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTextInput {
  /// source-name: SetMaxChar
  /// Generated native callable for SetMaxChar.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_max_char_03260bef06<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    max_char: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_03260bef0636>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, max_char) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTextInput {
  /// source-name: SetMaxLine
  /// Generated native callable for SetMaxLine.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_max_line_e3eb4da9ca<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    max_line: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e3eb4da9cae4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, max_line) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTextInput {
  /// source-name: ToggleCapitalize
  /// Generated native callable for ToggleCapitalize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn toggle_capitalize_b3f4b88d52<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b3f4b88d528e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTextInput {
  /// source-name: ToggleDictionary
  /// Generated native callable for ToggleDictionary.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn toggle_dictionary_395a1509f1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_395a1509f16b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTextInput {
  /// source-name: ToggleEscapeClears
  /// Generated native callable for ToggleEscapeClears.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn toggle_escape_clears_0580da3ceb<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0580da3ceb37>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTextInput {
  /// source-name: ToggleIME
  /// Generated native callable for ToggleIME.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn toggle_ime_b14d141aab<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b14d141aab2c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTextInput {
  /// source-name: ToggleLowerCase
  /// Generated native callable for ToggleLowerCase.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn toggle_lower_case_64450f76f7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_64450f76f723>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTextInput {
  /// source-name: ToggleNumberInput
  /// Generated native callable for ToggleNumberInput.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn toggle_number_input_7122f99984<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7122f999844a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTextInput {
  /// source-name: ToggleSymbolInput
  /// Generated native callable for ToggleSymbolInput.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn toggle_symbol_input_9849192b74<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9849192b7459>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTextInput {
  /// source-name: ToggleUpperCase
  /// Generated native callable for ToggleUpperCase.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn toggle_upper_case_b863bbf2ce<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    enabled: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b863bbf2ce35>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTextInput {
  /// source-name: UpdateCharacterCount
  /// Generated native callable for UpdateCharacterCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_character_count_e3eeeb0980<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    current_char_count: i32,
    current_byte_count: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e3eeeb09807e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, current_char_count, current_byte_count) });
    }
  }
}