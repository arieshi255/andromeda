// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentList {
  pub __storage: [u8; 432]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: AllocatedItemRendererListLength"]
  pub const ALLOCATED_ITEM_RENDERER_LIST_LENGTH_OFFSET: usize = 248;
  #[doc = "source-name: AllocatedItemRendererListLength"]
  pub unsafe fn allocated_item_renderer_list_length(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ALLOCATED_ITEM_RENDERER_LIST_LENGTH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AllocatedItemRendererListLength"]
  pub unsafe fn set_allocated_item_renderer_list_length(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ALLOCATED_ITEM_RENDERER_LIST_LENGTH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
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
impl AtkComponentList {
  #[doc = "source-name: BaseScrollOffset"]
  pub const BASE_SCROLL_OFFSET_OFFSET: usize = 394;
  #[doc = "source-name: BaseScrollOffset"]
  pub unsafe fn base_scroll_offset(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BASE_SCROLL_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: BaseScrollOffset"]
  pub unsafe fn set_base_scroll_offset(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BASE_SCROLL_OFFSET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: BottomFadeComponent"]
  pub const BOTTOM_FADE_COMPONENT_OFFSET: usize = 216;
  #[doc = "source-name: BottomFadeComponent"]
  pub unsafe fn bottom_fade_component(&self) -> *mut crate::native::component::gui::AtkComponentBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BOTTOM_FADE_COMPONENT_OFFSET).cast())
  }
  #[doc = "source-name: BottomFadeComponent"]
  pub unsafe fn set_bottom_fade_component(&mut self, value: *mut crate::native::component::gui::AtkComponentBase) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BOTTOM_FADE_COMPONENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: CallBackInterface"]
  pub const CALL_BACK_INTERFACE_OFFSET: usize = 232;
  #[doc = "source-name: CallBackInterface"]
  pub unsafe fn call_back_interface(&self) -> *mut crate::native::component::gui::ListComponentCallBackInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CALL_BACK_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: CallBackInterface"]
  pub unsafe fn set_call_back_interface(
    &mut self,
    value: *mut crate::native::component::gui::ListComponentCallBackInterface
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CALL_BACK_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: CategoryItemRendererList"]
  pub const CATEGORY_ITEM_RENDERER_LIST_OFFSET: usize = 256;
  #[doc = "source-name: CategoryItemRendererList"]
  pub unsafe fn category_item_renderer_list(
    &self
  ) -> *mut crate::native::component::gui::atk_component_list_members::CategoryItem {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CATEGORY_ITEM_RENDERER_LIST_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CategoryItemRendererList"]
  pub unsafe fn set_category_item_renderer_list(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_list_members::CategoryItem
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CATEGORY_ITEM_RENDERER_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: CollisionNode"]
  pub const COLLISION_NODE_OFFSET: usize = 208;
  #[doc = "source-name: CollisionNode"]
  pub unsafe fn collision_node(&self) -> *mut crate::native::component::gui::AtkCollisionNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLLISION_NODE_OFFSET).cast())
  }
  #[doc = "source-name: CollisionNode"]
  pub unsafe fn set_collision_node(&mut self, value: *mut crate::native::component::gui::AtkCollisionNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COLLISION_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: ColumnCount"]
  pub const COLUMN_COUNT_OFFSET: usize = 366;
  #[doc = "source-name: ColumnCount"]
  pub unsafe fn column_count(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLUMN_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ColumnCount"]
  pub unsafe fn set_column_count(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COLUMN_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: ColumnStepX"]
  pub const COLUMN_STEP_X_OFFSET: usize = 368;
  #[doc = "source-name: ColumnStepX"]
  pub unsafe fn column_step_x(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLUMN_STEP_X_OFFSET).cast())
  }
  #[doc = "source-name: ColumnStepX"]
  pub unsafe fn set_column_step_x(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COLUMN_STEP_X_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: ColumnStepY"]
  pub const COLUMN_STEP_Y_OFFSET: usize = 370;
  #[doc = "source-name: ColumnStepY"]
  pub unsafe fn column_step_y(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLUMN_STEP_Y_OFFSET).cast())
  }
  #[doc = "source-name: ColumnStepY"]
  pub unsafe fn set_column_step_y(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COLUMN_STEP_Y_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: DragDropInterface"]
  pub const DRAG_DROP_INTERFACE_OFFSET: usize = 264;
  #[doc = "source-name: DragDropInterface"]
  pub unsafe fn drag_drop_interface(&self) -> *mut crate::native::component::gui::AtkDragDropInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAG_DROP_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: DragDropInterface"]
  pub unsafe fn set_drag_drop_interface(&mut self, value: *mut crate::native::component::gui::AtkDragDropInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DRAG_DROP_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: DragDropItemIndex"]
  pub const DRAG_DROP_ITEM_INDEX_OFFSET: usize = 328;
  #[doc = "source-name: DragDropItemIndex"]
  pub unsafe fn drag_drop_item_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAG_DROP_ITEM_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: DragDropItemIndex"]
  pub unsafe fn set_drag_drop_item_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DRAG_DROP_ITEM_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: DragDropType"]
  pub const DRAG_DROP_TYPE_OFFSET: usize = 356;
  #[doc = "source-name: DragDropType"]
  pub unsafe fn drag_drop_type(&self) -> crate::native::component::gui::DragDropType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAG_DROP_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: DragDropType"]
  pub unsafe fn set_drag_drop_type(&mut self, value: crate::native::component::gui::DragDropType) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DRAG_DROP_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: DraggingListItemRenderer"]
  pub const DRAGGING_LIST_ITEM_RENDERER_OFFSET: usize = 272;
  #[doc = "source-name: DraggingListItemRenderer"]
  pub unsafe fn dragging_list_item_renderer(&self) -> *mut crate::native::component::gui::AtkComponentListItemRenderer {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DRAGGING_LIST_ITEM_RENDERER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DraggingListItemRenderer"]
  pub unsafe fn set_dragging_list_item_renderer(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentListItemRenderer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DRAGGING_LIST_ITEM_RENDERER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: FirstAtkComponentListItemRenderer"]
  pub const FIRST_ATK_COMPONENT_LIST_ITEM_RENDERER_OFFSET: usize = 192;
  #[doc = "source-name: FirstAtkComponentListItemRenderer"]
  pub unsafe fn first_atk_component_list_item_renderer(
    &self
  ) -> *mut crate::native::component::gui::AtkComponentListItemRenderer {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FIRST_ATK_COMPONENT_LIST_ITEM_RENDERER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FirstAtkComponentListItemRenderer"]
  pub unsafe fn set_first_atk_component_list_item_renderer(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentListItemRenderer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FIRST_ATK_COMPONENT_LIST_ITEM_RENDERER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: FirstVisibleItemIndex"]
  pub const FIRST_VISIBLE_ITEM_INDEX_OFFSET: usize = 296;
  #[doc = "source-name: FirstVisibleItemIndex"]
  pub unsafe fn first_visible_item_index(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FIRST_VISIBLE_ITEM_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FirstVisibleItemIndex"]
  pub unsafe fn set_first_visible_item_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FIRST_VISIBLE_ITEM_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: HeldItemIndex"]
  pub const HELD_ITEM_INDEX_OFFSET: usize = 312;
  #[doc = "source-name: HeldItemIndex"]
  pub unsafe fn held_item_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HELD_ITEM_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: HeldItemIndex"]
  pub unsafe fn set_held_item_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HELD_ITEM_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: HoveredItemCollisionNode"]
  pub const HOVERED_ITEM_COLLISION_NODE_OFFSET: usize = 336;
  #[doc = "source-name: HoveredItemCollisionNode"]
  pub unsafe fn hovered_item_collision_node(&self) -> *mut crate::native::component::gui::AtkCollisionNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HOVERED_ITEM_COLLISION_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HoveredItemCollisionNode"]
  pub unsafe fn set_hovered_item_collision_node(
    &mut self,
    value: *mut crate::native::component::gui::AtkCollisionNode
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HOVERED_ITEM_COLLISION_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: HoveredItemIndex"]
  pub const HOVERED_ITEM_INDEX_OFFSET: usize = 316;
  #[doc = "source-name: HoveredItemIndex"]
  pub unsafe fn hovered_item_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOVERED_ITEM_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: HoveredItemIndex"]
  pub unsafe fn set_hovered_item_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HOVERED_ITEM_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: HoveredItemIndex2"]
  pub const HOVERED_ITEM_INDEX2_OFFSET: usize = 344;
  #[doc = "source-name: HoveredItemIndex2"]
  pub unsafe fn hovered_item_index2(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOVERED_ITEM_INDEX2_OFFSET).cast())
  }
  #[doc = "source-name: HoveredItemIndex2"]
  pub unsafe fn set_hovered_item_index2(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HOVERED_ITEM_INDEX2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: HoveredItemIndex3"]
  pub const HOVERED_ITEM_INDEX3_OFFSET: usize = 352;
  #[doc = "source-name: HoveredItemIndex3"]
  pub unsafe fn hovered_item_index3(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOVERED_ITEM_INDEX3_OFFSET).cast())
  }
  #[doc = "source-name: HoveredItemIndex3"]
  pub unsafe fn set_hovered_item_index3(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HOVERED_ITEM_INDEX3_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: IsAutoResizeHeightEnabled"]
  pub const IS_AUTO_RESIZE_HEIGHT_ENABLED_OFFSET: usize = 410;
  #[doc = "source-name: IsAutoResizeHeightEnabled"]
  pub unsafe fn is_auto_resize_height_enabled(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_AUTO_RESIZE_HEIGHT_ENABLED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsAutoResizeHeightEnabled"]
  pub unsafe fn set_is_auto_resize_height_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_AUTO_RESIZE_HEIGHT_ENABLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: IsCursorNavigationCrossList"]
  pub const IS_CURSOR_NAVIGATION_CROSS_LIST_OFFSET: usize = 424;
  #[doc = "source-name: IsCursorNavigationCrossList"]
  pub unsafe fn is_cursor_navigation_cross_list(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_CURSOR_NAVIGATION_CROSS_LIST_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsCursorNavigationCrossList"]
  pub unsafe fn set_is_cursor_navigation_cross_list(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_CURSOR_NAVIGATION_CROSS_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: IsDroppingDisabled"]
  pub const IS_DROPPING_DISABLED_OFFSET: usize = 406;
  #[doc = "source-name: IsDroppingDisabled"]
  pub unsafe fn is_dropping_disabled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_DROPPING_DISABLED_OFFSET).cast())
  }
  #[doc = "source-name: IsDroppingDisabled"]
  pub unsafe fn set_is_dropping_disabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_DROPPING_DISABLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: IsInputMenuOptionEnabled"]
  pub const IS_INPUT_MENU_OPTION_ENABLED_OFFSET: usize = 417;
  #[doc = "source-name: IsInputMenuOptionEnabled"]
  pub unsafe fn is_input_menu_option_enabled(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_INPUT_MENU_OPTION_ENABLED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsInputMenuOptionEnabled"]
  pub unsafe fn set_is_input_menu_option_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_INPUT_MENU_OPTION_ENABLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: IsInputTopBottomEnabled"]
  pub const IS_INPUT_TOP_BOTTOM_ENABLED_OFFSET: usize = 416;
  #[doc = "source-name: IsInputTopBottomEnabled"]
  pub unsafe fn is_input_top_bottom_enabled(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_INPUT_TOP_BOTTOM_ENABLED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsInputTopBottomEnabled"]
  pub unsafe fn set_is_input_top_bottom_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_INPUT_TOP_BOTTOM_ENABLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: IsItemClickEnabled"]
  pub const IS_ITEM_CLICK_ENABLED_OFFSET: usize = 414;
  #[doc = "source-name: IsItemClickEnabled"]
  pub unsafe fn is_item_click_enabled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_ITEM_CLICK_ENABLED_OFFSET).cast())
  }
  #[doc = "source-name: IsItemClickEnabled"]
  pub unsafe fn set_is_item_click_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_ITEM_CLICK_ENABLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: IsItemInteractionEnabled"]
  pub const IS_ITEM_INTERACTION_ENABLED_OFFSET: usize = 407;
  #[doc = "source-name: IsItemInteractionEnabled"]
  pub unsafe fn is_item_interaction_enabled(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_ITEM_INTERACTION_ENABLED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsItemInteractionEnabled"]
  pub unsafe fn set_is_item_interaction_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_ITEM_INTERACTION_ENABLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: IsScrollBarEnabled"]
  pub const IS_SCROLL_BAR_ENABLED_OFFSET: usize = 403;
  #[doc = "source-name: IsScrollBarEnabled"]
  pub unsafe fn is_scroll_bar_enabled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_SCROLL_BAR_ENABLED_OFFSET).cast())
  }
  #[doc = "source-name: IsScrollBarEnabled"]
  pub unsafe fn set_is_scroll_bar_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_SCROLL_BAR_ENABLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: IsScrollBarVisible"]
  pub const IS_SCROLL_BAR_VISIBLE_OFFSET: usize = 405;
  #[doc = "source-name: IsScrollBarVisible"]
  pub unsafe fn is_scroll_bar_visible(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_SCROLL_BAR_VISIBLE_OFFSET).cast())
  }
  #[doc = "source-name: IsScrollBarVisible"]
  pub unsafe fn set_is_scroll_bar_visible(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_SCROLL_BAR_VISIBLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: IsScrollRefreshPending"]
  pub const IS_SCROLL_REFRESH_PENDING_OFFSET: usize = 412;
  #[doc = "source-name: IsScrollRefreshPending"]
  pub unsafe fn is_scroll_refresh_pending(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_SCROLL_REFRESH_PENDING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsScrollRefreshPending"]
  pub unsafe fn set_is_scroll_refresh_pending(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_SCROLL_REFRESH_PENDING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: IsScrollSnappingEnabled"]
  pub const IS_SCROLL_SNAPPING_ENABLED_OFFSET: usize = 404;
  #[doc = "source-name: IsScrollSnappingEnabled"]
  pub unsafe fn is_scroll_snapping_enabled(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_SCROLL_SNAPPING_ENABLED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsScrollSnappingEnabled"]
  pub unsafe fn set_is_scroll_snapping_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_SCROLL_SNAPPING_ENABLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: IsUpdatePending"]
  pub const IS_UPDATE_PENDING_OFFSET: usize = 411;
  #[doc = "source-name: IsUpdatePending"]
  pub unsafe fn is_update_pending(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_UPDATE_PENDING_OFFSET).cast())
  }
  #[doc = "source-name: IsUpdatePending"]
  pub unsafe fn set_is_update_pending(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_UPDATE_PENDING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: IsVerticalScroll"]
  pub const IS_VERTICAL_SCROLL_OFFSET: usize = 401;
  #[doc = "source-name: IsVerticalScroll"]
  pub unsafe fn is_vertical_scroll(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_VERTICAL_SCROLL_OFFSET).cast())
  }
  #[doc = "source-name: IsVerticalScroll"]
  pub unsafe fn set_is_vertical_scroll(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_VERTICAL_SCROLL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: ItemHeight"]
  pub const ITEM_HEIGHT_OFFSET: usize = 392;
  #[doc = "source-name: ItemHeight"]
  pub unsafe fn item_height(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: ItemHeight"]
  pub unsafe fn set_item_height(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_HEIGHT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: ItemLabels"]
  pub const ITEM_LABELS_OFFSET: usize = 280;
  #[doc = "source-name: ItemLabels"]
  pub unsafe fn item_labels(&self) -> *mut *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_LABELS_OFFSET).cast())
  }
  #[doc = "source-name: ItemLabels"]
  pub unsafe fn set_item_labels(&mut self, value: *mut *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_LABELS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: ItemRendererList"]
  pub const ITEM_RENDERER_LIST_OFFSET: usize = 240;
  #[doc = "source-name: ItemRendererList"]
  pub unsafe fn item_renderer_list(&self) -> *mut crate::native::component::gui::atk_component_list_members::ListItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_RENDERER_LIST_OFFSET).cast())
  }
  #[doc = "source-name: ItemRendererList"]
  pub unsafe fn set_item_renderer_list(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_list_members::ListItem
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ITEM_RENDERER_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: ItemWidth"]
  pub const ITEM_WIDTH_OFFSET: usize = 390;
  #[doc = "source-name: ItemWidth"]
  pub unsafe fn item_width(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: ItemWidth"]
  pub unsafe fn set_item_width(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_WIDTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: ListHeight"]
  pub const LIST_HEIGHT_OFFSET: usize = 388;
  #[doc = "source-name: ListHeight"]
  pub unsafe fn list_height(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIST_HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: ListHeight"]
  pub unsafe fn set_list_height(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LIST_HEIGHT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: ListLength"]
  pub const LIST_LENGTH_OFFSET: usize = 288;
  #[doc = "source-name: ListLength"]
  pub unsafe fn list_length(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIST_LENGTH_OFFSET).cast())
  }
  #[doc = "source-name: ListLength"]
  pub unsafe fn set_list_length(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LIST_LENGTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: ListWidth"]
  pub const LIST_WIDTH_OFFSET: usize = 386;
  #[doc = "source-name: ListWidth"]
  pub unsafe fn list_width(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIST_WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: ListWidth"]
  pub unsafe fn set_list_width(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LIST_WIDTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: MoveInputId"]
  pub const MOVE_INPUT_ID_OFFSET: usize = 399;
  #[doc = "source-name: MoveInputId"]
  pub unsafe fn move_input_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOVE_INPUT_ID_OFFSET).cast())
  }
  #[doc = "source-name: MoveInputId"]
  pub unsafe fn set_move_input_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOVE_INPUT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: NumCategoryRenderers"]
  pub const NUM_CATEGORY_RENDERERS_OFFSET: usize = 396;
  #[doc = "source-name: NumCategoryRenderers"]
  pub unsafe fn num_category_renderers(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_CATEGORY_RENDERERS_OFFSET).cast())
  }
  #[doc = "source-name: NumCategoryRenderers"]
  pub unsafe fn set_num_category_renderers(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NUM_CATEGORY_RENDERERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: NumVisibleColumns"]
  pub const NUM_VISIBLE_COLUMNS_OFFSET: usize = 372;
  #[doc = "source-name: NumVisibleColumns"]
  pub unsafe fn num_visible_columns(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_VISIBLE_COLUMNS_OFFSET).cast())
  }
  #[doc = "source-name: NumVisibleColumns"]
  pub unsafe fn set_num_visible_columns(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUM_VISIBLE_COLUMNS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: NumVisibleItems"]
  pub const NUM_VISIBLE_ITEMS_OFFSET: usize = 376;
  #[doc = "source-name: NumVisibleItems"]
  pub unsafe fn num_visible_items(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_VISIBLE_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: NumVisibleItems"]
  pub unsafe fn set_num_visible_items(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUM_VISIBLE_ITEMS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: NumVisibleRows"]
  pub const NUM_VISIBLE_ROWS_OFFSET: usize = 374;
  #[doc = "source-name: NumVisibleRows"]
  pub unsafe fn num_visible_rows(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_VISIBLE_ROWS_OFFSET).cast())
  }
  #[doc = "source-name: NumVisibleRows"]
  pub unsafe fn set_num_visible_rows(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUM_VISIBLE_ROWS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: PendingFirstVisibleItemIndex"]
  pub const PENDING_FIRST_VISIBLE_ITEM_INDEX_OFFSET: usize = 292;
  #[doc = "source-name: PendingFirstVisibleItemIndex"]
  pub unsafe fn pending_first_visible_item_index(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::PENDING_FIRST_VISIBLE_ITEM_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: PendingFirstVisibleItemIndex"]
  pub unsafe fn set_pending_first_visible_item_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PENDING_FIRST_VISIBLE_ITEM_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: RowStepX"]
  pub const ROW_STEP_X_OFFSET: usize = 362;
  #[doc = "source-name: RowStepX"]
  pub unsafe fn row_step_x(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROW_STEP_X_OFFSET).cast())
  }
  #[doc = "source-name: RowStepX"]
  pub unsafe fn set_row_step_x(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROW_STEP_X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: RowStepY"]
  pub const ROW_STEP_Y_OFFSET: usize = 364;
  #[doc = "source-name: RowStepY"]
  pub unsafe fn row_step_y(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROW_STEP_Y_OFFSET).cast())
  }
  #[doc = "source-name: RowStepY"]
  pub unsafe fn set_row_step_y(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROW_STEP_Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: ScrollBarComponent"]
  pub const SCROLL_BAR_COMPONENT_OFFSET: usize = 200;
  #[doc = "source-name: ScrollBarComponent"]
  pub unsafe fn scroll_bar_component(&self) -> *mut crate::native::component::gui::AtkComponentScrollBar {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCROLL_BAR_COMPONENT_OFFSET).cast())
  }
  #[doc = "source-name: ScrollBarComponent"]
  pub unsafe fn set_scroll_bar_component(&mut self, value: *mut crate::native::component::gui::AtkComponentScrollBar) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SCROLL_BAR_COMPONENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: ScrollMaxIndex"]
  pub const SCROLL_MAX_INDEX_OFFSET: usize = 304;
  #[doc = "source-name: ScrollMaxIndex"]
  pub unsafe fn scroll_max_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCROLL_MAX_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ScrollMaxIndex"]
  pub unsafe fn set_scroll_max_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCROLL_MAX_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: ScrollOffset"]
  pub const SCROLL_OFFSET_OFFSET: usize = 300;
  #[doc = "source-name: ScrollOffset"]
  pub unsafe fn scroll_offset(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCROLL_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: ScrollOffset"]
  pub unsafe fn set_scroll_offset(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCROLL_OFFSET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: SelectedItemIndex"]
  pub const SELECTED_ITEM_INDEX_OFFSET: usize = 308;
  #[doc = "source-name: SelectedItemIndex"]
  pub unsafe fn selected_item_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_ITEM_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedItemIndex"]
  pub unsafe fn set_selected_item_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_ITEM_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: TopFadeComponent"]
  pub const TOP_FADE_COMPONENT_OFFSET: usize = 224;
  #[doc = "source-name: TopFadeComponent"]
  pub unsafe fn top_fade_component(&self) -> *mut crate::native::component::gui::AtkComponentBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOP_FADE_COMPONENT_OFFSET).cast())
  }
  #[doc = "source-name: TopFadeComponent"]
  pub unsafe fn set_top_fade_component(&mut self, value: *mut crate::native::component::gui::AtkComponentBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TOP_FADE_COMPONENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk140ItemIndex"]
  pub const UNK140_ITEM_INDEX_OFFSET: usize = 320;
  #[doc = "source-name: Unk140ItemIndex"]
  pub unsafe fn unk140_item_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK140_ITEM_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: Unk140ItemIndex"]
  pub unsafe fn set_unk140_item_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK140_ITEM_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk144ItemIndex"]
  pub const UNK144_ITEM_INDEX_OFFSET: usize = 324;
  #[doc = "source-name: Unk144ItemIndex"]
  pub unsafe fn unk144_item_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK144_ITEM_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: Unk144ItemIndex"]
  pub unsafe fn set_unk144_item_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK144_ITEM_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk15C"]
  pub const UNK15C_OFFSET: usize = 348;
  #[doc = "source-name: Unk15C"]
  pub unsafe fn unk15c(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK15C_OFFSET).cast())
  }
  #[doc = "source-name: Unk15C"]
  pub unsafe fn set_unk15c(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK15C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk17A"]
  pub const UNK17A_OFFSET: usize = 378;
  #[doc = "source-name: Unk17A"]
  pub unsafe fn unk17a(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK17A_OFFSET).cast())
  }
  #[doc = "source-name: Unk17A"]
  pub unsafe fn set_unk17a(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK17A_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk17C"]
  pub const UNK17C_OFFSET: usize = 380;
  #[doc = "source-name: Unk17C"]
  pub unsafe fn unk17c(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK17C_OFFSET).cast())
  }
  #[doc = "source-name: Unk17C"]
  pub unsafe fn set_unk17c(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK17C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk17E"]
  pub const UNK17E_OFFSET: usize = 382;
  #[doc = "source-name: Unk17E"]
  pub unsafe fn unk17e(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK17E_OFFSET).cast())
  }
  #[doc = "source-name: Unk17E"]
  pub unsafe fn set_unk17e(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK17E_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk180"]
  pub const UNK180_OFFSET: usize = 384;
  #[doc = "source-name: Unk180"]
  pub unsafe fn unk180(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK180_OFFSET).cast())
  }
  #[doc = "source-name: Unk180"]
  pub unsafe fn set_unk180(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK180_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk18E"]
  pub const UNK18E_OFFSET: usize = 398;
  #[doc = "source-name: Unk18E"]
  pub unsafe fn unk18e(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK18E_OFFSET).cast())
  }
  #[doc = "source-name: Unk18E"]
  pub unsafe fn set_unk18e(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK18E_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk190InputId"]
  pub const UNK190_INPUT_ID_OFFSET: usize = 400;
  #[doc = "source-name: Unk190InputId"]
  pub unsafe fn unk190_input_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK190_INPUT_ID_OFFSET).cast())
  }
  #[doc = "source-name: Unk190InputId"]
  pub unsafe fn set_unk190_input_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK190_INPUT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk192"]
  pub const UNK192_OFFSET: usize = 402;
  #[doc = "source-name: Unk192"]
  pub unsafe fn unk192(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK192_OFFSET).cast())
  }
  #[doc = "source-name: Unk192"]
  pub unsafe fn set_unk192(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK192_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk198"]
  pub const UNK198_OFFSET: usize = 408;
  #[doc = "source-name: Unk198"]
  pub unsafe fn unk198(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK198_OFFSET).cast())
  }
  #[doc = "source-name: Unk198"]
  pub unsafe fn set_unk198(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK198_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk199"]
  pub const UNK199_OFFSET: usize = 409;
  #[doc = "source-name: Unk199"]
  pub unsafe fn unk199(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK199_OFFSET).cast())
  }
  #[doc = "source-name: Unk199"]
  pub unsafe fn set_unk199(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK199_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk19D"]
  pub const UNK19D_OFFSET: usize = 413;
  #[doc = "source-name: Unk19D"]
  pub unsafe fn unk19d(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK19D_OFFSET).cast())
  }
  #[doc = "source-name: Unk19D"]
  pub unsafe fn set_unk19d(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK19D_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk19F"]
  pub const UNK19F_OFFSET: usize = 415;
  #[doc = "source-name: Unk19F"]
  pub unsafe fn unk19f(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK19F_OFFSET).cast())
  }
  #[doc = "source-name: Unk19F"]
  pub unsafe fn set_unk19f(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK19F_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk1A2"]
  pub const UNK1A2_OFFSET: usize = 418;
  #[doc = "source-name: Unk1A2"]
  pub unsafe fn unk1a2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1A2_OFFSET).cast())
  }
  #[doc = "source-name: Unk1A2"]
  pub unsafe fn set_unk1a2(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1A2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk1A3"]
  pub const UNK1A3_OFFSET: usize = 419;
  #[doc = "source-name: Unk1A3"]
  pub unsafe fn unk1a3(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1A3_OFFSET).cast())
  }
  #[doc = "source-name: Unk1A3"]
  pub unsafe fn set_unk1a3(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1A3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk1A4"]
  pub const UNK1A4_OFFSET: usize = 420;
  #[doc = "source-name: Unk1A4"]
  pub unsafe fn unk1a4(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1A4_OFFSET).cast())
  }
  #[doc = "source-name: Unk1A4"]
  pub unsafe fn set_unk1a4(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1A4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk1A5"]
  pub const UNK1A5_OFFSET: usize = 421;
  #[doc = "source-name: Unk1A5"]
  pub unsafe fn unk1a5(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1A5_OFFSET).cast())
  }
  #[doc = "source-name: Unk1A5"]
  pub unsafe fn set_unk1a5(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1A5_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk1A6"]
  pub const UNK1A6_OFFSET: usize = 422;
  #[doc = "source-name: Unk1A6"]
  pub unsafe fn unk1a6(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1A6_OFFSET).cast())
  }
  #[doc = "source-name: Unk1A6"]
  pub unsafe fn set_unk1a6(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1A6_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk1A7"]
  pub const UNK1A7_OFFSET: usize = 423;
  #[doc = "source-name: Unk1A7"]
  pub unsafe fn unk1a7(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1A7_OFFSET).cast())
  }
  #[doc = "source-name: Unk1A7"]
  pub unsafe fn set_unk1a7(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1A7_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk1A9"]
  pub const UNK1A9_OFFSET: usize = 425;
  #[doc = "source-name: Unk1A9"]
  pub unsafe fn unk1a9(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1A9_OFFSET).cast())
  }
  #[doc = "source-name: Unk1A9"]
  pub unsafe fn set_unk1a9(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1A9_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk1AA"]
  pub const UNK1AA_OFFSET: usize = 426;
  #[doc = "source-name: Unk1AA"]
  pub unsafe fn unk1aa(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1AA_OFFSET).cast())
  }
  #[doc = "source-name: Unk1AA"]
  pub unsafe fn set_unk1aa(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1AA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk1AB"]
  pub const UNK1AB_OFFSET: usize = 427;
  #[doc = "source-name: Unk1AB"]
  pub unsafe fn unk1ab(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1AB_OFFSET).cast())
  }
  #[doc = "source-name: Unk1AB"]
  pub unsafe fn set_unk1ab(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1AB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk1AC"]
  pub const UNK1AC_OFFSET: usize = 428;
  #[doc = "source-name: Unk1AC"]
  pub unsafe fn unk1ac(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1AC_OFFSET).cast())
  }
  #[doc = "source-name: Unk1AC"]
  pub unsafe fn set_unk1ac(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1AC_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Unk1AD"]
  pub const UNK1AD_OFFSET: usize = 429;
  #[doc = "source-name: Unk1AD"]
  pub unsafe fn unk1ad(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1AD_OFFSET).cast())
  }
  #[doc = "source-name: Unk1AD"]
  pub unsafe fn set_unk1ad(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1AD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_component_list_members::AtkComponentListVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_list_members::AtkComponentListVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: VisibleRowCount"]
  pub const VISIBLE_ROW_COUNT_OFFSET: usize = 360;
  #[doc = "source-name: VisibleRowCount"]
  pub unsafe fn visible_row_count(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VISIBLE_ROW_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: VisibleRowCount"]
  pub unsafe fn set_visible_row_count(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VISIBLE_ROW_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
  #[doc = "source-name: Wrap"]
  pub const WRAP_OFFSET: usize = 397;
  #[doc = "source-name: Wrap"]
  pub unsafe fn wrap(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WRAP_OFFSET).cast())
  }
  #[doc = "source-name: Wrap"]
  pub unsafe fn set_wrap(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WRAP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentList {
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
impl AtkComponentList {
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
impl AtkComponentList {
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
impl AtkComponentList {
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
impl AtkComponentList {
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
impl AtkComponentList {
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
impl AtkComponentList {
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
impl AtkComponentList {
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
impl crate::native::component::gui::AtkComponentList {
  /// source-name: CancelDragDrop
  /// Generated native callable for CancelDragDrop.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn cancel_drag_drop_9b500120bf<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9b500120bf72>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentList {
  /// source-name: CenterScrollOnItem
  /// Generated native callable for CenterScrollOnItem.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn center_scroll_on_item_8a17a47452<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8a17a4745284>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentList {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_0e3b9e30e3<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0e3b9e30e31a>(__andromeda_receiver as u64)?;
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
impl crate::native::component::gui::AtkComponentList {
  /// source-name: DeselectItem
  /// Generated native callable for DeselectItem.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn deselect_item_e606c18d24<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e606c18d2437>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentList {
  /// source-name: GetItemCount
  /// Generated native callable for GetItemCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_item_count_c93565512b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c93565512b55>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentList {
  /// source-name: GetItemDisabledState
  /// Generated native callable for GetItemDisabledState.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_item_disabled_state_220b4cb802<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_220b4cb80298>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentList {
  /// source-name: GetItemHighlightedState
  /// Generated native callable for GetItemHighlightedState.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_item_highlighted_state_38600da9b1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_38600da9b16a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentList {
  /// source-name: GetItemRenderer
  /// Generated native callable for GetItemRenderer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_item_renderer_46f5a5ae12<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32
  ) -> Result<*mut crate::native::component::gui::AtkComponentListItemRenderer, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_46f5a5ae1289>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> *mut crate::native::component::gui::AtkComponentListItemRenderer = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentList {
  /// source-name: GetSelectedItemAtkResNode
  /// Generated native callable for GetSelectedItemAtkResNode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_selected_item_atk_res_node_849a4d7566<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_849a4d7566db>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::component::gui::AtkResNode =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentList {
  /// source-name: HandleButtonPress
  /// Generated native callable for HandleButtonPress.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_button_press_ae1bed0c6c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    atk_event: *mut crate::native::component::gui::AtkEvent,
    data: *mut crate::native::component::gui::atk_event_data_members::AtkInputData,
    item_index: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ae1bed0c6c04>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkEvent,
        *mut crate::native::component::gui::atk_event_data_members::AtkInputData,
        i32
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, atk_event, data, item_index) });
    }
  }
}