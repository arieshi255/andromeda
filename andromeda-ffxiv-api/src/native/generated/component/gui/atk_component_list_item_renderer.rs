// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentListItemRenderer {
  pub __storage: [u8; 424]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkComponentButton"]
  pub const ATK_COMPONENT_BUTTON_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentButton"]
  pub unsafe fn atk_component_button(&self) -> crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_COMPONENT_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: AtkComponentButton"]
  pub unsafe fn set_atk_component_button(&mut self, value: crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_COMPONENT_BUTTON_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkDragDropInterface"]
  pub const ATK_DRAG_DROP_INTERFACE_OFFSET: usize = 240;
  #[doc = "source-name: AtkDragDropInterface"]
  pub unsafe fn atk_drag_drop_interface(&self) -> crate::native::component::gui::AtkDragDropInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_DRAG_DROP_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AtkDragDropInterface"]
  pub unsafe fn set_atk_drag_drop_interface(&mut self, value: crate::native::component::gui::AtkDragDropInterface) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_DRAG_DROP_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: BitFields1A4"]
  pub const BIT_FIELDS1A4_OFFSET: usize = 420;
  #[doc = "source-name: BitFields1A4"]
  pub unsafe fn bit_fields1a4(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BIT_FIELDS1A4_OFFSET).cast())
  }
  #[doc = "source-name: BitFields1A4"]
  pub unsafe fn set_bit_fields1a4(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BIT_FIELDS1A4_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: CollisionNodeList"]
  pub const COLLISION_NODE_LIST_OFFSET: usize = 344;
  #[doc = "source-name: CollisionNodeList"]
  pub unsafe fn collision_node_list(&self) -> *mut *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLLISION_NODE_LIST_OFFSET).cast())
  }
  #[doc = "source-name: CollisionNodeList"]
  pub unsafe fn set_collision_node_list(&mut self, value: *mut *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COLLISION_NODE_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: CollisionNodeListCount"]
  pub const COLLISION_NODE_LIST_COUNT_OFFSET: usize = 404;
  #[doc = "source-name: CollisionNodeListCount"]
  pub unsafe fn collision_node_list_count(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::COLLISION_NODE_LIST_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CollisionNodeListCount"]
  pub unsafe fn set_collision_node_list_count(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COLLISION_NODE_LIST_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: DragDropComponent"]
  pub const DRAG_DROP_COMPONENT_OFFSET: usize = 376;
  #[doc = "source-name: DragDropComponent"]
  pub unsafe fn drag_drop_component(&self) -> *mut crate::native::component::gui::AtkComponentDragDrop {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAG_DROP_COMPONENT_OFFSET).cast())
  }
  #[doc = "source-name: DragDropComponent"]
  pub unsafe fn set_drag_drop_component(&mut self, value: *mut crate::native::component::gui::AtkComponentDragDrop) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DRAG_DROP_COMPONENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: DragDropListItemIndex"]
  pub const DRAG_DROP_LIST_ITEM_INDEX_OFFSET: usize = 408;
  #[doc = "source-name: DragDropListItemIndex"]
  pub unsafe fn drag_drop_list_item_index(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DRAG_DROP_LIST_ITEM_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DragDropListItemIndex"]
  pub unsafe fn set_drag_drop_list_item_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DRAG_DROP_LIST_ITEM_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: DragDropMouseDownPosX"]
  pub const DRAG_DROP_MOUSE_DOWN_POS_X_OFFSET: usize = 412;
  #[doc = "source-name: DragDropMouseDownPosX"]
  pub unsafe fn drag_drop_mouse_down_pos_x(&self) -> i16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DRAG_DROP_MOUSE_DOWN_POS_X_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DragDropMouseDownPosX"]
  pub unsafe fn set_drag_drop_mouse_down_pos_x(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DRAG_DROP_MOUSE_DOWN_POS_X_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: DragDropMouseDownPosY"]
  pub const DRAG_DROP_MOUSE_DOWN_POS_Y_OFFSET: usize = 414;
  #[doc = "source-name: DragDropMouseDownPosY"]
  pub unsafe fn drag_drop_mouse_down_pos_y(&self) -> i16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DRAG_DROP_MOUSE_DOWN_POS_Y_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DragDropMouseDownPosY"]
  pub unsafe fn set_drag_drop_mouse_down_pos_y(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DRAG_DROP_MOUSE_DOWN_POS_Y_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: EventNode"]
  pub const EVENT_NODE_OFFSET: usize = 336;
  #[doc = "source-name: EventNode"]
  pub unsafe fn event_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: EventNode"]
  pub unsafe fn set_event_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EVENT_NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: ListItemIndex"]
  pub const LIST_ITEM_INDEX_OFFSET: usize = 388;
  #[doc = "source-name: ListItemIndex"]
  pub unsafe fn list_item_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIST_ITEM_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ListItemIndex"]
  pub unsafe fn set_list_item_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LIST_ITEM_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: OriginalButtonTextHeight"]
  pub const ORIGINAL_BUTTON_TEXT_HEIGHT_OFFSET: usize = 400;
  #[doc = "source-name: OriginalButtonTextHeight"]
  pub unsafe fn original_button_text_height(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ORIGINAL_BUTTON_TEXT_HEIGHT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: OriginalButtonTextHeight"]
  pub unsafe fn set_original_button_text_height(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ORIGINAL_BUTTON_TEXT_HEIGHT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: OriginalHeight"]
  pub const ORIGINAL_HEIGHT_OFFSET: usize = 398;
  #[doc = "source-name: OriginalHeight"]
  pub unsafe fn original_height(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORIGINAL_HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: OriginalHeight"]
  pub unsafe fn set_original_height(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ORIGINAL_HEIGHT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: OriginalWidth"]
  pub const ORIGINAL_WIDTH_OFFSET: usize = 396;
  #[doc = "source-name: OriginalWidth"]
  pub unsafe fn original_width(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORIGINAL_WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: OriginalWidth"]
  pub unsafe fn set_original_width(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ORIGINAL_WIDTH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: OriginalX"]
  pub const ORIGINAL_X_OFFSET: usize = 392;
  #[doc = "source-name: OriginalX"]
  pub unsafe fn original_x(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORIGINAL_X_OFFSET).cast())
  }
  #[doc = "source-name: OriginalX"]
  pub unsafe fn set_original_x(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ORIGINAL_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: OriginalY"]
  pub const ORIGINAL_Y_OFFSET: usize = 394;
  #[doc = "source-name: OriginalY"]
  pub unsafe fn original_y(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORIGINAL_Y_OFFSET).cast())
  }
  #[doc = "source-name: OriginalY"]
  pub unsafe fn set_original_y(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ORIGINAL_Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: Populator"]
  pub const POPULATOR_OFFSET: usize = 296;
  #[doc = "source-name: Populator"]
  pub unsafe fn populator(&self) -> crate::native::component::gui::AtkComponentListItemPopulator {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POPULATOR_OFFSET).cast())
  }
  #[doc = "source-name: Populator"]
  pub unsafe fn set_populator(&mut self, value: crate::native::component::gui::AtkComponentListItemPopulator) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POPULATOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: RowTemplateNode"]
  pub const ROW_TEMPLATE_NODE_OFFSET: usize = 288;
  #[doc = "source-name: RowTemplateNode"]
  pub unsafe fn row_template_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROW_TEMPLATE_NODE_OFFSET).cast())
  }
  #[doc = "source-name: RowTemplateNode"]
  pub unsafe fn set_row_template_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ROW_TEMPLATE_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: RowTemplateNodeCount"]
  pub const ROW_TEMPLATE_NODE_COUNT_OFFSET: usize = 420;
  #[doc = "source-name: RowTemplateNodeCount"]
  pub unsafe fn row_template_node_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROW_TEMPLATE_NODE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: RowTemplateNodeCount"]
  pub unsafe fn set_row_template_node_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ROW_TEMPLATE_NODE_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: RowTemplateNodeCountByte"]
  pub const ROW_TEMPLATE_NODE_COUNT_BYTE_OFFSET: usize = 420;
  #[doc = "source-name: RowTemplateNodeCountByte"]
  pub unsafe fn row_template_node_count_byte(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ROW_TEMPLATE_NODE_COUNT_BYTE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RowTemplateNodeCountByte"]
  pub unsafe fn set_row_template_node_count_byte(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ROW_TEMPLATE_NODE_COUNT_BYTE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: RowTemplateNodeList"]
  pub const ROW_TEMPLATE_NODE_LIST_OFFSET: usize = 288;
  #[doc = "source-name: RowTemplateNodeList"]
  pub unsafe fn row_template_node_list(&self) -> *mut *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROW_TEMPLATE_NODE_LIST_OFFSET).cast())
  }
  #[doc = "source-name: RowTemplateNodeList"]
  pub unsafe fn set_row_template_node_list(&mut self, value: *mut *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ROW_TEMPLATE_NODE_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: Unk1A0DragDropOwnerNodeScreenX"]
  pub const UNK1A0_DRAG_DROP_OWNER_NODE_SCREEN_X_OFFSET: usize = 416;
  #[doc = "source-name: Unk1A0DragDropOwnerNodeScreenX"]
  pub unsafe fn unk1a0_drag_drop_owner_node_screen_x(&self) -> i16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::UNK1A0_DRAG_DROP_OWNER_NODE_SCREEN_X_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: Unk1A0DragDropOwnerNodeScreenX"]
  pub unsafe fn set_unk1a0_drag_drop_owner_node_screen_x(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::UNK1A0_DRAG_DROP_OWNER_NODE_SCREEN_X_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: Unk1A2DragDropOwnerNodeScreenY"]
  pub const UNK1A2_DRAG_DROP_OWNER_NODE_SCREEN_Y_OFFSET: usize = 418;
  #[doc = "source-name: Unk1A2DragDropOwnerNodeScreenY"]
  pub unsafe fn unk1a2_drag_drop_owner_node_screen_y(&self) -> i16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::UNK1A2_DRAG_DROP_OWNER_NODE_SCREEN_Y_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: Unk1A2DragDropOwnerNodeScreenY"]
  pub unsafe fn set_unk1a2_drag_drop_owner_node_screen_y(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::UNK1A2_DRAG_DROP_OWNER_NODE_SCREEN_Y_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::component::gui::atk_component_list_item_renderer_members::AtkComponentListItemRendererVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_list_item_renderer_members::AtkComponentListItemRendererVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkComponentButton.AtkComponentBase"]
  pub const BASE_ATK_COMPONENT_BUTTON_ATK_COMPONENT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentButton.AtkComponentBase"]
  pub unsafe fn base_atk_component_button_atk_component_base_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkComponentBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_ATK_COMPONENT_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkComponentButton.AtkResNode"]
  pub const BASE_ATK_COMPONENT_BUTTON_ATK_RES_NODE_OFFSET: usize = 160;
  #[doc = "source-name: AtkComponentButton.AtkResNode"]
  pub unsafe fn base_atk_component_button_atk_res_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_ATK_RES_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkComponentButton.Bottom"]
  pub const BASE_ATK_COMPONENT_BUTTON_BOTTOM_OFFSET: usize = 198;
  #[doc = "source-name: AtkComponentButton.Bottom"]
  pub unsafe fn base_atk_component_button_bottom_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_BOTTOM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkComponentButton.ButtonBGNode"]
  pub const BASE_ATK_COMPONENT_BUTTON_BUTTON_BG_NODE_OFFSET: usize = 208;
  #[doc = "source-name: AtkComponentButton.ButtonBGNode"]
  pub unsafe fn base_atk_component_button_button_bg_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_BUTTON_BG_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkComponentButton.ButtonTextNode"]
  pub const BASE_ATK_COMPONENT_BUTTON_BUTTON_TEXT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: AtkComponentButton.ButtonTextNode"]
  pub unsafe fn base_atk_component_button_button_text_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkTextNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_BUTTON_TEXT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkComponentButton.ComponentFlags"]
  pub const BASE_ATK_COMPONENT_BUTTON_COMPONENT_FLAGS_OFFSET: usize = 152;
  #[doc = "source-name: AtkComponentButton.ComponentFlags"]
  pub unsafe fn base_atk_component_button_component_flags_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_COMPONENT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkComponentButton.CursorNavigationInfo"]
  pub const BASE_ATK_COMPONENT_BUTTON_CURSOR_NAVIGATION_INFO_OFFSET: usize = 180;
  #[doc = "source-name: AtkComponentButton.CursorNavigationInfo"]
  pub unsafe fn base_atk_component_button_cursor_navigation_info_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkCursorNavigationInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_CURSOR_NAVIGATION_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkComponentButton.Flags"]
  pub const BASE_ATK_COMPONENT_BUTTON_FLAGS_OFFSET: usize = 232;
  #[doc = "source-name: AtkComponentButton.Flags"]
  pub unsafe fn base_atk_component_button_flags_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkComponentButton.Left"]
  pub const BASE_ATK_COMPONENT_BUTTON_LEFT_OFFSET: usize = 192;
  #[doc = "source-name: AtkComponentButton.Left"]
  pub unsafe fn base_atk_component_button_left_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_LEFT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkComponentButton.OwnerNode"]
  pub const BASE_ATK_COMPONENT_BUTTON_OWNER_NODE_OFFSET: usize = 168;
  #[doc = "source-name: AtkComponentButton.OwnerNode"]
  pub unsafe fn base_atk_component_button_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkComponentButton.Right"]
  pub const BASE_ATK_COMPONENT_BUTTON_RIGHT_OFFSET: usize = 196;
  #[doc = "source-name: AtkComponentButton.Right"]
  pub unsafe fn base_atk_component_button_right_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_RIGHT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkComponentButton.SoundEffectId"]
  pub const BASE_ATK_COMPONENT_BUTTON_SOUND_EFFECT_ID_OFFSET: usize = 176;
  #[doc = "source-name: AtkComponentButton.SoundEffectId"]
  pub unsafe fn base_atk_component_button_sound_effect_id_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkComponentButton.Top"]
  pub const BASE_ATK_COMPONENT_BUTTON_TOP_OFFSET: usize = 194;
  #[doc = "source-name: AtkComponentButton.Top"]
  pub unsafe fn base_atk_component_button_top_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_TOP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkComponentButton.UldManager"]
  pub const BASE_ATK_COMPONENT_BUTTON_ULD_MANAGER_OFFSET: usize = 8;
  #[doc = "source-name: AtkComponentButton.UldManager"]
  pub unsafe fn base_atk_component_button_uld_manager_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkComponentButton.VirtualTable"]
  pub const BASE_ATK_COMPONENT_BUTTON_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentButton.VirtualTable"]
  pub unsafe fn base_atk_component_button_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_component_button_members::AtkComponentButtonVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BUTTON_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkDragDropInterface.ActiveNode"]
  pub const BASE_ATK_DRAG_DROP_INTERFACE_ACTIVE_NODE_OFFSET: usize = 256;
  #[doc = "source-name: AtkDragDropInterface.ActiveNode"]
  pub unsafe fn base_atk_drag_drop_interface_active_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_DRAG_DROP_INTERFACE_ACTIVE_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkDragDropInterface.ComponentNode"]
  pub const BASE_ATK_DRAG_DROP_INTERFACE_COMPONENT_NODE_OFFSET: usize = 248;
  #[doc = "source-name: AtkDragDropInterface.ComponentNode"]
  pub unsafe fn base_atk_drag_drop_interface_component_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_DRAG_DROP_INTERFACE_COMPONENT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkDragDropInterface.DragDropReferenceIndex"]
  pub const BASE_ATK_DRAG_DROP_INTERFACE_DRAG_DROP_REFERENCE_INDEX_OFFSET: usize = 280;
  #[doc = "source-name: AtkDragDropInterface.DragDropReferenceIndex"]
  pub unsafe fn base_atk_drag_drop_interface_drag_drop_reference_index_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_DRAG_DROP_INTERFACE_DRAG_DROP_REFERENCE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkDragDropInterface.DragDropSoundEffectSuppression"]
  pub const BASE_ATK_DRAG_DROP_INTERFACE_DRAG_DROP_SOUND_EFFECT_SUPPRESSION_OFFSET: usize = 283;
  #[doc = "source-name: AtkDragDropInterface.DragDropSoundEffectSuppression"]
  pub unsafe fn base_atk_drag_drop_interface_drag_drop_sound_effect_suppression_ptr(
    &self
  ) -> *const crate::native::component::gui::atk_drag_drop_interface_members::SoundEffectSuppression {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_DRAG_DROP_INTERFACE_DRAG_DROP_SOUND_EFFECT_SUPPRESSION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkDragDropInterface.DragDropType"]
  pub const BASE_ATK_DRAG_DROP_INTERFACE_DRAG_DROP_TYPE_OFFSET: usize = 276;
  #[doc = "source-name: AtkDragDropInterface.DragDropType"]
  pub unsafe fn base_atk_drag_drop_interface_drag_drop_type_ptr(
    &self
  ) -> *const crate::native::component::gui::DragDropType {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_DRAG_DROP_INTERFACE_DRAG_DROP_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkDragDropInterface.DragStartX"]
  pub const BASE_ATK_DRAG_DROP_INTERFACE_DRAG_START_X_OFFSET: usize = 272;
  #[doc = "source-name: AtkDragDropInterface.DragStartX"]
  pub unsafe fn base_atk_drag_drop_interface_drag_start_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_DRAG_DROP_INTERFACE_DRAG_START_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkDragDropInterface.DragStartY"]
  pub const BASE_ATK_DRAG_DROP_INTERFACE_DRAG_START_Y_OFFSET: usize = 274;
  #[doc = "source-name: AtkDragDropInterface.DragStartY"]
  pub unsafe fn base_atk_drag_drop_interface_drag_start_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_DRAG_DROP_INTERFACE_DRAG_START_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkDragDropInterface.FlyBackData"]
  pub const BASE_ATK_DRAG_DROP_INTERFACE_FLY_BACK_DATA_OFFSET: usize = 264;
  #[doc = "source-name: AtkDragDropInterface.FlyBackData"]
  pub unsafe fn base_atk_drag_drop_interface_fly_back_data_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_drag_drop_interface_members::FlyBackAnimationData {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_DRAG_DROP_INTERFACE_FLY_BACK_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkDragDropInterface.IsActive"]
  pub const BASE_ATK_DRAG_DROP_INTERFACE_IS_ACTIVE_OFFSET: usize = 282;
  #[doc = "source-name: AtkDragDropInterface.IsActive"]
  pub unsafe fn base_atk_drag_drop_interface_is_active_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_DRAG_DROP_INTERFACE_IS_ACTIVE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentListItemRenderer {
  #[doc = "source-name: AtkDragDropInterface.VirtualTable"]
  pub const BASE_ATK_DRAG_DROP_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 240;
  #[doc = "source-name: AtkDragDropInterface.VirtualTable"]
  pub unsafe fn base_atk_drag_drop_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_drag_drop_interface_members::AtkDragDropInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_DRAG_DROP_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentListItemRenderer {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_c2334dc539<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c2334dc53902>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::component::gui::AtkComponentListItemRenderer = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentListItemRenderer {
  /// source-name: StartDragDrop
  /// Generated native callable for StartDragDrop.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn start_drag_drop_b28c8e1995<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    int1: i32,
    icon_id: u32,
    int2: i32
  ) -> Result<*mut crate::native::component::gui::AtkComponentDragDrop, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b28c8e199598>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32,
        u32,
        i32
      )
        -> *mut crate::native::component::gui::AtkComponentDragDrop =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, int1, icon_id, int2) });
    }
  }
}