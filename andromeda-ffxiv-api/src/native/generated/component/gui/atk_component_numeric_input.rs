// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentNumericInput {
  pub __storage: [u8; 824]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
  #[doc = "source-name: AddZeroPadding"]
  pub const ADD_ZERO_PADDING_OFFSET: usize = 530;
  #[doc = "source-name: AddZeroPadding"]
  pub unsafe fn add_zero_padding(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADD_ZERO_PADDING_OFFSET).cast())
  }
  #[doc = "source-name: AddZeroPadding"]
  pub unsafe fn set_add_zero_padding(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADD_ZERO_PADDING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
  #[doc = "source-name: CurrentDigitMultiplier"]
  pub const CURRENT_DIGIT_MULTIPLIER_OFFSET: usize = 524;
  #[doc = "source-name: CurrentDigitMultiplier"]
  pub unsafe fn current_digit_multiplier(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_DIGIT_MULTIPLIER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentDigitMultiplier"]
  pub unsafe fn set_current_digit_multiplier(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_DIGIT_MULTIPLIER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
  #[doc = "source-name: Data"]
  pub const DATA_OFFSET: usize = 760;
  #[doc = "source-name: Data"]
  pub unsafe fn data(&self) -> crate::native::component::gui::AtkUldComponentDataNumericInput {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_OFFSET).cast())
  }
  #[doc = "source-name: Data"]
  pub unsafe fn set_data(&mut self, value: crate::native::component::gui::AtkUldComponentDataNumericInput) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
  #[doc = "source-name: DefaultTextColor"]
  pub const DEFAULT_TEXT_COLOR_OFFSET: usize = 520;
  #[doc = "source-name: DefaultTextColor"]
  pub unsafe fn default_text_color(&self) -> crate::native::client::graphics::ByteColor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEFAULT_TEXT_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: DefaultTextColor"]
  pub unsafe fn set_default_text_color(&mut self, value: crate::native::client::graphics::ByteColor) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DEFAULT_TEXT_COLOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
  #[doc = "source-name: Digits"]
  pub const DIGITS_OFFSET: usize = 512;
  #[doc = "source-name: Digits"]
  pub unsafe fn digits(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIGITS_OFFSET).cast())
  }
  #[doc = "source-name: Digits"]
  pub unsafe fn set_digits(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DIGITS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
  #[doc = "source-name: EnableOperationGuide"]
  pub const ENABLE_OPERATION_GUIDE_OFFSET: usize = 528;
  #[doc = "source-name: EnableOperationGuide"]
  pub unsafe fn enable_operation_guide(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENABLE_OPERATION_GUIDE_OFFSET).cast())
  }
  #[doc = "source-name: EnableOperationGuide"]
  pub unsafe fn set_enable_operation_guide(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ENABLE_OPERATION_GUIDE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
  #[doc = "source-name: EnableTextInput"]
  pub const ENABLE_TEXT_INPUT_OFFSET: usize = 517;
  #[doc = "source-name: EnableTextInput"]
  pub unsafe fn enable_text_input(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENABLE_TEXT_INPUT_OFFSET).cast())
  }
  #[doc = "source-name: EnableTextInput"]
  pub unsafe fn set_enable_text_input(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ENABLE_TEXT_INPUT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
  #[doc = "source-name: FocusColor"]
  pub const FOCUS_COLOR_OFFSET: usize = 544;
  #[doc = "source-name: FocusColor"]
  pub unsafe fn focus_color(&self) -> crate::native::client::graphics::ByteColor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOCUS_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: FocusColor"]
  pub unsafe fn set_focus_color(&mut self, value: crate::native::client::graphics::ByteColor) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FOCUS_COLOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
  #[doc = "source-name: HighlightedDigitColorPrefix"]
  pub const HIGHLIGHTED_DIGIT_COLOR_PREFIX_OFFSET: usize = 552;
  #[doc = "source-name: HighlightedDigitColorPrefix"]
  pub unsafe fn highlighted_digit_color_prefix(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HIGHLIGHTED_DIGIT_COLOR_PREFIX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HighlightedDigitColorPrefix"]
  pub unsafe fn set_highlighted_digit_color_prefix(
    &mut self,
    value: crate::native::client::system::string::Utf8String
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HIGHLIGHTED_DIGIT_COLOR_PREFIX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
  #[doc = "source-name: HighlightedDigitColorSuffix"]
  pub const HIGHLIGHTED_DIGIT_COLOR_SUFFIX_OFFSET: usize = 656;
  #[doc = "source-name: HighlightedDigitColorSuffix"]
  pub unsafe fn highlighted_digit_color_suffix(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HIGHLIGHTED_DIGIT_COLOR_SUFFIX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HighlightedDigitColorSuffix"]
  pub unsafe fn set_highlighted_digit_color_suffix(
    &mut self,
    value: crate::native::client::system::string::Utf8String
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HIGHLIGHTED_DIGIT_COLOR_SUFFIX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
  #[doc = "source-name: MinusButtonComponent"]
  pub const MINUS_BUTTON_COMPONENT_OFFSET: usize = 496;
  #[doc = "source-name: MinusButtonComponent"]
  pub unsafe fn minus_button_component(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MINUS_BUTTON_COMPONENT_OFFSET).cast())
  }
  #[doc = "source-name: MinusButtonComponent"]
  pub unsafe fn set_minus_button_component(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MINUS_BUTTON_COMPONENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
  #[doc = "source-name: PlusButtonComponent"]
  pub const PLUS_BUTTON_COMPONENT_OFFSET: usize = 488;
  #[doc = "source-name: PlusButtonComponent"]
  pub unsafe fn plus_button_component(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLUS_BUTTON_COMPONENT_OFFSET).cast())
  }
  #[doc = "source-name: PlusButtonComponent"]
  pub unsafe fn set_plus_button_component(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PLUS_BUTTON_COMPONENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
  #[doc = "source-name: Suffix"]
  pub const SUFFIX_OFFSET: usize = 536;
  #[doc = "source-name: Suffix"]
  pub unsafe fn suffix(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUFFIX_OFFSET).cast())
  }
  #[doc = "source-name: Suffix"]
  pub unsafe fn set_suffix(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SUFFIX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
  #[doc = "source-name: Value"]
  pub const VALUE_OFFSET: usize = 504;
  #[doc = "source-name: Value"]
  pub unsafe fn value(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VALUE_OFFSET).cast())
  }
  #[doc = "source-name: Value"]
  pub unsafe fn set_value(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VALUE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
  #[doc = "source-name: ValueBeforeInput"]
  pub const VALUE_BEFORE_INPUT_OFFSET: usize = 508;
  #[doc = "source-name: ValueBeforeInput"]
  pub unsafe fn value_before_input(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VALUE_BEFORE_INPUT_OFFSET).cast())
  }
  #[doc = "source-name: ValueBeforeInput"]
  pub unsafe fn set_value_before_input(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VALUE_BEFORE_INPUT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_component_numeric_input_members::AtkComponentNumericInputVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_numeric_input_members::AtkComponentNumericInputVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
  #[doc = "source-name: WrapValue"]
  pub const WRAP_VALUE_OFFSET: usize = 516;
  #[doc = "source-name: WrapValue"]
  pub unsafe fn wrap_value(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WRAP_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: WrapValue"]
  pub unsafe fn set_wrap_value(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WRAP_VALUE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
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
impl AtkComponentNumericInput {
  #[doc = "source-name: AtkTextInputEventInterface.VirtualTable"]
  pub const BASE_ATK_TEXT_INPUT_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 480;
  #[doc = "source-name: AtkTextInputEventInterface.VirtualTable"]  pub unsafe fn base_atk_text_input_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::component::gui::atk_text_input_members::atk_text_input_event_interface_members::AtkTextInputEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_TEXT_INPUT_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentNumericInput {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_ac89d0234c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentNumericInput, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ac89d0234cdf>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::component::gui::AtkComponentNumericInput = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentNumericInput {
  /// source-name: InnerSetValue
  /// Generated native callable for InnerSetValue.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn inner_set_value_12afee581e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    value: i32,
    trigger_callback: u8,
    play_sound_effect: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_12afee581e3a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, value, trigger_callback, play_sound_effect) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentNumericInput {
  /// source-name: SetValue
  /// Generated native callable for SetValue.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_value_ed02e517db<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    value: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ed02e517dbdd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, value) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentNumericInput {
  /// source-name: UpdateTextNode
  /// Generated native callable for UpdateTextNode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_text_node_8bc1cc126f<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8bc1cc126ffa>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}