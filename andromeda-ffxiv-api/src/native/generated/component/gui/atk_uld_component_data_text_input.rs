// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AtkUldComponentDataTextInput {
  #[doc = "source-name: AtkUldComponentDataInputBase"]
  pub atk_uld_component_data_input_base: crate::native::component::gui::AtkUldComponentDataInputBase,
  #[doc = "source-name: _nodes"]
  pub _nodes: [u32; 16],
  #[doc = "source-name: CandidateColor"]
  pub candidate_color: crate::native::client::graphics::ByteColor,
  #[doc = "source-name: IMEColor"]
  pub ime_color: crate::native::client::graphics::ByteColor,
  #[doc = "source-name: MaxWidth"]
  pub max_width: u32,
  #[doc = "source-name: MaxLine"]
  pub max_line: u32,
  #[doc = "source-name: MaxByte"]
  pub max_byte: u32,
  #[doc = "source-name: MaxChar"]
  pub max_char: u32,
  #[doc = "source-name: CharSet"]
  pub char_set: u16,
  #[doc = "source-name: Flags1"]
  pub flags1: crate::native::component::gui::TextInputFlags1,
  #[doc = "source-name: Flags2"]
  pub flags2: crate::native::component::gui::TextInputFlags2,
  #[doc = "source-name: _charSetExtras"]
  pub _char_set_extras: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldComponentDataTextInput {
  #[doc = "source-name: AtkUldComponentDataInputBase.AtkUldComponentDataBase"]
  pub const BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_ATK_ULD_COMPONENT_DATA_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AtkUldComponentDataInputBase.AtkUldComponentDataBase"]
  pub unsafe fn base_atk_uld_component_data_input_base_atk_uld_component_data_base_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUldComponentDataBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_ATK_ULD_COMPONENT_DATA_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldComponentDataTextInput {
  #[doc = "source-name: AtkUldComponentDataInputBase.Cursor"]
  pub const BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_CURSOR_OFFSET: usize = 5;
  #[doc = "source-name: AtkUldComponentDataInputBase.Cursor"]
  pub unsafe fn base_atk_uld_component_data_input_base_cursor_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_CURSOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldComponentDataTextInput {
  #[doc = "source-name: AtkUldComponentDataInputBase.Down"]
  pub const BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_DOWN_OFFSET: usize = 2;
  #[doc = "source-name: AtkUldComponentDataInputBase.Down"]
  pub unsafe fn base_atk_uld_component_data_input_base_down_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_DOWN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldComponentDataTextInput {
  #[doc = "source-name: AtkUldComponentDataInputBase.FocusColor"]
  pub const BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_FOCUS_COLOR_OFFSET: usize = 12;
  #[doc = "source-name: AtkUldComponentDataInputBase.FocusColor"]
  pub unsafe fn base_atk_uld_component_data_input_base_focus_color_ptr(
    &self
  ) -> *const crate::native::client::graphics::ByteColor {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_FOCUS_COLOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldComponentDataTextInput {
  #[doc = "source-name: AtkUldComponentDataInputBase.Index"]
  pub const BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_INDEX_OFFSET: usize = 0;
  #[doc = "source-name: AtkUldComponentDataInputBase.Index"]
  pub unsafe fn base_atk_uld_component_data_input_base_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldComponentDataTextInput {
  #[doc = "source-name: AtkUldComponentDataInputBase.Left"]
  pub const BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_LEFT_OFFSET: usize = 3;
  #[doc = "source-name: AtkUldComponentDataInputBase.Left"]
  pub unsafe fn base_atk_uld_component_data_input_base_left_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_LEFT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldComponentDataTextInput {
  #[doc = "source-name: AtkUldComponentDataInputBase.NavigationMode"]
  pub const BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_NAVIGATION_MODE_OFFSET: usize = 8;
  #[doc = "source-name: AtkUldComponentDataInputBase.NavigationMode"]
  pub unsafe fn base_atk_uld_component_data_input_base_navigation_mode_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_NAVIGATION_MODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldComponentDataTextInput {
  #[doc = "source-name: AtkUldComponentDataInputBase.OffsetX"]
  pub const BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_OFFSET_X_OFFSET: usize = 6;
  #[doc = "source-name: AtkUldComponentDataInputBase.OffsetX"]
  pub unsafe fn base_atk_uld_component_data_input_base_offset_x_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldComponentDataTextInput {
  #[doc = "source-name: AtkUldComponentDataInputBase.OffsetY"]
  pub const BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_OFFSET_Y_OFFSET: usize = 7;
  #[doc = "source-name: AtkUldComponentDataInputBase.OffsetY"]
  pub unsafe fn base_atk_uld_component_data_input_base_offset_y_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldComponentDataTextInput {
  #[doc = "source-name: AtkUldComponentDataInputBase.Right"]
  pub const BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_RIGHT_OFFSET: usize = 4;
  #[doc = "source-name: AtkUldComponentDataInputBase.Right"]
  pub unsafe fn base_atk_uld_component_data_input_base_right_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_RIGHT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldComponentDataTextInput {
  #[doc = "source-name: AtkUldComponentDataInputBase.Up"]
  pub const BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_UP_OFFSET: usize = 1;
  #[doc = "source-name: AtkUldComponentDataInputBase.Up"]
  pub unsafe fn base_atk_uld_component_data_input_base_up_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_UP_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TextInputFlags1(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextInputFlags1 {
  #[doc = "source-name: AllowLowerCase"]
  pub const ALLOW_LOWER_CASE: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextInputFlags1 {
  #[doc = "source-name: AllowUpperCase"]
  pub const ALLOW_UPPER_CASE: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextInputFlags1 {
  #[doc = "source-name: Capitalize"]
  pub const CAPITALIZE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextInputFlags1 {
  #[doc = "source-name: EnableDictionary"]
  pub const ENABLE_DICTIONARY: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextInputFlags1 {
  #[doc = "source-name: EnableHistory"]
  pub const ENABLE_HISTORY: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextInputFlags1 {
  #[doc = "source-name: EnableIME"]
  pub const ENABLE_IME: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextInputFlags1 {
  #[doc = "source-name: EscapeClears"]
  pub const ESCAPE_CLEARS: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextInputFlags1 {
  #[doc = "source-name: Mask"]
  pub const MASK: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextInputFlags1 {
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
pub struct TextInputFlags2(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextInputFlags2 {
  #[doc = "source-name: AllowNumberInput"]
  pub const ALLOW_NUMBER_INPUT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextInputFlags2 {
  #[doc = "source-name: AllowSymbolInput"]
  pub const ALLOW_SYMBOL_INPUT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextInputFlags2 {
  #[doc = "source-name: AutoMaxWidth"]
  pub const AUTO_MAX_WIDTH: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextInputFlags2 {
  #[doc = "source-name: MultiLine"]
  pub const MULTI_LINE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextInputFlags2 {
  #[doc = "source-name: WordWrap"]
  pub const WORD_WRAP: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextInputFlags2 {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
