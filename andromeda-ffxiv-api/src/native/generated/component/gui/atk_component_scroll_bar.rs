// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentScrollBar {
  pub __storage: [u8; 320]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: ArrowDownButton"]
  pub const ARROW_DOWN_BUTTON_OFFSET: usize = 232;
  #[doc = "source-name: ArrowDownButton"]
  pub unsafe fn arrow_down_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARROW_DOWN_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: ArrowDownButton"]
  pub unsafe fn set_arrow_down_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ARROW_DOWN_BUTTON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: ArrowUpButton"]
  pub const ARROW_UP_BUTTON_OFFSET: usize = 224;
  #[doc = "source-name: ArrowUpButton"]
  pub unsafe fn arrow_up_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARROW_UP_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: ArrowUpButton"]
  pub unsafe fn set_arrow_up_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ARROW_UP_BUTTON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: AtkComponentBase"]
  pub const ATK_COMPONENT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentBase"]
  pub unsafe fn atk_component_base(&self) -> crate::native::component::gui::AtkComponentBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_COMPONENT_BASE_OFFSET).cast())
  }
  #[doc = "source-name: AtkComponentBase"]
  pub unsafe fn set_atk_component_base(&mut self, value: crate::native::component::gui::AtkComponentBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_COMPONENT_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: ContentCollisionNode"]
  pub const CONTENT_COLLISION_NODE_OFFSET: usize = 248;
  #[doc = "source-name: ContentCollisionNode"]
  pub unsafe fn content_collision_node(&self) -> *mut crate::native::component::gui::AtkCollisionNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_COLLISION_NODE_OFFSET).cast())
  }
  #[doc = "source-name: ContentCollisionNode"]
  pub unsafe fn set_content_collision_node(&mut self, value: *mut crate::native::component::gui::AtkCollisionNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTENT_COLLISION_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: ContentNode"]
  pub const CONTENT_NODE_OFFSET: usize = 240;
  #[doc = "source-name: ContentNode"]
  pub unsafe fn content_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: ContentNode"]
  pub unsafe fn set_content_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONTENT_NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: ContentNodeOffScreenLength"]
  pub const CONTENT_NODE_OFF_SCREEN_LENGTH_OFFSET: usize = 306;
  #[doc = "source-name: ContentNodeOffScreenLength"]
  pub unsafe fn content_node_off_screen_length(&self) -> i16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTENT_NODE_OFF_SCREEN_LENGTH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContentNodeOffScreenLength"]
  pub unsafe fn set_content_node_off_screen_length(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTENT_NODE_OFF_SCREEN_LENGTH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: ContentNodeOffset"]
  pub const CONTENT_NODE_OFFSET_OFFSET: usize = 304;
  #[doc = "source-name: ContentNodeOffset"]
  pub unsafe fn content_node_offset(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_NODE_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: ContentNodeOffset"]
  pub unsafe fn set_content_node_offset(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTENT_NODE_OFFSET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: EmptyLength"]
  pub const EMPTY_LENGTH_OFFSET: usize = 288;
  #[doc = "source-name: EmptyLength"]
  pub unsafe fn empty_length(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EMPTY_LENGTH_OFFSET).cast())
  }
  #[doc = "source-name: EmptyLength"]
  pub unsafe fn set_empty_length(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EMPTY_LENGTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: FadeBottomNode"]
  pub const FADE_BOTTOM_NODE_OFFSET: usize = 264;
  #[doc = "source-name: FadeBottomNode"]
  pub unsafe fn fade_bottom_node(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_BOTTOM_NODE_OFFSET).cast())
  }
  #[doc = "source-name: FadeBottomNode"]
  pub unsafe fn set_fade_bottom_node(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FADE_BOTTOM_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: FadeTopNode"]
  pub const FADE_TOP_NODE_OFFSET: usize = 256;
  #[doc = "source-name: FadeTopNode"]
  pub unsafe fn fade_top_node(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FADE_TOP_NODE_OFFSET).cast())
  }
  #[doc = "source-name: FadeTopNode"]
  pub unsafe fn set_fade_top_node(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FADE_TOP_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: IsAcceptingMouseWheelEvents"]
  pub const IS_ACCEPTING_MOUSE_WHEEL_EVENTS_OFFSET: usize = 315;
  #[doc = "source-name: IsAcceptingMouseWheelEvents"]
  pub unsafe fn is_accepting_mouse_wheel_events(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_ACCEPTING_MOUSE_WHEEL_EVENTS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsAcceptingMouseWheelEvents"]
  pub unsafe fn set_is_accepting_mouse_wheel_events(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_ACCEPTING_MOUSE_WHEEL_EVENTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: IsBeingDragged"]
  pub const IS_BEING_DRAGGED_OFFSET: usize = 311;
  #[doc = "source-name: IsBeingDragged"]
  pub unsafe fn is_being_dragged(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_BEING_DRAGGED_OFFSET).cast())
  }
  #[doc = "source-name: IsBeingDragged"]
  pub unsafe fn set_is_being_dragged(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_BEING_DRAGGED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: IsContentNodeTextNode"]
  pub const IS_CONTENT_NODE_TEXT_NODE_OFFSET: usize = 316;
  #[doc = "source-name: IsContentNodeTextNode"]
  pub unsafe fn is_content_node_text_node(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_CONTENT_NODE_TEXT_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsContentNodeTextNode"]
  pub unsafe fn set_is_content_node_text_node(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_CONTENT_NODE_TEXT_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: IsInputVertical"]
  pub const IS_INPUT_VERTICAL_OFFSET: usize = 309;
  #[doc = "source-name: IsInputVertical"]
  pub unsafe fn is_input_vertical(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_INPUT_VERTICAL_OFFSET).cast())
  }
  #[doc = "source-name: IsInputVertical"]
  pub unsafe fn set_is_input_vertical(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_INPUT_VERTICAL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: IsScrollDecrementPending"]
  pub const IS_SCROLL_DECREMENT_PENDING_OFFSET: usize = 313;
  #[doc = "source-name: IsScrollDecrementPending"]
  pub unsafe fn is_scroll_decrement_pending(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_SCROLL_DECREMENT_PENDING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsScrollDecrementPending"]
  pub unsafe fn set_is_scroll_decrement_pending(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_SCROLL_DECREMENT_PENDING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: IsScrollIncrementPending"]
  pub const IS_SCROLL_INCREMENT_PENDING_OFFSET: usize = 314;
  #[doc = "source-name: IsScrollIncrementPending"]
  pub unsafe fn is_scroll_increment_pending(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_SCROLL_INCREMENT_PENDING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsScrollIncrementPending"]
  pub unsafe fn set_is_scroll_increment_pending(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_SCROLL_INCREMENT_PENDING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: IsThumbLengthFixed"]
  pub const IS_THUMB_LENGTH_FIXED_OFFSET: usize = 312;
  #[doc = "source-name: IsThumbLengthFixed"]
  pub unsafe fn is_thumb_length_fixed(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_THUMB_LENGTH_FIXED_OFFSET).cast())
  }
  #[doc = "source-name: IsThumbLengthFixed"]
  pub unsafe fn set_is_thumb_length_fixed(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_THUMB_LENGTH_FIXED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: IsThumbLengthVertical"]
  pub const IS_THUMB_LENGTH_VERTICAL_OFFSET: usize = 310;
  #[doc = "source-name: IsThumbLengthVertical"]
  pub unsafe fn is_thumb_length_vertical(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_THUMB_LENGTH_VERTICAL_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsThumbLengthVertical"]
  pub unsafe fn set_is_thumb_length_vertical(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_THUMB_LENGTH_VERTICAL_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: IsVertical"]
  pub const IS_VERTICAL_OFFSET: usize = 308;
  #[doc = "source-name: IsVertical"]
  pub unsafe fn is_vertical(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_VERTICAL_OFFSET).cast())
  }
  #[doc = "source-name: IsVertical"]
  pub unsafe fn set_is_vertical(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_VERTICAL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: Margin"]
  pub const MARGIN_OFFSET: usize = 300;
  #[doc = "source-name: Margin"]
  pub unsafe fn margin(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MARGIN_OFFSET).cast())
  }
  #[doc = "source-name: Margin"]
  pub unsafe fn set_margin(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MARGIN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: MinThumbLength"]
  pub const MIN_THUMB_LENGTH_OFFSET: usize = 298;
  #[doc = "source-name: MinThumbLength"]
  pub unsafe fn min_thumb_length(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MIN_THUMB_LENGTH_OFFSET).cast())
  }
  #[doc = "source-name: MinThumbLength"]
  pub unsafe fn set_min_thumb_length(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MIN_THUMB_LENGTH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: MouseDownScreenPos"]
  pub const MOUSE_DOWN_SCREEN_POS_OFFSET: usize = 294;
  #[doc = "source-name: MouseDownScreenPos"]
  pub unsafe fn mouse_down_screen_pos(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUSE_DOWN_SCREEN_POS_OFFSET).cast())
  }
  #[doc = "source-name: MouseDownScreenPos"]
  pub unsafe fn set_mouse_down_screen_pos(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MOUSE_DOWN_SCREEN_POS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: MouseWheelSpeed"]
  pub const MOUSE_WHEEL_SPEED_OFFSET: usize = 302;
  #[doc = "source-name: MouseWheelSpeed"]
  pub unsafe fn mouse_wheel_speed(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUSE_WHEEL_SPEED_OFFSET).cast())
  }
  #[doc = "source-name: MouseWheelSpeed"]
  pub unsafe fn set_mouse_wheel_speed(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOUSE_WHEEL_SPEED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: OwnerNodeScale"]
  pub const OWNER_NODE_SCALE_OFFSET: usize = 272;
  #[doc = "source-name: OwnerNodeScale"]
  pub unsafe fn owner_node_scale(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWNER_NODE_SCALE_OFFSET).cast())
  }
  #[doc = "source-name: OwnerNodeScale"]
  pub unsafe fn set_owner_node_scale(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OWNER_NODE_SCALE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: PendingScrollPosition"]
  pub const PENDING_SCROLL_POSITION_OFFSET: usize = 284;
  #[doc = "source-name: PendingScrollPosition"]
  pub unsafe fn pending_scroll_position(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PENDING_SCROLL_POSITION_OFFSET).cast())
  }
  #[doc = "source-name: PendingScrollPosition"]
  pub unsafe fn set_pending_scroll_position(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PENDING_SCROLL_POSITION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: ScrollMaxPosition"]
  pub const SCROLL_MAX_POSITION_OFFSET: usize = 276;
  #[doc = "source-name: ScrollMaxPosition"]
  pub unsafe fn scroll_max_position(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCROLL_MAX_POSITION_OFFSET).cast())
  }
  #[doc = "source-name: ScrollMaxPosition"]
  pub unsafe fn set_scroll_max_position(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCROLL_MAX_POSITION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: ScrollPosition"]
  pub const SCROLL_POSITION_OFFSET: usize = 280;
  #[doc = "source-name: ScrollPosition"]
  pub unsafe fn scroll_position(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCROLL_POSITION_OFFSET).cast())
  }
  #[doc = "source-name: ScrollPosition"]
  pub unsafe fn set_scroll_position(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCROLL_POSITION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: ScrollbarLength"]
  pub const SCROLLBAR_LENGTH_OFFSET: usize = 296;
  #[doc = "source-name: ScrollbarLength"]
  pub unsafe fn scrollbar_length(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCROLLBAR_LENGTH_OFFSET).cast())
  }
  #[doc = "source-name: ScrollbarLength"]
  pub unsafe fn set_scrollbar_length(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCROLLBAR_LENGTH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: ThumbButton"]
  pub const THUMB_BUTTON_OFFSET: usize = 200;
  #[doc = "source-name: ThumbButton"]
  pub unsafe fn thumb_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::THUMB_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: ThumbButton"]
  pub unsafe fn set_thumb_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::THUMB_BUTTON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: ThumbNode"]
  pub const THUMB_NODE_OFFSET: usize = 192;
  #[doc = "source-name: ThumbNode"]
  pub unsafe fn thumb_node(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::THUMB_NODE_OFFSET).cast())
  }
  #[doc = "source-name: ThumbNode"]
  pub unsafe fn set_thumb_node(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::THUMB_NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: ThumbPositionStartOffset"]
  pub const THUMB_POSITION_START_OFFSET_OFFSET: usize = 292;
  #[doc = "source-name: ThumbPositionStartOffset"]
  pub unsafe fn thumb_position_start_offset(&self) -> i16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::THUMB_POSITION_START_OFFSET_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ThumbPositionStartOffset"]
  pub unsafe fn set_thumb_position_start_offset(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::THUMB_POSITION_START_OFFSET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: TrackButton"]
  pub const TRACK_BUTTON_OFFSET: usize = 216;
  #[doc = "source-name: TrackButton"]
  pub unsafe fn track_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRACK_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: TrackButton"]
  pub unsafe fn set_track_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TRACK_BUTTON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: TrackNode"]
  pub const TRACK_NODE_OFFSET: usize = 208;
  #[doc = "source-name: TrackNode"]
  pub unsafe fn track_node(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRACK_NODE_OFFSET).cast())
  }
  #[doc = "source-name: TrackNode"]
  pub unsafe fn set_track_node(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TRACK_NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_component_scroll_bar_members::AtkComponentScrollBarVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_scroll_bar_members::AtkComponentScrollBarVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: AtkComponentBase.AtkEventListener"]
  pub const BASE_ATK_COMPONENT_BASE_ATK_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentBase.AtkEventListener"]
  pub unsafe fn base_atk_component_base_atk_event_listener_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkEventListener {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_ATK_EVENT_LISTENER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: AtkComponentBase.AtkResNode"]
  pub const BASE_ATK_COMPONENT_BASE_ATK_RES_NODE_OFFSET: usize = 160;
  #[doc = "source-name: AtkComponentBase.AtkResNode"]
  pub unsafe fn base_atk_component_base_atk_res_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_ATK_RES_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: AtkComponentBase.ComponentFlags"]
  pub const BASE_ATK_COMPONENT_BASE_COMPONENT_FLAGS_OFFSET: usize = 152;
  #[doc = "source-name: AtkComponentBase.ComponentFlags"]
  pub unsafe fn base_atk_component_base_component_flags_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_COMPONENT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: AtkComponentBase.CursorNavigationInfo"]
  pub const BASE_ATK_COMPONENT_BASE_CURSOR_NAVIGATION_INFO_OFFSET: usize = 180;
  #[doc = "source-name: AtkComponentBase.CursorNavigationInfo"]
  pub unsafe fn base_atk_component_base_cursor_navigation_info_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkCursorNavigationInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_CURSOR_NAVIGATION_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: AtkComponentBase.OwnerNode"]
  pub const BASE_ATK_COMPONENT_BASE_OWNER_NODE_OFFSET: usize = 168;
  #[doc = "source-name: AtkComponentBase.OwnerNode"]
  pub unsafe fn base_atk_component_base_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: AtkComponentBase.SoundEffectId"]
  pub const BASE_ATK_COMPONENT_BASE_SOUND_EFFECT_ID_OFFSET: usize = 176;
  #[doc = "source-name: AtkComponentBase.SoundEffectId"]
  pub unsafe fn base_atk_component_base_sound_effect_id_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: AtkComponentBase.UldManager"]
  pub const BASE_ATK_COMPONENT_BASE_ULD_MANAGER_OFFSET: usize = 8;
  #[doc = "source-name: AtkComponentBase.UldManager"]
  pub unsafe fn base_atk_component_base_uld_manager_ptr(&self) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentScrollBar {
  #[doc = "source-name: AtkComponentBase.VirtualTable"]
  pub const BASE_ATK_COMPONENT_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentBase.VirtualTable"]
  pub unsafe fn base_atk_component_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentScrollBar {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_d4d4843594<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d4d48435949c>(__andromeda_receiver as u64)?;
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
impl crate::native::component::gui::AtkComponentScrollBar {
  /// source-name: SetContentNode
  /// Generated native callable for SetContentNode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_content_node_68e52fb55b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    content_node: *mut crate::native::component::gui::AtkResNode,
    content_collision_node: *mut crate::native::component::gui::AtkCollisionNode,
    content_collision_node_height: u16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_68e52fb55b60>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkResNode,
        *mut crate::native::component::gui::AtkCollisionNode,
        u16
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          content_node,
          content_collision_node,
          content_collision_node_height
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentScrollBar {
  /// source-name: SetFadeBottomNode
  /// Generated native callable for SetFadeBottomNode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_fade_bottom_node_1dcf34af01<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    node: *mut crate::native::component::gui::AtkComponentNode
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1dcf34af0131>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkComponentNode
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, node) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentScrollBar {
  /// source-name: SetFadeTopNode
  /// Generated native callable for SetFadeTopNode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_fade_top_node_0dbd6fe1b3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    node: *mut crate::native::component::gui::AtkComponentNode
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0dbd6fe1b318>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkComponentNode
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, node) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentScrollBar {
  /// source-name: SetScrollPosition
  /// Generated native callable for SetScrollPosition.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_scroll_position_95ccdb2ddb<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    position: i32,
    set_scroll_position: u8,
    set_pending_scroll_position: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_95ccdb2ddb87>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          position,
          set_scroll_position,
          set_pending_scroll_position
        )
      });
    }
  }
}