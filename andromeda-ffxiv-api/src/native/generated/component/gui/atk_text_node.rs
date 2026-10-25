// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkTextNode {
  pub __storage: [u8; 384]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AlignmentFontType"]
  pub const ALIGNMENT_FONT_TYPE_OFFSET: usize = 356;
  #[doc = "source-name: AlignmentFontType"]
  pub unsafe fn alignment_font_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ALIGNMENT_FONT_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: AlignmentFontType"]
  pub unsafe fn set_alignment_font_type(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ALIGNMENT_FONT_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode"]
  pub const ATK_RES_NODE_OFFSET: usize = 0;
  #[doc = "source-name: AtkResNode"]
  pub unsafe fn atk_res_node(&self) -> crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_RES_NODE_OFFSET).cast())
  }
  #[doc = "source-name: AtkResNode"]
  pub unsafe fn set_atk_res_node(&mut self, value: crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATK_RES_NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: BackgroundColor"]
  pub const BACKGROUND_COLOR_OFFSET: usize = 204;
  #[doc = "source-name: BackgroundColor"]
  pub unsafe fn background_color(&self) -> crate::native::client::graphics::ByteColor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BACKGROUND_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: BackgroundColor"]
  pub unsafe fn set_background_color(&mut self, value: crate::native::client::graphics::ByteColor) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BACKGROUND_COLOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: CharSpacing"]
  pub const CHAR_SPACING_OFFSET: usize = 355;
  #[doc = "source-name: CharSpacing"]
  pub unsafe fn char_spacing(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHAR_SPACING_OFFSET).cast())
  }
  #[doc = "source-name: CharSpacing"]
  pub unsafe fn set_char_spacing(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHAR_SPACING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: EdgeColor"]
  pub const EDGE_COLOR_OFFSET: usize = 200;
  #[doc = "source-name: EdgeColor"]
  pub unsafe fn edge_color(&self) -> crate::native::client::graphics::ByteColor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EDGE_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: EdgeColor"]
  pub unsafe fn set_edge_color(&mut self, value: crate::native::client::graphics::ByteColor) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EDGE_COLOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: FontCacheHandle"]
  pub const FONT_CACHE_HANDLE_OFFSET: usize = 360;
  #[doc = "source-name: FontCacheHandle"]
  pub unsafe fn font_cache_handle(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FONT_CACHE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: FontCacheHandle"]
  pub unsafe fn set_font_cache_handle(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FONT_CACHE_HANDLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: FontSize"]
  pub const FONT_SIZE_OFFSET: usize = 357;
  #[doc = "source-name: FontSize"]
  pub unsafe fn font_size(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FONT_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: FontSize"]
  pub unsafe fn set_font_size(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FONT_SIZE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: LineSpacing"]
  pub const LINE_SPACING_OFFSET: usize = 354;
  #[doc = "source-name: LineSpacing"]
  pub unsafe fn line_spacing(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINE_SPACING_OFFSET).cast())
  }
  #[doc = "source-name: LineSpacing"]
  pub unsafe fn set_line_spacing(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LINE_SPACING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: LinkData"]
  pub const LINK_DATA_OFFSET: usize = 320;
  #[doc = "source-name: LinkData"]
  pub unsafe fn link_data(&self) -> *mut crate::native::std::StdList__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_linkdata{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINK_DATA_OFFSET).cast())
  }
  #[doc = "source-name: LinkData"]
  pub unsafe fn set_link_data(
    &mut self,
    value: *mut crate::native::std::StdList__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_linkdata
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LINK_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: NodeText"]
  pub const NODE_TEXT_OFFSET: usize = 208;
  #[doc = "source-name: NodeText"]
  pub unsafe fn node_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NODE_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: NodeText"]
  pub unsafe fn set_node_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NODE_TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: NumberFormat"]
  pub const NUMBER_FORMAT_OFFSET: usize = 352;
  #[doc = "source-name: NumberFormat"]
  pub unsafe fn number_format(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUMBER_FORMAT_OFFSET).cast())
  }
  #[doc = "source-name: NumberFormat"]
  pub unsafe fn set_number_format(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUMBER_FORMAT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: OriginalTextPointer"]
  pub const ORIGINAL_TEXT_POINTER_OFFSET: usize = 312;
  #[doc = "source-name: OriginalTextPointer"]
  pub unsafe fn original_text_pointer(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORIGINAL_TEXT_POINTER_OFFSET).cast())
  }
  #[doc = "source-name: OriginalTextPointer"]
  pub unsafe fn set_original_text_pointer(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ORIGINAL_TEXT_POINTER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: SelectEnd"]
  pub const SELECT_END_OFFSET: usize = 332;
  #[doc = "source-name: SelectEnd"]
  pub unsafe fn select_end(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECT_END_OFFSET).cast())
  }
  #[doc = "source-name: SelectEnd"]
  pub unsafe fn set_select_end(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SELECT_END_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: SelectStart"]
  pub const SELECT_START_OFFSET: usize = 328;
  #[doc = "source-name: SelectStart"]
  pub unsafe fn select_start(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECT_START_OFFSET).cast())
  }
  #[doc = "source-name: SelectStart"]
  pub unsafe fn set_select_start(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SELECT_START_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: SheetType"]
  pub const SHEET_TYPE_OFFSET: usize = 358;
  #[doc = "source-name: SheetType"]
  pub unsafe fn sheet_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: SheetType"]
  pub unsafe fn set_sheet_type(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHEET_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: TextColor"]
  pub const TEXT_COLOR_OFFSET: usize = 196;
  #[doc = "source-name: TextColor"]
  pub unsafe fn text_color(&self) -> crate::native::client::graphics::ByteColor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: TextColor"]
  pub unsafe fn set_text_color(&mut self, value: crate::native::client::graphics::ByteColor) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXT_COLOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: TextFlags"]
  pub const TEXT_FLAGS_OFFSET: usize = 368;
  #[doc = "source-name: TextFlags"]
  pub unsafe fn text_flags(&self) -> crate::native::component::gui::TextFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: TextFlags"]
  pub unsafe fn set_text_flags(&mut self, value: crate::native::component::gui::TextFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXT_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: TextId"]
  pub const TEXT_ID_OFFSET: usize = 192;
  #[doc = "source-name: TextId"]
  pub unsafe fn text_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_ID_OFFSET).cast())
  }
  #[doc = "source-name: TextId"]
  pub unsafe fn set_text_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_text_node_members::AtkTextNodeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_text_node_members::AtkTextNodeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.AddBlue"]
  pub const BASE_ATK_RES_NODE_ADD_BLUE_OFFSET: usize = 144;
  #[doc = "source-name: AtkResNode.AddBlue"]
  pub unsafe fn base_atk_res_node_add_blue_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_ADD_BLUE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.AddBlue_2"]
  pub const BASE_ATK_RES_NODE_ADD_BLUE_2_OFFSET: usize = 150;
  #[doc = "source-name: AtkResNode.AddBlue_2"]
  pub unsafe fn base_atk_res_node_add_blue_2_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_ADD_BLUE_2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.AddGreen"]
  pub const BASE_ATK_RES_NODE_ADD_GREEN_OFFSET: usize = 142;
  #[doc = "source-name: AtkResNode.AddGreen"]
  pub unsafe fn base_atk_res_node_add_green_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_ADD_GREEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.AddGreen_2"]
  pub const BASE_ATK_RES_NODE_ADD_GREEN_2_OFFSET: usize = 148;
  #[doc = "source-name: AtkResNode.AddGreen_2"]
  pub unsafe fn base_atk_res_node_add_green_2_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_ADD_GREEN_2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.AddRed"]
  pub const BASE_ATK_RES_NODE_ADD_RED_OFFSET: usize = 140;
  #[doc = "source-name: AtkResNode.AddRed"]
  pub unsafe fn base_atk_res_node_add_red_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_ADD_RED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.AddRed_2"]
  pub const BASE_ATK_RES_NODE_ADD_RED_2_OFFSET: usize = 146;
  #[doc = "source-name: AtkResNode.AddRed_2"]
  pub unsafe fn base_atk_res_node_add_red_2_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_ADD_RED_2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.Alpha_2"]
  pub const BASE_ATK_RES_NODE_ALPHA_2_OFFSET: usize = 158;
  #[doc = "source-name: AtkResNode.Alpha_2"]
  pub unsafe fn base_atk_res_node_alpha_2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_ALPHA_2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.AtkEventManager"]
  pub const BASE_ATK_RES_NODE_ATK_EVENT_MANAGER_OFFSET: usize = 24;
  #[doc = "source-name: AtkResNode.AtkEventManager"]
  pub unsafe fn base_atk_res_node_atk_event_manager_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkEventManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_ATK_EVENT_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.AtkEventTarget"]
  pub const BASE_ATK_RES_NODE_ATK_EVENT_TARGET_OFFSET: usize = 0;
  #[doc = "source-name: AtkResNode.AtkEventTarget"]
  pub unsafe fn base_atk_res_node_atk_event_target_ptr(&self) -> *const crate::native::component::gui::AtkEventTarget {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_ATK_EVENT_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.ChildCount"]
  pub const BASE_ATK_RES_NODE_CHILD_COUNT_OFFSET: usize = 66;
  #[doc = "source-name: AtkResNode.ChildCount"]
  pub unsafe fn base_atk_res_node_child_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_CHILD_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.ChildNode"]
  pub const BASE_ATK_RES_NODE_CHILD_NODE_OFFSET: usize = 56;
  #[doc = "source-name: AtkResNode.ChildNode"]
  pub unsafe fn base_atk_res_node_child_node_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_CHILD_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.Color"]
  pub const BASE_ATK_RES_NODE_COLOR_OFFSET: usize = 128;
  #[doc = "source-name: AtkResNode.Color"]
  pub unsafe fn base_atk_res_node_color_ptr(&self) -> *const crate::native::client::graphics::ByteColor {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_COLOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.Depth"]
  pub const BASE_ATK_RES_NODE_DEPTH_OFFSET: usize = 132;
  #[doc = "source-name: AtkResNode.Depth"]
  pub unsafe fn base_atk_res_node_depth_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_DEPTH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.Depth_2"]
  pub const BASE_ATK_RES_NODE_DEPTH_2_OFFSET: usize = 136;
  #[doc = "source-name: AtkResNode.Depth_2"]
  pub unsafe fn base_atk_res_node_depth_2_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_DEPTH_2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.DrawFlags"]
  pub const BASE_ATK_RES_NODE_DRAW_FLAGS_OFFSET: usize = 176;
  #[doc = "source-name: AtkResNode.DrawFlags"]
  pub unsafe fn base_atk_res_node_draw_flags_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_DRAW_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.Height"]
  pub const BASE_ATK_RES_NODE_HEIGHT_OFFSET: usize = 162;
  #[doc = "source-name: AtkResNode.Height"]
  pub unsafe fn base_atk_res_node_height_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_HEIGHT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.MultiplyBlue"]
  pub const BASE_ATK_RES_NODE_MULTIPLY_BLUE_OFFSET: usize = 154;
  #[doc = "source-name: AtkResNode.MultiplyBlue"]
  pub unsafe fn base_atk_res_node_multiply_blue_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_MULTIPLY_BLUE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.MultiplyBlue_2"]
  pub const BASE_ATK_RES_NODE_MULTIPLY_BLUE_2_OFFSET: usize = 157;
  #[doc = "source-name: AtkResNode.MultiplyBlue_2"]
  pub unsafe fn base_atk_res_node_multiply_blue_2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_MULTIPLY_BLUE_2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.MultiplyGreen"]
  pub const BASE_ATK_RES_NODE_MULTIPLY_GREEN_OFFSET: usize = 153;
  #[doc = "source-name: AtkResNode.MultiplyGreen"]
  pub unsafe fn base_atk_res_node_multiply_green_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_MULTIPLY_GREEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.MultiplyGreen_2"]
  pub const BASE_ATK_RES_NODE_MULTIPLY_GREEN_2_OFFSET: usize = 156;
  #[doc = "source-name: AtkResNode.MultiplyGreen_2"]
  pub unsafe fn base_atk_res_node_multiply_green_2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_MULTIPLY_GREEN_2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.MultiplyRed"]
  pub const BASE_ATK_RES_NODE_MULTIPLY_RED_OFFSET: usize = 152;
  #[doc = "source-name: AtkResNode.MultiplyRed"]
  pub unsafe fn base_atk_res_node_multiply_red_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_MULTIPLY_RED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.MultiplyRed_2"]
  pub const BASE_ATK_RES_NODE_MULTIPLY_RED_2_OFFSET: usize = 155;
  #[doc = "source-name: AtkResNode.MultiplyRed_2"]
  pub unsafe fn base_atk_res_node_multiply_red_2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_MULTIPLY_RED_2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.NextSiblingNode"]
  pub const BASE_ATK_RES_NODE_NEXT_SIBLING_NODE_OFFSET: usize = 48;
  #[doc = "source-name: AtkResNode.NextSiblingNode"]
  pub unsafe fn base_atk_res_node_next_sibling_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_NEXT_SIBLING_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.NodeFlags"]
  pub const BASE_ATK_RES_NODE_NODE_FLAGS_OFFSET: usize = 174;
  #[doc = "source-name: AtkResNode.NodeFlags"]
  pub unsafe fn base_atk_res_node_node_flags_ptr(&self) -> *const crate::native::component::gui::NodeFlags {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_NODE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.NodeId"]
  pub const BASE_ATK_RES_NODE_NODE_ID_OFFSET: usize = 8;
  #[doc = "source-name: AtkResNode.NodeId"]
  pub unsafe fn base_atk_res_node_node_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_NODE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.OriginX"]
  pub const BASE_ATK_RES_NODE_ORIGIN_X_OFFSET: usize = 164;
  #[doc = "source-name: AtkResNode.OriginX"]
  pub unsafe fn base_atk_res_node_origin_x_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_ORIGIN_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.OriginY"]
  pub const BASE_ATK_RES_NODE_ORIGIN_Y_OFFSET: usize = 168;
  #[doc = "source-name: AtkResNode.OriginY"]
  pub unsafe fn base_atk_res_node_origin_y_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_ORIGIN_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.ParentNode"]
  pub const BASE_ATK_RES_NODE_PARENT_NODE_OFFSET: usize = 32;
  #[doc = "source-name: AtkResNode.ParentNode"]
  pub unsafe fn base_atk_res_node_parent_node_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_PARENT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.PrevSiblingNode"]
  pub const BASE_ATK_RES_NODE_PREV_SIBLING_NODE_OFFSET: usize = 40;
  #[doc = "source-name: AtkResNode.PrevSiblingNode"]
  pub unsafe fn base_atk_res_node_prev_sibling_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_PREV_SIBLING_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.Priority"]
  pub const BASE_ATK_RES_NODE_PRIORITY_OFFSET: usize = 172;
  #[doc = "source-name: AtkResNode.Priority"]
  pub unsafe fn base_atk_res_node_priority_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_PRIORITY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.Rotation"]
  pub const BASE_ATK_RES_NODE_ROTATION_OFFSET: usize = 84;
  #[doc = "source-name: AtkResNode.Rotation"]
  pub unsafe fn base_atk_res_node_rotation_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.ScaleX"]
  pub const BASE_ATK_RES_NODE_SCALE_X_OFFSET: usize = 76;
  #[doc = "source-name: AtkResNode.ScaleX"]
  pub unsafe fn base_atk_res_node_scale_x_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_SCALE_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.ScaleY"]
  pub const BASE_ATK_RES_NODE_SCALE_Y_OFFSET: usize = 80;
  #[doc = "source-name: AtkResNode.ScaleY"]
  pub unsafe fn base_atk_res_node_scale_y_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_SCALE_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.ScreenX"]
  pub const BASE_ATK_RES_NODE_SCREEN_X_OFFSET: usize = 112;
  #[doc = "source-name: AtkResNode.ScreenX"]
  pub unsafe fn base_atk_res_node_screen_x_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_SCREEN_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.ScreenY"]
  pub const BASE_ATK_RES_NODE_SCREEN_Y_OFFSET: usize = 116;
  #[doc = "source-name: AtkResNode.ScreenY"]
  pub unsafe fn base_atk_res_node_screen_y_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_SCREEN_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.Timeline"]
  pub const BASE_ATK_RES_NODE_TIMELINE_OFFSET: usize = 16;
  #[doc = "source-name: AtkResNode.Timeline"]
  pub unsafe fn base_atk_res_node_timeline_ptr(&self) -> *const *mut crate::native::component::gui::AtkTimeline {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_TIMELINE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.Transform"]
  pub const BASE_ATK_RES_NODE_TRANSFORM_OFFSET: usize = 96;
  #[doc = "source-name: AtkResNode.Transform"]
  pub unsafe fn base_atk_res_node_transform_ptr(&self) -> *const crate::native::common::math::Matrix2x2 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_TRANSFORM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.Type"]
  pub const BASE_ATK_RES_NODE_TYPE__OFFSET: usize = 64;
  #[doc = "source-name: AtkResNode.Type"]
  pub unsafe fn base_atk_res_node_type__ptr(&self) -> *const crate::native::component::gui::NodeType {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_TYPE__OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.UnkByte_1"]
  pub const BASE_ATK_RES_NODE_UNK_BYTE_1_OFFSET: usize = 159;
  #[doc = "source-name: AtkResNode.UnkByte_1"]
  pub unsafe fn base_atk_res_node_unk_byte_1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_UNK_BYTE_1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.VirtualTable"]
  pub const BASE_ATK_RES_NODE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkResNode.VirtualTable"]
  pub unsafe fn base_atk_res_node_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_res_node_members::AtkResNodeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.Width"]
  pub const BASE_ATK_RES_NODE_WIDTH_OFFSET: usize = 160;
  #[doc = "source-name: AtkResNode.Width"]
  pub unsafe fn base_atk_res_node_width_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_WIDTH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.X"]
  pub const BASE_ATK_RES_NODE_X_OFFSET: usize = 68;
  #[doc = "source-name: AtkResNode.X"]
  pub unsafe fn base_atk_res_node_x_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkTextNode {
  #[doc = "source-name: AtkResNode.Y"]
  pub const BASE_ATK_RES_NODE_Y_OFFSET: usize = 72;
  #[doc = "source-name: AtkResNode.Y"]
  pub unsafe fn base_atk_res_node_y_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_RES_NODE_Y_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FontType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FontType {
  #[doc = "source-name: Axis"]
  pub const AXIS: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FontType {
  #[doc = "source-name: Jupiter"]
  pub const JUPITER: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FontType {
  #[doc = "source-name: JupiterLarge"]
  pub const JUPITER_LARGE: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FontType {
  #[doc = "source-name: Miedinger"]
  pub const MIEDINGER: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FontType {
  #[doc = "source-name: MiedingerMed"]
  pub const MIEDINGER_MED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FontType {
  #[doc = "source-name: TrumpGothic"]
  pub const TRUMP_GOTHIC: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FontType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LinkData {
  pub __storage: [u8; 56]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: IntValue1"]
  pub const INT_VALUE1_OFFSET: usize = 36;
  #[doc = "source-name: IntValue1"]
  pub unsafe fn int_value1(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INT_VALUE1_OFFSET).cast())
  }
  #[doc = "source-name: IntValue1"]
  pub unsafe fn set_int_value1(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INT_VALUE1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: IntValue2"]
  pub const INT_VALUE2_OFFSET: usize = 40;
  #[doc = "source-name: IntValue2"]
  pub unsafe fn int_value2(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INT_VALUE2_OFFSET).cast())
  }
  #[doc = "source-name: IntValue2"]
  pub unsafe fn set_int_value2(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INT_VALUE2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: IntValue3"]
  pub const INT_VALUE3_OFFSET: usize = 44;
  #[doc = "source-name: IntValue3"]
  pub unsafe fn int_value3(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INT_VALUE3_OFFSET).cast())
  }
  #[doc = "source-name: IntValue3"]
  pub unsafe fn set_int_value3(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INT_VALUE3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: LinkColor"]
  pub const LINK_COLOR_OFFSET: usize = 48;
  #[doc = "source-name: LinkColor"]
  pub unsafe fn link_color(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINK_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: LinkColor"]
  pub unsafe fn set_link_color(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LINK_COLOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: LinkGroupId"]
  pub const LINK_GROUP_ID_OFFSET: usize = 32;
  #[doc = "source-name: LinkGroupId"]
  pub unsafe fn link_group_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINK_GROUP_ID_OFFSET).cast())
  }
  #[doc = "source-name: LinkGroupId"]
  pub unsafe fn set_link_group_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LINK_GROUP_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: LinkId"]
  pub const LINK_ID_OFFSET: usize = 28;
  #[doc = "source-name: LinkId"]
  pub unsafe fn link_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINK_ID_OFFSET).cast())
  }
  #[doc = "source-name: LinkId"]
  pub unsafe fn set_link_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LINK_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: LinkIndex"]
  pub const LINK_INDEX_OFFSET: usize = 30;
  #[doc = "source-name: LinkIndex"]
  pub unsafe fn link_index(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINK_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: LinkIndex"]
  pub unsafe fn set_link_index(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LINK_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: LinkType"]
  pub const LINK_TYPE_OFFSET: usize = 27;
  #[doc = "source-name: LinkType"]
  pub unsafe fn link_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINK_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: LinkType"]
  pub unsafe fn set_link_type(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LINK_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: MaxX"]
  pub const MAX_X_OFFSET: usize = 8;
  #[doc = "source-name: MaxX"]
  pub unsafe fn max_x(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_X_OFFSET).cast())
  }
  #[doc = "source-name: MaxX"]
  pub unsafe fn set_max_x(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: MaxY"]
  pub const MAX_Y_OFFSET: usize = 12;
  #[doc = "source-name: MaxY"]
  pub unsafe fn max_y(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_Y_OFFSET).cast())
  }
  #[doc = "source-name: MaxY"]
  pub unsafe fn set_max_y(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: MinX"]
  pub const MIN_X_OFFSET: usize = 0;
  #[doc = "source-name: MinX"]
  pub unsafe fn min_x(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MIN_X_OFFSET).cast())
  }
  #[doc = "source-name: MinX"]
  pub unsafe fn set_min_x(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MIN_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: MinY"]
  pub const MIN_Y_OFFSET: usize = 4;
  #[doc = "source-name: MinY"]
  pub unsafe fn min_y(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MIN_Y_OFFSET).cast())
  }
  #[doc = "source-name: MinY"]
  pub unsafe fn set_min_y(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MIN_Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: Payload"]
  pub const PAYLOAD_OFFSET: usize = 16;
  #[doc = "source-name: Payload"]
  pub unsafe fn payload(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PAYLOAD_OFFSET).cast())
  }
  #[doc = "source-name: Payload"]
  pub unsafe fn set_payload(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PAYLOAD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: PayloadEnd"]
  pub const PAYLOAD_END_OFFSET: usize = 24;
  #[doc = "source-name: PayloadEnd"]
  pub unsafe fn payload_end(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PAYLOAD_END_OFFSET).cast())
  }
  #[doc = "source-name: PayloadEnd"]
  pub unsafe fn set_payload_end(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PAYLOAD_END_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: UIntValue1"]
  pub const U_INT_VALUE1_OFFSET: usize = 36;
  #[doc = "source-name: UIntValue1"]
  pub unsafe fn u_int_value1(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::U_INT_VALUE1_OFFSET).cast())
  }
  #[doc = "source-name: UIntValue1"]
  pub unsafe fn set_u_int_value1(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::U_INT_VALUE1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: UIntValue2"]
  pub const U_INT_VALUE2_OFFSET: usize = 40;
  #[doc = "source-name: UIntValue2"]
  pub unsafe fn u_int_value2(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::U_INT_VALUE2_OFFSET).cast())
  }
  #[doc = "source-name: UIntValue2"]
  pub unsafe fn set_u_int_value2(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::U_INT_VALUE2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LinkData {
  #[doc = "source-name: UIntValue3"]
  pub const U_INT_VALUE3_OFFSET: usize = 44;
  #[doc = "source-name: UIntValue3"]
  pub unsafe fn u_int_value3(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::U_INT_VALUE3_OFFSET).cast())
  }
  #[doc = "source-name: UIntValue3"]
  pub unsafe fn set_u_int_value3(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::U_INT_VALUE3_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TextFlags(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextFlags {
  #[doc = "source-name: AutoAdjustNodeSize"]
  pub const AUTO_ADJUST_NODE_SIZE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextFlags {
  #[doc = "source-name: Bold"]
  pub const BOLD: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextFlags {
  #[doc = "source-name: Edge"]
  pub const EDGE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextFlags {
  #[doc = "source-name: Ellipsis"]
  pub const ELLIPSIS: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextFlags {
  #[doc = "source-name: Emboss"]
  pub const EMBOSS: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextFlags {
  #[doc = "source-name: FixedFontResolution"]
  pub const FIXED_FONT_RESOLUTION: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextFlags {
  #[doc = "source-name: FontCache"]
  pub const FONT_CACHE: Self = Self(16384);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextFlags {
  #[doc = "source-name: Glare"]
  pub const GLARE: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextFlags {
  #[doc = "source-name: Italic"]
  pub const ITALIC: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextFlags {
  #[doc = "source-name: LinkData"]
  pub const LINK_DATA: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextFlags {
  #[doc = "source-name: MultiLine"]
  pub const MULTI_LINE: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextFlags {
  #[doc = "source-name: OverflowHidden"]
  pub const OVERFLOW_HIDDEN: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextFlags {
  #[doc = "source-name: WordWrap"]
  pub const WORD_WRAP: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TextFlags {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkTextNode {
  /// source-name: ApplyTextFlow
  /// Generated native callable for ApplyTextFlow.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn apply_text_flow_6a490f0665<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6a490f066510>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkTextNode {
  /// source-name: BuildFontCache
  /// Generated native callable for BuildFontCache.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn build_font_cache_4de00620c0<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4de00620c05c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkTextNode {
  /// source-name: FreeFontCache
  /// Generated native callable for FreeFontCache.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn free_font_cache_7f3c44ef13<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7f3c44ef1361>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkTextNode {
  /// source-name: GetTextDrawSize
  /// Generated native callable for GetTextDrawSize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_text_draw_size_c3f8ae6ce9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_width: *mut u16,
    out_height: *mut u16,
    text: *mut u8,
    start: i32,
    end: i32,
    consider_scale: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c3f8ae6ce953>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut u16, *mut u16, *mut u8, i32, i32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          out_width,
          out_height,
          text,
          start,
          end,
          consider_scale
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkTextNode {
  /// source-name: ResizeNodeForCurrentText
  /// Generated native callable for ResizeNodeForCurrentText.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn resize_node_for_current_text_5060dfc8ec<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5060dfc8ec7c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkTextNode {
  /// source-name: SetNumber
  /// Generated native callable for SetNumber.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_number_acf449b68d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    num: i32,
    show_comma_delimiters: u8,
    show_plus_sign: u8,
    digits: u8,
    add_zero_padding: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_acf449b68d9b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, u8, u8, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          num,
          show_comma_delimiters,
          show_plus_sign,
          digits,
          add_zero_padding
        )
      });
    }
  }
}