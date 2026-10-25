// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AtkUldComponentDataNumericInput {
  #[doc = "source-name: AtkUldComponentDataInputBase"]
  pub atk_uld_component_data_input_base: crate::native::component::gui::AtkUldComponentDataInputBase,
  #[doc = "source-name: _nodes"]
  pub _nodes: [u32; 5],
  #[doc = "source-name: Value"]
  pub value: i32,
  #[doc = "source-name: Min"]
  pub min: i32,
  #[doc = "source-name: Max"]
  pub max: i32,
  #[doc = "source-name: Add"]
  pub add: i32,
  #[doc = "source-name: EndLetterId"]
  pub end_letter_id: u32,
  #[doc = "source-name: Comma"]
  pub comma: u8,
  pub __tail: [u8; 3]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldComponentDataNumericInput {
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
impl AtkUldComponentDataNumericInput {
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
impl AtkUldComponentDataNumericInput {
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
impl AtkUldComponentDataNumericInput {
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
impl AtkUldComponentDataNumericInput {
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
impl AtkUldComponentDataNumericInput {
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
impl AtkUldComponentDataNumericInput {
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
impl AtkUldComponentDataNumericInput {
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
impl AtkUldComponentDataNumericInput {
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
impl AtkUldComponentDataNumericInput {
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
impl AtkUldComponentDataNumericInput {
  #[doc = "source-name: AtkUldComponentDataInputBase.Up"]
  pub const BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_UP_OFFSET: usize = 1;
  #[doc = "source-name: AtkUldComponentDataInputBase.Up"]
  pub unsafe fn base_atk_uld_component_data_input_base_up_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ULD_COMPONENT_DATA_INPUT_BASE_UP_OFFSET)
      .cast()
  }
}
