// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkResNode {
  pub __storage: [u8; 192]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: AddBlue"]
  pub const ADD_BLUE_OFFSET: usize = 144;
  #[doc = "source-name: AddBlue"]
  pub unsafe fn add_blue(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADD_BLUE_OFFSET).cast())
  }
  #[doc = "source-name: AddBlue"]
  pub unsafe fn set_add_blue(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADD_BLUE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: AddBlue_2"]
  pub const ADD_BLUE_2_OFFSET: usize = 150;
  #[doc = "source-name: AddBlue_2"]
  pub unsafe fn add_blue_2(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADD_BLUE_2_OFFSET).cast())
  }
  #[doc = "source-name: AddBlue_2"]
  pub unsafe fn set_add_blue_2(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADD_BLUE_2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: AddGreen"]
  pub const ADD_GREEN_OFFSET: usize = 142;
  #[doc = "source-name: AddGreen"]
  pub unsafe fn add_green(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADD_GREEN_OFFSET).cast())
  }
  #[doc = "source-name: AddGreen"]
  pub unsafe fn set_add_green(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADD_GREEN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: AddGreen_2"]
  pub const ADD_GREEN_2_OFFSET: usize = 148;
  #[doc = "source-name: AddGreen_2"]
  pub unsafe fn add_green_2(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADD_GREEN_2_OFFSET).cast())
  }
  #[doc = "source-name: AddGreen_2"]
  pub unsafe fn set_add_green_2(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADD_GREEN_2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: AddRed"]
  pub const ADD_RED_OFFSET: usize = 140;
  #[doc = "source-name: AddRed"]
  pub unsafe fn add_red(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADD_RED_OFFSET).cast())
  }
  #[doc = "source-name: AddRed"]
  pub unsafe fn set_add_red(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADD_RED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: AddRed_2"]
  pub const ADD_RED_2_OFFSET: usize = 146;
  #[doc = "source-name: AddRed_2"]
  pub unsafe fn add_red_2(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADD_RED_2_OFFSET).cast())
  }
  #[doc = "source-name: AddRed_2"]
  pub unsafe fn set_add_red_2(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADD_RED_2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: Alpha_2"]
  pub const ALPHA_2_OFFSET: usize = 158;
  #[doc = "source-name: Alpha_2"]
  pub unsafe fn alpha_2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ALPHA_2_OFFSET).cast())
  }
  #[doc = "source-name: Alpha_2"]
  pub unsafe fn set_alpha_2(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ALPHA_2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: AtkEventManager"]
  pub const ATK_EVENT_MANAGER_OFFSET: usize = 24;
  #[doc = "source-name: AtkEventManager"]
  pub unsafe fn atk_event_manager(&self) -> crate::native::component::gui::AtkEventManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventManager"]
  pub unsafe fn set_atk_event_manager(&mut self, value: crate::native::component::gui::AtkEventManager) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_MANAGER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: AtkEventTarget"]
  pub const ATK_EVENT_TARGET_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventTarget"]
  pub unsafe fn atk_event_target(&self) -> crate::native::component::gui::AtkEventTarget {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_TARGET_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventTarget"]
  pub unsafe fn set_atk_event_target(&mut self, value: crate::native::component::gui::AtkEventTarget) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_TARGET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: ChildCount"]
  pub const CHILD_COUNT_OFFSET: usize = 66;
  #[doc = "source-name: ChildCount"]
  pub unsafe fn child_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHILD_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ChildCount"]
  pub unsafe fn set_child_count(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHILD_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: ChildNode"]
  pub const CHILD_NODE_OFFSET: usize = 56;
  #[doc = "source-name: ChildNode"]
  pub unsafe fn child_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHILD_NODE_OFFSET).cast())
  }
  #[doc = "source-name: ChildNode"]
  pub unsafe fn set_child_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHILD_NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: Color"]
  pub const COLOR_OFFSET: usize = 128;
  #[doc = "source-name: Color"]
  pub unsafe fn color(&self) -> crate::native::client::graphics::ByteColor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLOR_OFFSET).cast())
  }
  #[doc = "source-name: Color"]
  pub unsafe fn set_color(&mut self, value: crate::native::client::graphics::ByteColor) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COLOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: Depth"]
  pub const DEPTH_OFFSET: usize = 132;
  #[doc = "source-name: Depth"]
  pub unsafe fn depth(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_OFFSET).cast())
  }
  #[doc = "source-name: Depth"]
  pub unsafe fn set_depth(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DEPTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: Depth_2"]
  pub const DEPTH_2_OFFSET: usize = 136;
  #[doc = "source-name: Depth_2"]
  pub unsafe fn depth_2(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEPTH_2_OFFSET).cast())
  }
  #[doc = "source-name: Depth_2"]
  pub unsafe fn set_depth_2(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DEPTH_2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: DrawFlags"]
  pub const DRAW_FLAGS_OFFSET: usize = 176;
  #[doc = "source-name: DrawFlags"]
  pub unsafe fn draw_flags(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAW_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: DrawFlags"]
  pub unsafe fn set_draw_flags(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAW_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: Height"]
  pub const HEIGHT_OFFSET: usize = 162;
  #[doc = "source-name: Height"]
  pub unsafe fn height(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: Height"]
  pub unsafe fn set_height(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HEIGHT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: MultiplyBlue"]
  pub const MULTIPLY_BLUE_OFFSET: usize = 154;
  #[doc = "source-name: MultiplyBlue"]
  pub unsafe fn multiply_blue(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MULTIPLY_BLUE_OFFSET).cast())
  }
  #[doc = "source-name: MultiplyBlue"]
  pub unsafe fn set_multiply_blue(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MULTIPLY_BLUE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: MultiplyBlue_2"]
  pub const MULTIPLY_BLUE_2_OFFSET: usize = 157;
  #[doc = "source-name: MultiplyBlue_2"]
  pub unsafe fn multiply_blue_2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MULTIPLY_BLUE_2_OFFSET).cast())
  }
  #[doc = "source-name: MultiplyBlue_2"]
  pub unsafe fn set_multiply_blue_2(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MULTIPLY_BLUE_2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: MultiplyGreen"]
  pub const MULTIPLY_GREEN_OFFSET: usize = 153;
  #[doc = "source-name: MultiplyGreen"]
  pub unsafe fn multiply_green(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MULTIPLY_GREEN_OFFSET).cast())
  }
  #[doc = "source-name: MultiplyGreen"]
  pub unsafe fn set_multiply_green(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MULTIPLY_GREEN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: MultiplyGreen_2"]
  pub const MULTIPLY_GREEN_2_OFFSET: usize = 156;
  #[doc = "source-name: MultiplyGreen_2"]
  pub unsafe fn multiply_green_2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MULTIPLY_GREEN_2_OFFSET).cast())
  }
  #[doc = "source-name: MultiplyGreen_2"]
  pub unsafe fn set_multiply_green_2(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MULTIPLY_GREEN_2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: MultiplyRed"]
  pub const MULTIPLY_RED_OFFSET: usize = 152;
  #[doc = "source-name: MultiplyRed"]
  pub unsafe fn multiply_red(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MULTIPLY_RED_OFFSET).cast())
  }
  #[doc = "source-name: MultiplyRed"]
  pub unsafe fn set_multiply_red(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MULTIPLY_RED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: MultiplyRed_2"]
  pub const MULTIPLY_RED_2_OFFSET: usize = 155;
  #[doc = "source-name: MultiplyRed_2"]
  pub unsafe fn multiply_red_2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MULTIPLY_RED_2_OFFSET).cast())
  }
  #[doc = "source-name: MultiplyRed_2"]
  pub unsafe fn set_multiply_red_2(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MULTIPLY_RED_2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: NextSiblingNode"]
  pub const NEXT_SIBLING_NODE_OFFSET: usize = 48;
  #[doc = "source-name: NextSiblingNode"]
  pub unsafe fn next_sibling_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEXT_SIBLING_NODE_OFFSET).cast())
  }
  #[doc = "source-name: NextSiblingNode"]
  pub unsafe fn set_next_sibling_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NEXT_SIBLING_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: NodeFlags"]
  pub const NODE_FLAGS_OFFSET: usize = 174;
  #[doc = "source-name: NodeFlags"]
  pub unsafe fn node_flags(&self) -> crate::native::component::gui::NodeFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NODE_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: NodeFlags"]
  pub unsafe fn set_node_flags(&mut self, value: crate::native::component::gui::NodeFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NODE_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: NodeId"]
  pub const NODE_ID_OFFSET: usize = 8;
  #[doc = "source-name: NodeId"]
  pub unsafe fn node_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NODE_ID_OFFSET).cast())
  }
  #[doc = "source-name: NodeId"]
  pub unsafe fn set_node_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NODE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: OriginX"]
  pub const ORIGIN_X_OFFSET: usize = 164;
  #[doc = "source-name: OriginX"]
  pub unsafe fn origin_x(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORIGIN_X_OFFSET).cast())
  }
  #[doc = "source-name: OriginX"]
  pub unsafe fn set_origin_x(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ORIGIN_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: OriginY"]
  pub const ORIGIN_Y_OFFSET: usize = 168;
  #[doc = "source-name: OriginY"]
  pub unsafe fn origin_y(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORIGIN_Y_OFFSET).cast())
  }
  #[doc = "source-name: OriginY"]
  pub unsafe fn set_origin_y(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ORIGIN_Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: ParentNode"]
  pub const PARENT_NODE_OFFSET: usize = 32;
  #[doc = "source-name: ParentNode"]
  pub unsafe fn parent_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARENT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: ParentNode"]
  pub unsafe fn set_parent_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PARENT_NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: PrevSiblingNode"]
  pub const PREV_SIBLING_NODE_OFFSET: usize = 40;
  #[doc = "source-name: PrevSiblingNode"]
  pub unsafe fn prev_sibling_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PREV_SIBLING_NODE_OFFSET).cast())
  }
  #[doc = "source-name: PrevSiblingNode"]
  pub unsafe fn set_prev_sibling_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PREV_SIBLING_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: Priority"]
  pub const PRIORITY_OFFSET: usize = 172;
  #[doc = "source-name: Priority"]
  pub unsafe fn priority(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PRIORITY_OFFSET).cast())
  }
  #[doc = "source-name: Priority"]
  pub unsafe fn set_priority(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PRIORITY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: Rotation"]
  pub const ROTATION_OFFSET: usize = 84;
  #[doc = "source-name: Rotation"]
  pub unsafe fn rotation(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROTATION_OFFSET).cast())
  }
  #[doc = "source-name: Rotation"]
  pub unsafe fn set_rotation(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROTATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: ScaleX"]
  pub const SCALE_X_OFFSET: usize = 76;
  #[doc = "source-name: ScaleX"]
  pub unsafe fn scale_x(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCALE_X_OFFSET).cast())
  }
  #[doc = "source-name: ScaleX"]
  pub unsafe fn set_scale_x(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCALE_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: ScaleY"]
  pub const SCALE_Y_OFFSET: usize = 80;
  #[doc = "source-name: ScaleY"]
  pub unsafe fn scale_y(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCALE_Y_OFFSET).cast())
  }
  #[doc = "source-name: ScaleY"]
  pub unsafe fn set_scale_y(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCALE_Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: ScreenX"]
  pub const SCREEN_X_OFFSET: usize = 112;
  #[doc = "source-name: ScreenX"]
  pub unsafe fn screen_x(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_X_OFFSET).cast())
  }
  #[doc = "source-name: ScreenX"]
  pub unsafe fn set_screen_x(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCREEN_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: ScreenY"]
  pub const SCREEN_Y_OFFSET: usize = 116;
  #[doc = "source-name: ScreenY"]
  pub unsafe fn screen_y(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_Y_OFFSET).cast())
  }
  #[doc = "source-name: ScreenY"]
  pub unsafe fn set_screen_y(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCREEN_Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: Timeline"]
  pub const TIMELINE_OFFSET: usize = 16;
  #[doc = "source-name: Timeline"]
  pub unsafe fn timeline(&self) -> *mut crate::native::component::gui::AtkTimeline {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIMELINE_OFFSET).cast())
  }
  #[doc = "source-name: Timeline"]
  pub unsafe fn set_timeline(&mut self, value: *mut crate::native::component::gui::AtkTimeline) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TIMELINE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: Transform"]
  pub const TRANSFORM_OFFSET: usize = 96;
  #[doc = "source-name: Transform"]
  pub unsafe fn transform(&self) -> crate::native::common::math::Matrix2x2 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSFORM_OFFSET).cast())
  }
  #[doc = "source-name: Transform"]
  pub unsafe fn set_transform(&mut self, value: crate::native::common::math::Matrix2x2) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TRANSFORM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 64;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(&self) -> crate::native::component::gui::NodeType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(&mut self, value: crate::native::component::gui::NodeType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: UnkByte_1"]
  pub const UNK_BYTE_1_OFFSET: usize = 159;
  #[doc = "source-name: UnkByte_1"]
  pub unsafe fn unk_byte_1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_BYTE_1_OFFSET).cast())
  }
  #[doc = "source-name: UnkByte_1"]
  pub unsafe fn set_unk_byte_1(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_BYTE_1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_res_node_members::AtkResNodeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_res_node_members::AtkResNodeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: Width"]
  pub const WIDTH_OFFSET: usize = 160;
  #[doc = "source-name: Width"]
  pub unsafe fn width(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: Width"]
  pub unsafe fn set_width(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WIDTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: X"]
  pub const X_OFFSET: usize = 68;
  #[doc = "source-name: X"]
  pub unsafe fn x(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::X_OFFSET).cast())
  }
  #[doc = "source-name: X"]
  pub unsafe fn set_x(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: Y"]
  pub const Y_OFFSET: usize = 72;
  #[doc = "source-name: Y"]
  pub unsafe fn y(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::Y_OFFSET).cast())
  }
  #[doc = "source-name: Y"]
  pub unsafe fn set_y(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkResNode {
  #[doc = "source-name: AtkEventTarget.VirtualTable"]
  pub const BASE_ATK_EVENT_TARGET_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventTarget.VirtualTable"]
  pub unsafe fn base_atk_event_target_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_event_target_members::AtkEventTargetVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_TARGET_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct NodeFlags(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  #[doc = "source-name: AnchorBottom"]
  pub const ANCHOR_BOTTOM: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  #[doc = "source-name: AnchorLeft"]
  pub const ANCHOR_LEFT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  #[doc = "source-name: AnchorRight"]
  pub const ANCHOR_RIGHT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  #[doc = "source-name: AnchorTop"]
  pub const ANCHOR_TOP: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  #[doc = "source-name: Clip"]
  pub const CLIP: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  #[doc = "source-name: Droppable"]
  pub const DROPPABLE: Self = Self(2048);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  #[doc = "source-name: EmitsEvents"]
  pub const EMITS_EVENTS: Self = Self(8192);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  #[doc = "source-name: Enabled"]
  pub const ENABLED: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  #[doc = "source-name: Fill"]
  pub const FILL: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  #[doc = "source-name: Focusable"]
  pub const FOCUSABLE: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  #[doc = "source-name: HasCollision"]
  pub const HAS_COLLISION: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  #[doc = "source-name: IsTopNode"]
  pub const IS_TOP_NODE: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  #[doc = "source-name: RespondToMouse"]
  pub const RESPOND_TO_MOUSE: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  #[doc = "source-name: UnkFlag2"]
  pub const UNK_FLAG2: Self = Self(32768);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  #[doc = "source-name: UseDepthBasedPriority"]
  pub const USE_DEPTH_BASED_PRIORITY: Self = Self(16384);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  #[doc = "source-name: Visible"]
  pub const VISIBLE: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NodeFlags {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: CheckCollisionAtCoords
  /// Generated native callable for CheckCollisionAtCoords.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn check_collision_at_coords_6d52eb3fbe<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    x: i16,
    y: i16,
    inclusive: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6d52eb3fbe41>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i16, i16, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, x, y, inclusive) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: ClearEvents
  /// Generated native callable for ClearEvents.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_events_b5a3e6b8d9<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b5a3e6b8d95d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_c3d9d1d691<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkResNode, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c3d9d1d691cd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::component::gui::AtkResNode =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: Destroy
  /// Generated native callable for Destroy.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn destroy_3aabbb9ccc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3aabbb9ccc26>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: DisableTimeline
  /// Generated native callable for DisableTimeline.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn disable_timeline_e03124d9b8<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e03124d9b8fe>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: DispatchEvent
  /// Generated native callable for DispatchEvent.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dispatch_event_4bdc00e262<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    evt: *mut crate::native::component::gui::atk_event_dispatcher_members::Event
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4bdc00e262b3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::atk_event_dispatcher_members::Event
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, evt) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: EnableTimeline
  /// Generated native callable for EnableTimeline.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn enable_timeline_b0f9192aa8<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b0f9192aa853>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkClippingMaskNode
  /// Generated native callable for GetAsAtkClippingMaskNode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_clipping_mask_node_bf8c955ca4<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkClippingMaskNode, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_bf8c955ca4af>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkClippingMaskNode =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkCollisionNode
  /// Generated native callable for GetAsAtkCollisionNode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_collision_node_21ca9165bb<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkCollisionNode, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_21ca9165bbe3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkCollisionNode =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentButton
  /// Generated native callable for GetAsAtkComponentButton.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_button_0ed2fc2e9f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentButton, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0ed2fc2e9f55>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentButton =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentCheckBox
  /// Generated native callable for GetAsAtkComponentCheckBox.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_check_box_56dd09f6db<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentCheckBox, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_56dd09f6db27>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentCheckBox =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentDragDrop
  /// Generated native callable for GetAsAtkComponentDragDrop.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_drag_drop_c8ea0fa5b7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentDragDrop, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c8ea0fa5b75c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentDragDrop =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentDropdownList
  /// Generated native callable for GetAsAtkComponentDropdownList.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_dropdown_list_7db7c6d9a3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentDropDownList, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7db7c6d9a388>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::component::gui::AtkComponentDropDownList = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentGaugeBar
  /// Generated native callable for GetAsAtkComponentGaugeBar.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_gauge_bar_3f004a2c61<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentGaugeBar, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3f004a2c6137>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentGaugeBar =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentGuildLeveCard
  /// Generated native callable for GetAsAtkComponentGuildLeveCard.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_guild_leve_card_dba1f7de71<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentGuildLeveCard, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_dba1f7de71a2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::component::gui::AtkComponentGuildLeveCard = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentHoldButton
  /// Generated native callable for GetAsAtkComponentHoldButton.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_hold_button_323382b4f7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentHoldButton, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_323382b4f7dc>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentHoldButton =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentIconText
  /// Generated native callable for GetAsAtkComponentIconText.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_icon_text_80746a4ca2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentIconText, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_80746a4ca260>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentIconText =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentIcon
  /// Generated native callable for GetAsAtkComponentIcon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_icon_4dd80251a8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentIcon, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4dd80251a84a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentIcon =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentJournalCanvas
  /// Generated native callable for GetAsAtkComponentJournalCanvas.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_journal_canvas_c7f15a0d3f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentJournalCanvas, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c7f15a0d3f98>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::component::gui::AtkComponentJournalCanvas = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentListItemRenderer
  /// Generated native callable for GetAsAtkComponentListItemRenderer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_list_item_renderer_483a65fba6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentListItemRenderer, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_483a65fba689>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::component::gui::AtkComponentListItemRenderer = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentList
  /// Generated native callable for GetAsAtkComponentList.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_list_10c107b354<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentList, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_10c107b35430>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentList =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentMap
  /// Generated native callable for GetAsAtkComponentMap.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_map_5390ce80f1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentMap, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5390ce80f1f3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      ) -> *mut crate::native::component::gui::AtkComponentMap =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentMultipurpose
  /// Generated native callable for GetAsAtkComponentMultipurpose.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_multipurpose_eca62b3e1f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentMultipurpose, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_eca62b3e1f18>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::component::gui::AtkComponentMultipurpose = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentNode
  /// Generated native callable for GetAsAtkComponentNode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_node_24e4b7e644<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentNode, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_24e4b7e644d1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentNode =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentNumericInput
  /// Generated native callable for GetAsAtkComponentNumericInput.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_numeric_input_6e3f853154<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6e3f853154d7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::component::gui::AtkComponentNumericInput = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentPortrait
  /// Generated native callable for GetAsAtkComponentPortrait.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_portrait_cb10cdf9e0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentPortrait, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cb10cdf9e013>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentPortrait =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentPreview
  /// Generated native callable for GetAsAtkComponentPreview.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_preview_2131afc4ec<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentPreview, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2131afc4ec1c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentPreview =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentRadioButton
  /// Generated native callable for GetAsAtkComponentRadioButton.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_radio_button_8497b7ac75<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentRadioButton, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8497b7ac7560>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::component::gui::AtkComponentRadioButton = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentScrollBar
  /// Generated native callable for GetAsAtkComponentScrollBar.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_scroll_bar_ee1f6bf582<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentScrollBar, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ee1f6bf582ba>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentScrollBar =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentSlider
  /// Generated native callable for GetAsAtkComponentSlider.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_slider_a3a46e28ac<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentSlider, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a3a46e28ac26>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentSlider =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkResNode {
  /// source-name: GetAsAtkComponentTab
  /// Generated native callable for GetAsAtkComponentTab.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_as_atk_component_tab_88497bb446<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentTab, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_88497bb446e5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      ) -> *mut crate::native::component::gui::AtkComponentTab =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}