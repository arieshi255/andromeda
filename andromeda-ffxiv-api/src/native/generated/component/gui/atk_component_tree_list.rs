// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentTreeList {
  pub __storage: [u8; 560]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList"]
  pub const ATK_COMPONENT_LIST_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentList"]
  pub unsafe fn atk_component_list(&self) -> crate::native::component::gui::AtkComponentList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_COMPONENT_LIST_OFFSET).cast())
  }
  #[doc = "source-name: AtkComponentList"]
  pub unsafe fn set_atk_component_list(&mut self, value: crate::native::component::gui::AtkComponentList) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_COMPONENT_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: ItemCount"]
  pub const ITEM_COUNT_OFFSET: usize = 492;
  #[doc = "source-name: ItemCount"]
  pub unsafe fn item_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ItemCount"]
  pub unsafe fn set_item_count(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEM_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: Items"]
  pub const ITEMS_OFFSET: usize = 432;
  #[doc = "source-name: Items"]
  pub unsafe fn items(&self) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponenttreelistitem{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: Items"]
  pub unsafe fn set_items(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponenttreelistitem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: LayoutRefreshPending"]
  pub const LAYOUT_REFRESH_PENDING_OFFSET: usize = 548;
  #[doc = "source-name: LayoutRefreshPending"]
  pub unsafe fn layout_refresh_pending(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAYOUT_REFRESH_PENDING_OFFSET).cast())
  }
  #[doc = "source-name: LayoutRefreshPending"]
  pub unsafe fn set_layout_refresh_pending(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LAYOUT_REFRESH_PENDING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: MaxScrollPosition"]
  pub const MAX_SCROLL_POSITION_OFFSET: usize = 488;
  #[doc = "source-name: MaxScrollPosition"]
  pub unsafe fn max_scroll_position(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_SCROLL_POSITION_OFFSET).cast())
  }
  #[doc = "source-name: MaxScrollPosition"]
  pub unsafe fn set_max_scroll_position(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAX_SCROLL_POSITION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_component_tree_list_members::AtkComponentTreeListVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_tree_list_members::AtkComponentTreeListVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: VisibleItemCount"]
  pub const VISIBLE_ITEM_COUNT_OFFSET: usize = 496;
  #[doc = "source-name: VisibleItemCount"]
  pub unsafe fn visible_item_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VISIBLE_ITEM_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: VisibleItemCount"]
  pub unsafe fn set_visible_item_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VISIBLE_ITEM_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: VisibleItemHeight"]
  pub const VISIBLE_ITEM_HEIGHT_OFFSET: usize = 484;
  #[doc = "source-name: VisibleItemHeight"]
  pub unsafe fn visible_item_height(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VISIBLE_ITEM_HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: VisibleItemHeight"]
  pub unsafe fn set_visible_item_height(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VISIBLE_ITEM_HEIGHT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.AllocatedItemRendererListLength"]
  pub const BASE_ATK_COMPONENT_LIST_ALLOCATED_ITEM_RENDERER_LIST_LENGTH_OFFSET: usize = 248;
  #[doc = "source-name: AtkComponentList.AllocatedItemRendererListLength"]
  pub unsafe fn base_atk_component_list_allocated_item_renderer_list_length_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_ALLOCATED_ITEM_RENDERER_LIST_LENGTH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.AtkComponentBase"]
  pub const BASE_ATK_COMPONENT_LIST_ATK_COMPONENT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentList.AtkComponentBase"]
  pub unsafe fn base_atk_component_list_atk_component_base_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkComponentBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_ATK_COMPONENT_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.AtkResNode"]
  pub const BASE_ATK_COMPONENT_LIST_ATK_RES_NODE_OFFSET: usize = 160;
  #[doc = "source-name: AtkComponentList.AtkResNode"]
  pub unsafe fn base_atk_component_list_atk_res_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_ATK_RES_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.BaseScrollOffset"]
  pub const BASE_ATK_COMPONENT_LIST_BASE_SCROLL_OFFSET_OFFSET: usize = 394;
  #[doc = "source-name: AtkComponentList.BaseScrollOffset"]
  pub unsafe fn base_atk_component_list_base_scroll_offset_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_BASE_SCROLL_OFFSET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.BottomFadeComponent"]
  pub const BASE_ATK_COMPONENT_LIST_BOTTOM_FADE_COMPONENT_OFFSET: usize = 216;
  #[doc = "source-name: AtkComponentList.BottomFadeComponent"]
  pub unsafe fn base_atk_component_list_bottom_fade_component_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_BOTTOM_FADE_COMPONENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.CallBackInterface"]
  pub const BASE_ATK_COMPONENT_LIST_CALL_BACK_INTERFACE_OFFSET: usize = 232;
  #[doc = "source-name: AtkComponentList.CallBackInterface"]
  pub unsafe fn base_atk_component_list_call_back_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::ListComponentCallBackInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_CALL_BACK_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.CategoryItemRendererList"]
  pub const BASE_ATK_COMPONENT_LIST_CATEGORY_ITEM_RENDERER_LIST_OFFSET: usize = 256;
  #[doc = "source-name: AtkComponentList.CategoryItemRendererList"]
  pub unsafe fn base_atk_component_list_category_item_renderer_list_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_component_list_members::CategoryItem {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_CATEGORY_ITEM_RENDERER_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.CollisionNode"]
  pub const BASE_ATK_COMPONENT_LIST_COLLISION_NODE_OFFSET: usize = 208;
  #[doc = "source-name: AtkComponentList.CollisionNode"]
  pub unsafe fn base_atk_component_list_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.ColumnCount"]
  pub const BASE_ATK_COMPONENT_LIST_COLUMN_COUNT_OFFSET: usize = 366;
  #[doc = "source-name: AtkComponentList.ColumnCount"]
  pub unsafe fn base_atk_component_list_column_count_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_COLUMN_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.ColumnStepX"]
  pub const BASE_ATK_COMPONENT_LIST_COLUMN_STEP_X_OFFSET: usize = 368;
  #[doc = "source-name: AtkComponentList.ColumnStepX"]
  pub unsafe fn base_atk_component_list_column_step_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_COLUMN_STEP_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.ColumnStepY"]
  pub const BASE_ATK_COMPONENT_LIST_COLUMN_STEP_Y_OFFSET: usize = 370;
  #[doc = "source-name: AtkComponentList.ColumnStepY"]
  pub unsafe fn base_atk_component_list_column_step_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_COLUMN_STEP_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.ComponentFlags"]
  pub const BASE_ATK_COMPONENT_LIST_COMPONENT_FLAGS_OFFSET: usize = 152;
  #[doc = "source-name: AtkComponentList.ComponentFlags"]
  pub unsafe fn base_atk_component_list_component_flags_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_COMPONENT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.CursorNavigationInfo"]
  pub const BASE_ATK_COMPONENT_LIST_CURSOR_NAVIGATION_INFO_OFFSET: usize = 180;
  #[doc = "source-name: AtkComponentList.CursorNavigationInfo"]
  pub unsafe fn base_atk_component_list_cursor_navigation_info_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkCursorNavigationInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_CURSOR_NAVIGATION_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.DragDropInterface"]
  pub const BASE_ATK_COMPONENT_LIST_DRAG_DROP_INTERFACE_OFFSET: usize = 264;
  #[doc = "source-name: AtkComponentList.DragDropInterface"]
  pub unsafe fn base_atk_component_list_drag_drop_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkDragDropInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_DRAG_DROP_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.DragDropItemIndex"]
  pub const BASE_ATK_COMPONENT_LIST_DRAG_DROP_ITEM_INDEX_OFFSET: usize = 328;
  #[doc = "source-name: AtkComponentList.DragDropItemIndex"]
  pub unsafe fn base_atk_component_list_drag_drop_item_index_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_DRAG_DROP_ITEM_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.DragDropType"]
  pub const BASE_ATK_COMPONENT_LIST_DRAG_DROP_TYPE_OFFSET: usize = 356;
  #[doc = "source-name: AtkComponentList.DragDropType"]
  pub unsafe fn base_atk_component_list_drag_drop_type_ptr(
    &self
  ) -> *const crate::native::component::gui::DragDropType {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_DRAG_DROP_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.DraggingListItemRenderer"]
  pub const BASE_ATK_COMPONENT_LIST_DRAGGING_LIST_ITEM_RENDERER_OFFSET: usize = 272;
  #[doc = "source-name: AtkComponentList.DraggingListItemRenderer"]
  pub unsafe fn base_atk_component_list_dragging_list_item_renderer_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentListItemRenderer {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_DRAGGING_LIST_ITEM_RENDERER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.FirstAtkComponentListItemRenderer"]
  pub const BASE_ATK_COMPONENT_LIST_FIRST_ATK_COMPONENT_LIST_ITEM_RENDERER_OFFSET: usize = 192;
  #[doc = "source-name: AtkComponentList.FirstAtkComponentListItemRenderer"]
  pub unsafe fn base_atk_component_list_first_atk_component_list_item_renderer_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentListItemRenderer {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_FIRST_ATK_COMPONENT_LIST_ITEM_RENDERER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.FirstVisibleItemIndex"]
  pub const BASE_ATK_COMPONENT_LIST_FIRST_VISIBLE_ITEM_INDEX_OFFSET: usize = 296;
  #[doc = "source-name: AtkComponentList.FirstVisibleItemIndex"]
  pub unsafe fn base_atk_component_list_first_visible_item_index_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_FIRST_VISIBLE_ITEM_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.HeldItemIndex"]
  pub const BASE_ATK_COMPONENT_LIST_HELD_ITEM_INDEX_OFFSET: usize = 312;
  #[doc = "source-name: AtkComponentList.HeldItemIndex"]
  pub unsafe fn base_atk_component_list_held_item_index_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_HELD_ITEM_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.HoveredItemCollisionNode"]
  pub const BASE_ATK_COMPONENT_LIST_HOVERED_ITEM_COLLISION_NODE_OFFSET: usize = 336;
  #[doc = "source-name: AtkComponentList.HoveredItemCollisionNode"]
  pub unsafe fn base_atk_component_list_hovered_item_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_HOVERED_ITEM_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.HoveredItemIndex"]
  pub const BASE_ATK_COMPONENT_LIST_HOVERED_ITEM_INDEX_OFFSET: usize = 316;
  #[doc = "source-name: AtkComponentList.HoveredItemIndex"]
  pub unsafe fn base_atk_component_list_hovered_item_index_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_HOVERED_ITEM_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.HoveredItemIndex2"]
  pub const BASE_ATK_COMPONENT_LIST_HOVERED_ITEM_INDEX2_OFFSET: usize = 344;
  #[doc = "source-name: AtkComponentList.HoveredItemIndex2"]
  pub unsafe fn base_atk_component_list_hovered_item_index2_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_HOVERED_ITEM_INDEX2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.HoveredItemIndex3"]
  pub const BASE_ATK_COMPONENT_LIST_HOVERED_ITEM_INDEX3_OFFSET: usize = 352;
  #[doc = "source-name: AtkComponentList.HoveredItemIndex3"]
  pub unsafe fn base_atk_component_list_hovered_item_index3_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_HOVERED_ITEM_INDEX3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.IsAutoResizeHeightEnabled"]
  pub const BASE_ATK_COMPONENT_LIST_IS_AUTO_RESIZE_HEIGHT_ENABLED_OFFSET: usize = 410;
  #[doc = "source-name: AtkComponentList.IsAutoResizeHeightEnabled"]
  pub unsafe fn base_atk_component_list_is_auto_resize_height_enabled_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_IS_AUTO_RESIZE_HEIGHT_ENABLED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.IsCursorNavigationCrossList"]
  pub const BASE_ATK_COMPONENT_LIST_IS_CURSOR_NAVIGATION_CROSS_LIST_OFFSET: usize = 424;
  #[doc = "source-name: AtkComponentList.IsCursorNavigationCrossList"]
  pub unsafe fn base_atk_component_list_is_cursor_navigation_cross_list_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_IS_CURSOR_NAVIGATION_CROSS_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.IsDroppingDisabled"]
  pub const BASE_ATK_COMPONENT_LIST_IS_DROPPING_DISABLED_OFFSET: usize = 406;
  #[doc = "source-name: AtkComponentList.IsDroppingDisabled"]
  pub unsafe fn base_atk_component_list_is_dropping_disabled_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_IS_DROPPING_DISABLED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.IsInputMenuOptionEnabled"]
  pub const BASE_ATK_COMPONENT_LIST_IS_INPUT_MENU_OPTION_ENABLED_OFFSET: usize = 417;
  #[doc = "source-name: AtkComponentList.IsInputMenuOptionEnabled"]
  pub unsafe fn base_atk_component_list_is_input_menu_option_enabled_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_IS_INPUT_MENU_OPTION_ENABLED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.IsInputTopBottomEnabled"]
  pub const BASE_ATK_COMPONENT_LIST_IS_INPUT_TOP_BOTTOM_ENABLED_OFFSET: usize = 416;
  #[doc = "source-name: AtkComponentList.IsInputTopBottomEnabled"]
  pub unsafe fn base_atk_component_list_is_input_top_bottom_enabled_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_IS_INPUT_TOP_BOTTOM_ENABLED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.IsItemClickEnabled"]
  pub const BASE_ATK_COMPONENT_LIST_IS_ITEM_CLICK_ENABLED_OFFSET: usize = 414;
  #[doc = "source-name: AtkComponentList.IsItemClickEnabled"]
  pub unsafe fn base_atk_component_list_is_item_click_enabled_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_IS_ITEM_CLICK_ENABLED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.IsItemInteractionEnabled"]
  pub const BASE_ATK_COMPONENT_LIST_IS_ITEM_INTERACTION_ENABLED_OFFSET: usize = 407;
  #[doc = "source-name: AtkComponentList.IsItemInteractionEnabled"]
  pub unsafe fn base_atk_component_list_is_item_interaction_enabled_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_IS_ITEM_INTERACTION_ENABLED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.IsScrollBarEnabled"]
  pub const BASE_ATK_COMPONENT_LIST_IS_SCROLL_BAR_ENABLED_OFFSET: usize = 403;
  #[doc = "source-name: AtkComponentList.IsScrollBarEnabled"]
  pub unsafe fn base_atk_component_list_is_scroll_bar_enabled_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_IS_SCROLL_BAR_ENABLED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.IsScrollBarVisible"]
  pub const BASE_ATK_COMPONENT_LIST_IS_SCROLL_BAR_VISIBLE_OFFSET: usize = 405;
  #[doc = "source-name: AtkComponentList.IsScrollBarVisible"]
  pub unsafe fn base_atk_component_list_is_scroll_bar_visible_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_IS_SCROLL_BAR_VISIBLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.IsScrollRefreshPending"]
  pub const BASE_ATK_COMPONENT_LIST_IS_SCROLL_REFRESH_PENDING_OFFSET: usize = 412;
  #[doc = "source-name: AtkComponentList.IsScrollRefreshPending"]
  pub unsafe fn base_atk_component_list_is_scroll_refresh_pending_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_IS_SCROLL_REFRESH_PENDING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.IsScrollSnappingEnabled"]
  pub const BASE_ATK_COMPONENT_LIST_IS_SCROLL_SNAPPING_ENABLED_OFFSET: usize = 404;
  #[doc = "source-name: AtkComponentList.IsScrollSnappingEnabled"]
  pub unsafe fn base_atk_component_list_is_scroll_snapping_enabled_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_IS_SCROLL_SNAPPING_ENABLED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.IsUpdatePending"]
  pub const BASE_ATK_COMPONENT_LIST_IS_UPDATE_PENDING_OFFSET: usize = 411;
  #[doc = "source-name: AtkComponentList.IsUpdatePending"]
  pub unsafe fn base_atk_component_list_is_update_pending_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_IS_UPDATE_PENDING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.IsVerticalScroll"]
  pub const BASE_ATK_COMPONENT_LIST_IS_VERTICAL_SCROLL_OFFSET: usize = 401;
  #[doc = "source-name: AtkComponentList.IsVerticalScroll"]
  pub unsafe fn base_atk_component_list_is_vertical_scroll_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_IS_VERTICAL_SCROLL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.ItemHeight"]
  pub const BASE_ATK_COMPONENT_LIST_ITEM_HEIGHT_OFFSET: usize = 392;
  #[doc = "source-name: AtkComponentList.ItemHeight"]
  pub unsafe fn base_atk_component_list_item_height_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_ITEM_HEIGHT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.ItemLabels"]
  pub const BASE_ATK_COMPONENT_LIST_ITEM_LABELS_OFFSET: usize = 280;
  #[doc = "source-name: AtkComponentList.ItemLabels"]
  pub unsafe fn base_atk_component_list_item_labels_ptr(&self) -> *const *mut *const core::ffi::c_char {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_ITEM_LABELS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.ItemRendererList"]
  pub const BASE_ATK_COMPONENT_LIST_ITEM_RENDERER_LIST_OFFSET: usize = 240;
  #[doc = "source-name: AtkComponentList.ItemRendererList"]
  pub unsafe fn base_atk_component_list_item_renderer_list_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_component_list_members::ListItem {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_ITEM_RENDERER_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.ItemWidth"]
  pub const BASE_ATK_COMPONENT_LIST_ITEM_WIDTH_OFFSET: usize = 390;
  #[doc = "source-name: AtkComponentList.ItemWidth"]
  pub unsafe fn base_atk_component_list_item_width_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_ITEM_WIDTH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.ListHeight"]
  pub const BASE_ATK_COMPONENT_LIST_LIST_HEIGHT_OFFSET: usize = 388;
  #[doc = "source-name: AtkComponentList.ListHeight"]
  pub unsafe fn base_atk_component_list_list_height_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_LIST_HEIGHT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.ListLength"]
  pub const BASE_ATK_COMPONENT_LIST_LIST_LENGTH_OFFSET: usize = 288;
  #[doc = "source-name: AtkComponentList.ListLength"]
  pub unsafe fn base_atk_component_list_list_length_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_LIST_LENGTH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.ListWidth"]
  pub const BASE_ATK_COMPONENT_LIST_LIST_WIDTH_OFFSET: usize = 386;
  #[doc = "source-name: AtkComponentList.ListWidth"]
  pub unsafe fn base_atk_component_list_list_width_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_LIST_WIDTH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.MoveInputId"]
  pub const BASE_ATK_COMPONENT_LIST_MOVE_INPUT_ID_OFFSET: usize = 399;
  #[doc = "source-name: AtkComponentList.MoveInputId"]
  pub unsafe fn base_atk_component_list_move_input_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_MOVE_INPUT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.NumCategoryRenderers"]
  pub const BASE_ATK_COMPONENT_LIST_NUM_CATEGORY_RENDERERS_OFFSET: usize = 396;
  #[doc = "source-name: AtkComponentList.NumCategoryRenderers"]
  pub unsafe fn base_atk_component_list_num_category_renderers_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_NUM_CATEGORY_RENDERERS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.NumVisibleColumns"]
  pub const BASE_ATK_COMPONENT_LIST_NUM_VISIBLE_COLUMNS_OFFSET: usize = 372;
  #[doc = "source-name: AtkComponentList.NumVisibleColumns"]
  pub unsafe fn base_atk_component_list_num_visible_columns_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_NUM_VISIBLE_COLUMNS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.NumVisibleItems"]
  pub const BASE_ATK_COMPONENT_LIST_NUM_VISIBLE_ITEMS_OFFSET: usize = 376;
  #[doc = "source-name: AtkComponentList.NumVisibleItems"]
  pub unsafe fn base_atk_component_list_num_visible_items_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_NUM_VISIBLE_ITEMS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.NumVisibleRows"]
  pub const BASE_ATK_COMPONENT_LIST_NUM_VISIBLE_ROWS_OFFSET: usize = 374;
  #[doc = "source-name: AtkComponentList.NumVisibleRows"]
  pub unsafe fn base_atk_component_list_num_visible_rows_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_NUM_VISIBLE_ROWS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.OwnerNode"]
  pub const BASE_ATK_COMPONENT_LIST_OWNER_NODE_OFFSET: usize = 168;
  #[doc = "source-name: AtkComponentList.OwnerNode"]
  pub unsafe fn base_atk_component_list_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.PendingFirstVisibleItemIndex"]
  pub const BASE_ATK_COMPONENT_LIST_PENDING_FIRST_VISIBLE_ITEM_INDEX_OFFSET: usize = 292;
  #[doc = "source-name: AtkComponentList.PendingFirstVisibleItemIndex"]
  pub unsafe fn base_atk_component_list_pending_first_visible_item_index_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_PENDING_FIRST_VISIBLE_ITEM_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.RowStepX"]
  pub const BASE_ATK_COMPONENT_LIST_ROW_STEP_X_OFFSET: usize = 362;
  #[doc = "source-name: AtkComponentList.RowStepX"]
  pub unsafe fn base_atk_component_list_row_step_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_ROW_STEP_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.RowStepY"]
  pub const BASE_ATK_COMPONENT_LIST_ROW_STEP_Y_OFFSET: usize = 364;
  #[doc = "source-name: AtkComponentList.RowStepY"]
  pub unsafe fn base_atk_component_list_row_step_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_ROW_STEP_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.ScrollBarComponent"]
  pub const BASE_ATK_COMPONENT_LIST_SCROLL_BAR_COMPONENT_OFFSET: usize = 200;
  #[doc = "source-name: AtkComponentList.ScrollBarComponent"]
  pub unsafe fn base_atk_component_list_scroll_bar_component_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentScrollBar {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_SCROLL_BAR_COMPONENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.ScrollMaxIndex"]
  pub const BASE_ATK_COMPONENT_LIST_SCROLL_MAX_INDEX_OFFSET: usize = 304;
  #[doc = "source-name: AtkComponentList.ScrollMaxIndex"]
  pub unsafe fn base_atk_component_list_scroll_max_index_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_SCROLL_MAX_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.ScrollOffset"]
  pub const BASE_ATK_COMPONENT_LIST_SCROLL_OFFSET_OFFSET: usize = 300;
  #[doc = "source-name: AtkComponentList.ScrollOffset"]
  pub unsafe fn base_atk_component_list_scroll_offset_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_SCROLL_OFFSET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.SelectedItemIndex"]
  pub const BASE_ATK_COMPONENT_LIST_SELECTED_ITEM_INDEX_OFFSET: usize = 308;
  #[doc = "source-name: AtkComponentList.SelectedItemIndex"]
  pub unsafe fn base_atk_component_list_selected_item_index_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_SELECTED_ITEM_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.SoundEffectId"]
  pub const BASE_ATK_COMPONENT_LIST_SOUND_EFFECT_ID_OFFSET: usize = 176;
  #[doc = "source-name: AtkComponentList.SoundEffectId"]
  pub unsafe fn base_atk_component_list_sound_effect_id_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.TopFadeComponent"]
  pub const BASE_ATK_COMPONENT_LIST_TOP_FADE_COMPONENT_OFFSET: usize = 224;
  #[doc = "source-name: AtkComponentList.TopFadeComponent"]
  pub unsafe fn base_atk_component_list_top_fade_component_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_TOP_FADE_COMPONENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.UldManager"]
  pub const BASE_ATK_COMPONENT_LIST_ULD_MANAGER_OFFSET: usize = 8;
  #[doc = "source-name: AtkComponentList.UldManager"]
  pub unsafe fn base_atk_component_list_uld_manager_ptr(&self) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk140ItemIndex"]
  pub const BASE_ATK_COMPONENT_LIST_UNK140_ITEM_INDEX_OFFSET: usize = 320;
  #[doc = "source-name: AtkComponentList.Unk140ItemIndex"]
  pub unsafe fn base_atk_component_list_unk140_item_index_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK140_ITEM_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk144ItemIndex"]
  pub const BASE_ATK_COMPONENT_LIST_UNK144_ITEM_INDEX_OFFSET: usize = 324;
  #[doc = "source-name: AtkComponentList.Unk144ItemIndex"]
  pub unsafe fn base_atk_component_list_unk144_item_index_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK144_ITEM_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk15C"]
  pub const BASE_ATK_COMPONENT_LIST_UNK15C_OFFSET: usize = 348;
  #[doc = "source-name: AtkComponentList.Unk15C"]
  pub unsafe fn base_atk_component_list_unk15c_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK15C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk17A"]
  pub const BASE_ATK_COMPONENT_LIST_UNK17A_OFFSET: usize = 378;
  #[doc = "source-name: AtkComponentList.Unk17A"]
  pub unsafe fn base_atk_component_list_unk17a_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK17A_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk17C"]
  pub const BASE_ATK_COMPONENT_LIST_UNK17C_OFFSET: usize = 380;
  #[doc = "source-name: AtkComponentList.Unk17C"]
  pub unsafe fn base_atk_component_list_unk17c_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK17C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk17E"]
  pub const BASE_ATK_COMPONENT_LIST_UNK17E_OFFSET: usize = 382;
  #[doc = "source-name: AtkComponentList.Unk17E"]
  pub unsafe fn base_atk_component_list_unk17e_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK17E_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk180"]
  pub const BASE_ATK_COMPONENT_LIST_UNK180_OFFSET: usize = 384;
  #[doc = "source-name: AtkComponentList.Unk180"]
  pub unsafe fn base_atk_component_list_unk180_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK180_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk18E"]
  pub const BASE_ATK_COMPONENT_LIST_UNK18E_OFFSET: usize = 398;
  #[doc = "source-name: AtkComponentList.Unk18E"]
  pub unsafe fn base_atk_component_list_unk18e_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK18E_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk190InputId"]
  pub const BASE_ATK_COMPONENT_LIST_UNK190_INPUT_ID_OFFSET: usize = 400;
  #[doc = "source-name: AtkComponentList.Unk190InputId"]
  pub unsafe fn base_atk_component_list_unk190_input_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK190_INPUT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk192"]
  pub const BASE_ATK_COMPONENT_LIST_UNK192_OFFSET: usize = 402;
  #[doc = "source-name: AtkComponentList.Unk192"]
  pub unsafe fn base_atk_component_list_unk192_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK192_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk198"]
  pub const BASE_ATK_COMPONENT_LIST_UNK198_OFFSET: usize = 408;
  #[doc = "source-name: AtkComponentList.Unk198"]
  pub unsafe fn base_atk_component_list_unk198_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK198_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk199"]
  pub const BASE_ATK_COMPONENT_LIST_UNK199_OFFSET: usize = 409;
  #[doc = "source-name: AtkComponentList.Unk199"]
  pub unsafe fn base_atk_component_list_unk199_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK199_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk19D"]
  pub const BASE_ATK_COMPONENT_LIST_UNK19D_OFFSET: usize = 413;
  #[doc = "source-name: AtkComponentList.Unk19D"]
  pub unsafe fn base_atk_component_list_unk19d_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK19D_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk19F"]
  pub const BASE_ATK_COMPONENT_LIST_UNK19F_OFFSET: usize = 415;
  #[doc = "source-name: AtkComponentList.Unk19F"]
  pub unsafe fn base_atk_component_list_unk19f_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK19F_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk1A2"]
  pub const BASE_ATK_COMPONENT_LIST_UNK1A2_OFFSET: usize = 418;
  #[doc = "source-name: AtkComponentList.Unk1A2"]
  pub unsafe fn base_atk_component_list_unk1a2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK1A2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk1A3"]
  pub const BASE_ATK_COMPONENT_LIST_UNK1A3_OFFSET: usize = 419;
  #[doc = "source-name: AtkComponentList.Unk1A3"]
  pub unsafe fn base_atk_component_list_unk1a3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK1A3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk1A4"]
  pub const BASE_ATK_COMPONENT_LIST_UNK1A4_OFFSET: usize = 420;
  #[doc = "source-name: AtkComponentList.Unk1A4"]
  pub unsafe fn base_atk_component_list_unk1a4_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK1A4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk1A5"]
  pub const BASE_ATK_COMPONENT_LIST_UNK1A5_OFFSET: usize = 421;
  #[doc = "source-name: AtkComponentList.Unk1A5"]
  pub unsafe fn base_atk_component_list_unk1a5_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK1A5_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk1A6"]
  pub const BASE_ATK_COMPONENT_LIST_UNK1A6_OFFSET: usize = 422;
  #[doc = "source-name: AtkComponentList.Unk1A6"]
  pub unsafe fn base_atk_component_list_unk1a6_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK1A6_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk1A7"]
  pub const BASE_ATK_COMPONENT_LIST_UNK1A7_OFFSET: usize = 423;
  #[doc = "source-name: AtkComponentList.Unk1A7"]
  pub unsafe fn base_atk_component_list_unk1a7_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK1A7_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk1A9"]
  pub const BASE_ATK_COMPONENT_LIST_UNK1A9_OFFSET: usize = 425;
  #[doc = "source-name: AtkComponentList.Unk1A9"]
  pub unsafe fn base_atk_component_list_unk1a9_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK1A9_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk1AA"]
  pub const BASE_ATK_COMPONENT_LIST_UNK1AA_OFFSET: usize = 426;
  #[doc = "source-name: AtkComponentList.Unk1AA"]
  pub unsafe fn base_atk_component_list_unk1aa_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK1AA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk1AB"]
  pub const BASE_ATK_COMPONENT_LIST_UNK1AB_OFFSET: usize = 427;
  #[doc = "source-name: AtkComponentList.Unk1AB"]
  pub unsafe fn base_atk_component_list_unk1ab_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK1AB_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk1AC"]
  pub const BASE_ATK_COMPONENT_LIST_UNK1AC_OFFSET: usize = 428;
  #[doc = "source-name: AtkComponentList.Unk1AC"]
  pub unsafe fn base_atk_component_list_unk1ac_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK1AC_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Unk1AD"]
  pub const BASE_ATK_COMPONENT_LIST_UNK1AD_OFFSET: usize = 429;
  #[doc = "source-name: AtkComponentList.Unk1AD"]
  pub unsafe fn base_atk_component_list_unk1ad_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_UNK1AD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.VirtualTable"]
  pub const BASE_ATK_COMPONENT_LIST_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentList.VirtualTable"]
  pub unsafe fn base_atk_component_list_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_component_list_members::AtkComponentListVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.VisibleRowCount"]
  pub const BASE_ATK_COMPONENT_LIST_VISIBLE_ROW_COUNT_OFFSET: usize = 360;
  #[doc = "source-name: AtkComponentList.VisibleRowCount"]
  pub unsafe fn base_atk_component_list_visible_row_count_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_VISIBLE_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeList {
  #[doc = "source-name: AtkComponentList.Wrap"]
  pub const BASE_ATK_COMPONENT_LIST_WRAP_OFFSET: usize = 397;
  #[doc = "source-name: AtkComponentList.Wrap"]
  pub unsafe fn base_atk_component_list_wrap_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_LIST_WRAP_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentTreeListItem {
  #[doc = "source-name: UIntValues"]
  pub u_int_values: crate::native::std::StdVector__uint,
  #[doc = "source-name: StringValues"]
  pub string_values: crate::native::std::StdVector__interopgenerator_runtime_cstringpointer,
  #[doc = "source-name: Renderer"]
  pub renderer: *mut crate::native::component::gui::AtkComponentListItemRenderer,
  #[doc = "source-name: Unk38"]
  pub unk38: *mut core::ffi::c_void,
  #[doc = "source-name: Height"]
  pub height: u16,
  #[doc = "source-name: State"]
  pub state: crate::native::component::gui::TreeListItemState,
  #[doc = "source-name: Type"]
  pub type_: crate::native::component::gui::TreeListItemType,
  #[doc = "source-name: Depth"]
  pub depth: u8,
  #[doc = "source-name: IsHidden"]
  pub is_hidden: u8,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AtkComponentTreeListItemType(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeListItemType {
  #[doc = "source-name: CollapsibleGroupHeader"]
  pub const COLLAPSIBLE_GROUP_HEADER: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeListItemType {
  #[doc = "source-name: GroupHeader"]
  pub const GROUP_HEADER: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeListItemType {
  #[doc = "source-name: LastLeafInGroup"]
  pub const LAST_LEAF_IN_GROUP: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeListItemType {
  #[doc = "source-name: Leaf"]
  pub const LEAF: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentTreeListItemType {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TreeListItemState(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeListItemState {
  #[doc = "source-name: Disabled"]
  pub const DISABLED: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeListItemState {
  #[doc = "source-name: Expanded"]
  pub const EXPANDED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeListItemState {
  #[doc = "source-name: Expanding"]
  pub const EXPANDING: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeListItemState {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeListItemState {
  #[doc = "source-name: Unk2"]
  pub const UNK2: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeListItemState {
  #[doc = "source-name: Unk4"]
  pub const UNK4: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeListItemState {
  #[doc = "source-name: Unk8"]
  pub const UNK8: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeListItemState {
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
pub struct TreeListItemType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeListItemType {
  #[doc = "source-name: Group"]
  pub const GROUP: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeListItemType {
  #[doc = "source-name: LastItemInGroup"]
  pub const LAST_ITEM_IN_GROUP: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeListItemType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeListItemType {
  #[doc = "source-name: SectionHeader"]
  pub const SECTION_HEADER: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreeListItemType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTreeList {
  /// source-name: CalculateVisibleItemHeightAndCount
  /// Generated native callable for CalculateVisibleItemHeightAndCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn calculate_visible_item_height_and_count_284bcf0944<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_item_height: *mut u32,
    out_item_count: *mut u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_284bcf094478>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut u32, *mut u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, out_item_height, out_item_count) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTreeList {
  /// source-name: CreateItem
  /// Generated native callable for CreateItem.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_item_bfa5c5f851<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentTreeListItem, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_bfa5c5f8510a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::component::gui::AtkComponentTreeListItem = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTreeList {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_aeeb252d79<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkComponentTreeList, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_aeeb252d7911>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self
      )
        -> *mut crate::native::component::gui::AtkComponentTreeList =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTreeList {
  /// source-name: ExpandGroupExclusively
  /// Generated native callable for ExpandGroupExclusively.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn expand_group_exclusively_f6f11d5ab0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    group_item: *mut crate::native::component::gui::AtkComponentTreeListItem,
    suppress_update: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f6f11d5ab0d0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkComponentTreeListItem,
        u8
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, group_item, suppress_update) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTreeList {
  /// source-name: FindItemGroup
  /// Generated native callable for FindItemGroup.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn find_item_group_7bd630e8cf<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item: *mut crate::native::component::gui::AtkComponentTreeListItem
  ) -> Result<*mut crate::native::component::gui::AtkComponentTreeListItem, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7bd630e8cf66>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, *mut crate::native::component::gui::AtkComponentTreeListItem) -> *mut crate::native::component::gui::AtkComponentTreeListItem = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, item) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTreeList {
  /// source-name: GetItem
  /// Generated native callable for GetItem.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_item_9745cea896<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i32
  ) -> Result<*mut crate::native::component::gui::AtkComponentTreeListItem, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9745cea89613>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> *mut crate::native::component::gui::AtkComponentTreeListItem = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTreeList {
  /// source-name: IsItemSectionHeader
  /// Generated native callable for IsItemSectionHeader.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_item_section_header_602498bce0<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_602498bce0b4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkComponentTreeList {
  /// source-name: LoadAtkValues
  /// Generated native callable for LoadAtkValues.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_atk_values_117b788dc7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    atk_values_count: i32,
    atk_values: *mut crate::native::component::gui::AtkValue,
    uint_values_offset: i32,
    string_values_offset: i32,
    uint_values_count_per_item: i32,
    string_values_count_per_item: i32,
    item_count: i32,
    call_back_interface: *mut crate::native::component::gui::ListComponentCallBackInterface
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_117b788dc734>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32,
        *mut crate::native::component::gui::AtkValue,
        i32,
        i32,
        i32,
        i32,
        i32,
        *mut crate::native::component::gui::ListComponentCallBackInterface
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          atk_values_count,
          atk_values,
          uint_values_offset,
          string_values_offset,
          uint_values_count_per_item,
          string_values_count_per_item,
          item_count,
          call_back_interface
        )
      });
    }
  }
}