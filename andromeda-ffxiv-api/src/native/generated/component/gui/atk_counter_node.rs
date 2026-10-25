// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkCounterNode {
  pub __storage: [u8; 320]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkCounterNode {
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
impl AtkCounterNode {
  #[doc = "source-name: CommaWidth"]
  pub const COMMA_WIDTH_OFFSET: usize = 205;
  #[doc = "source-name: CommaWidth"]
  pub unsafe fn comma_width(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMMA_WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: CommaWidth"]
  pub unsafe fn set_comma_width(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COMMA_WIDTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkCounterNode {
  #[doc = "source-name: CounterWidth"]
  pub const COUNTER_WIDTH_OFFSET: usize = 212;
  #[doc = "source-name: CounterWidth"]
  pub unsafe fn counter_width(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COUNTER_WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: CounterWidth"]
  pub unsafe fn set_counter_width(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COUNTER_WIDTH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkCounterNode {
  #[doc = "source-name: NodeText"]
  pub const NODE_TEXT_OFFSET: usize = 216;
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
impl AtkCounterNode {
  #[doc = "source-name: NumberWidth"]
  pub const NUMBER_WIDTH_OFFSET: usize = 204;
  #[doc = "source-name: NumberWidth"]
  pub unsafe fn number_width(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUMBER_WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: NumberWidth"]
  pub unsafe fn set_number_width(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NUMBER_WIDTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkCounterNode {
  #[doc = "source-name: PartId"]
  pub const PART_ID_OFFSET: usize = 200;
  #[doc = "source-name: PartId"]
  pub unsafe fn part_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PART_ID_OFFSET).cast())
  }
  #[doc = "source-name: PartId"]
  pub unsafe fn set_part_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PART_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkCounterNode {
  #[doc = "source-name: PartsList"]
  pub const PARTS_LIST_OFFSET: usize = 192;
  #[doc = "source-name: PartsList"]
  pub unsafe fn parts_list(&self) -> *mut crate::native::component::gui::AtkUldPartsList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARTS_LIST_OFFSET).cast())
  }
  #[doc = "source-name: PartsList"]
  pub unsafe fn set_parts_list(&mut self, value: *mut crate::native::component::gui::AtkUldPartsList) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PARTS_LIST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkCounterNode {
  #[doc = "source-name: SpaceWidth"]
  pub const SPACE_WIDTH_OFFSET: usize = 206;
  #[doc = "source-name: SpaceWidth"]
  pub unsafe fn space_width(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SPACE_WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: SpaceWidth"]
  pub unsafe fn set_space_width(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SPACE_WIDTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkCounterNode {
  #[doc = "source-name: TextAlign"]
  pub const TEXT_ALIGN_OFFSET: usize = 208;
  #[doc = "source-name: TextAlign"]
  pub unsafe fn text_align(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_ALIGN_OFFSET).cast())
  }
  #[doc = "source-name: TextAlign"]
  pub unsafe fn set_text_align(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXT_ALIGN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkCounterNode {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_counter_node_members::AtkCounterNodeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_counter_node_members::AtkCounterNodeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl AtkCounterNode {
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
impl crate::native::component::gui::AtkCounterNode {
  /// source-name: SetNumber
  /// Generated native callable for SetNumber.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_number_007bbee8ee<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    number: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_007bbee8eedc>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, number) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkCounterNode {
  /// source-name: UpdateWidth
  /// Generated native callable for UpdateWidth.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_width_2682eaba7a<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2682eaba7ac2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}