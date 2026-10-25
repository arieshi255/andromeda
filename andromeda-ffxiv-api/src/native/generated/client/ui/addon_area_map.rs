// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonAreaMap {
  pub __storage: [u8; 2016]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AreaMap"]
  pub const AREA_MAP_OFFSET: usize = 936;
  #[doc = "source-name: AreaMap"]
  pub unsafe fn area_map(&self) -> crate::native::client::ui::Atk2DAreaMap {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AREA_MAP_OFFSET).cast())
  }
  #[doc = "source-name: AreaMap"]
  pub unsafe fn set_area_map(&mut self, value: crate::native::client::ui::Atk2DAreaMap) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::AREA_MAP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AreaTextNode"]
  pub const AREA_TEXT_NODE_OFFSET: usize = 704;
  #[doc = "source-name: AreaTextNode"]
  pub unsafe fn area_text_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AREA_TEXT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: AreaTextNode"]
  pub unsafe fn set_area_text_node(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AREA_TEXT_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase"]
  pub const ATK_UNIT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AtkUnitBase"]
  pub unsafe fn atk_unit_base(&self) -> crate::native::component::gui::AtkUnitBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_UNIT_BASE_OFFSET).cast())
  }
  #[doc = "source-name: AtkUnitBase"]
  pub unsafe fn set_atk_unit_base(&mut self, value: crate::native::component::gui::AtkUnitBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_UNIT_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: CloseButton"]
  pub const CLOSE_BUTTON_OFFSET: usize = 888;
  #[doc = "source-name: CloseButton"]
  pub unsafe fn close_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLOSE_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: CloseButton"]
  pub unsafe fn set_close_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CLOSE_BUTTON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: ComponentMap"]
  pub const COMPONENT_MAP_OFFSET: usize = 576;
  #[doc = "source-name: ComponentMap"]
  pub unsafe fn component_map(&self) -> *mut crate::native::component::gui::AtkComponentMap {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPONENT_MAP_OFFSET).cast())
  }
  #[doc = "source-name: ComponentMap"]
  pub unsafe fn set_component_map(&mut self, value: *mut crate::native::component::gui::AtkComponentMap) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPONENT_MAP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: ContainerNode"]
  pub const CONTAINER_NODE_OFFSET: usize = 568;
  #[doc = "source-name: ContainerNode"]
  pub unsafe fn container_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINER_NODE_OFFSET).cast())
  }
  #[doc = "source-name: ContainerNode"]
  pub unsafe fn set_container_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTAINER_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: CrosshairImageNode"]
  pub const CROSSHAIR_IMAGE_NODE_OFFSET: usize = 920;
  #[doc = "source-name: CrosshairImageNode"]
  pub unsafe fn crosshair_image_node(&self) -> *mut crate::native::component::gui::AtkImageNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CROSSHAIR_IMAGE_NODE_OFFSET).cast())
  }
  #[doc = "source-name: CrosshairImageNode"]
  pub unsafe fn set_crosshair_image_node(&mut self, value: *mut crate::native::component::gui::AtkImageNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CROSSHAIR_IMAGE_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: CurrentPositionContainerNode"]
  pub const CURRENT_POSITION_CONTAINER_NODE_OFFSET: usize = 856;
  #[doc = "source-name: CurrentPositionContainerNode"]
  pub unsafe fn current_position_container_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_POSITION_CONTAINER_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentPositionContainerNode"]
  pub unsafe fn set_current_position_container_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_POSITION_CONTAINER_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: CurrentPositionTextNode"]
  pub const CURRENT_POSITION_TEXT_NODE_OFFSET: usize = 864;
  #[doc = "source-name: CurrentPositionTextNode"]
  pub unsafe fn current_position_text_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_POSITION_TEXT_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentPositionTextNode"]
  pub unsafe fn set_current_position_text_node(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_POSITION_TEXT_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: CursorPositionContainerNode"]
  pub const CURSOR_POSITION_CONTAINER_NODE_OFFSET: usize = 872;
  #[doc = "source-name: CursorPositionContainerNode"]
  pub unsafe fn cursor_position_container_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURSOR_POSITION_CONTAINER_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CursorPositionContainerNode"]
  pub unsafe fn set_cursor_position_container_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURSOR_POSITION_CONTAINER_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: CursorPositionTextNode"]
  pub const CURSOR_POSITION_TEXT_NODE_OFFSET: usize = 880;
  #[doc = "source-name: CursorPositionTextNode"]
  pub unsafe fn cursor_position_text_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURSOR_POSITION_TEXT_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CursorPositionTextNode"]
  pub unsafe fn set_cursor_position_text_node(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURSOR_POSITION_TEXT_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: FadeWhenUnfocusedCheckbox"]
  pub const FADE_WHEN_UNFOCUSED_CHECKBOX_OFFSET: usize = 656;
  #[doc = "source-name: FadeWhenUnfocusedCheckbox"]
  pub unsafe fn fade_when_unfocused_checkbox(&self) -> *mut crate::native::component::gui::AtkComponentCheckBox {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FADE_WHEN_UNFOCUSED_CHECKBOX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FadeWhenUnfocusedCheckbox"]
  pub unsafe fn set_fade_when_unfocused_checkbox(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentCheckBox
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FADE_WHEN_UNFOCUSED_CHECKBOX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: FollowPlayerCheckbox"]
  pub const FOLLOW_PLAYER_CHECKBOX_OFFSET: usize = 648;
  #[doc = "source-name: FollowPlayerCheckbox"]
  pub unsafe fn follow_player_checkbox(&self) -> *mut crate::native::component::gui::AtkComponentCheckBox {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOLLOW_PLAYER_CHECKBOX_OFFSET).cast())
  }
  #[doc = "source-name: FollowPlayerCheckbox"]
  pub unsafe fn set_follow_player_checkbox(&mut self, value: *mut crate::native::component::gui::AtkComponentCheckBox) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FOLLOW_PLAYER_CHECKBOX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: LayerSelectionContainerNode"]
  pub const LAYER_SELECTION_CONTAINER_NODE_OFFSET: usize = 720;
  #[doc = "source-name: LayerSelectionContainerNode"]
  pub unsafe fn layer_selection_container_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LAYER_SELECTION_CONTAINER_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LayerSelectionContainerNode"]
  pub unsafe fn set_layer_selection_container_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LAYER_SELECTION_CONTAINER_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: LocationBackgroundNode"]
  pub const LOCATION_BACKGROUND_NODE_OFFSET: usize = 928;
  #[doc = "source-name: LocationBackgroundNode"]
  pub unsafe fn location_background_node(&self) -> *mut crate::native::component::gui::AtkNineGridNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LOCATION_BACKGROUND_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LocationBackgroundNode"]
  pub unsafe fn set_location_background_node(&mut self, value: *mut crate::native::component::gui::AtkNineGridNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LOCATION_BACKGROUND_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: LocationContainerNode"]
  pub const LOCATION_CONTAINER_NODE_OFFSET: usize = 680;
  #[doc = "source-name: LocationContainerNode"]
  pub unsafe fn location_container_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOCATION_CONTAINER_NODE_OFFSET).cast())
  }
  #[doc = "source-name: LocationContainerNode"]
  pub unsafe fn set_location_container_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LOCATION_CONTAINER_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: LockMapCheckbox"]
  pub const LOCK_MAP_CHECKBOX_OFFSET: usize = 664;
  #[doc = "source-name: LockMapCheckbox"]
  pub unsafe fn lock_map_checkbox(&self) -> *mut crate::native::component::gui::AtkComponentCheckBox {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOCK_MAP_CHECKBOX_OFFSET).cast())
  }
  #[doc = "source-name: LockMapCheckbox"]
  pub unsafe fn set_lock_map_checkbox(&mut self, value: *mut crate::native::component::gui::AtkComponentCheckBox) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOCK_MAP_CHECKBOX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: MapUpButton"]
  pub const MAP_UP_BUTTON_OFFSET: usize = 624;
  #[doc = "source-name: MapUpButton"]
  pub unsafe fn map_up_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_UP_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: MapUpButton"]
  pub unsafe fn set_map_up_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAP_UP_BUTTON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: MouseXDecimal"]
  pub const MOUSE_X_DECIMAL_OFFSET: usize = 1970;
  #[doc = "source-name: MouseXDecimal"]
  pub unsafe fn mouse_x_decimal(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUSE_X_DECIMAL_OFFSET).cast())
  }
  #[doc = "source-name: MouseXDecimal"]
  pub unsafe fn set_mouse_x_decimal(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOUSE_X_DECIMAL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: MouseXInteger"]
  pub const MOUSE_X_INTEGER_OFFSET: usize = 1968;
  #[doc = "source-name: MouseXInteger"]
  pub unsafe fn mouse_x_integer(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUSE_X_INTEGER_OFFSET).cast())
  }
  #[doc = "source-name: MouseXInteger"]
  pub unsafe fn set_mouse_x_integer(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOUSE_X_INTEGER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: MouseYDecimal"]
  pub const MOUSE_Y_DECIMAL_OFFSET: usize = 1974;
  #[doc = "source-name: MouseYDecimal"]
  pub unsafe fn mouse_y_decimal(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUSE_Y_DECIMAL_OFFSET).cast())
  }
  #[doc = "source-name: MouseYDecimal"]
  pub unsafe fn set_mouse_y_decimal(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOUSE_Y_DECIMAL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: MouseYInteger"]
  pub const MOUSE_Y_INTEGER_OFFSET: usize = 1972;
  #[doc = "source-name: MouseYInteger"]
  pub unsafe fn mouse_y_integer(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUSE_Y_INTEGER_OFFSET).cast())
  }
  #[doc = "source-name: MouseYInteger"]
  pub unsafe fn set_mouse_y_integer(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOUSE_Y_INTEGER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: RegionDropDownList"]
  pub const REGION_DROP_DOWN_LIST_OFFSET: usize = 688;
  #[doc = "source-name: RegionDropDownList"]
  pub unsafe fn region_drop_down_list(&self) -> *mut crate::native::component::gui::AtkComponentDropDownList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REGION_DROP_DOWN_LIST_OFFSET).cast())
  }
  #[doc = "source-name: RegionDropDownList"]
  pub unsafe fn set_region_drop_down_list(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentDropDownList
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REGION_DROP_DOWN_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: ResizeButton"]
  pub const RESIZE_BUTTON_OFFSET: usize = 896;
  #[doc = "source-name: ResizeButton"]
  pub unsafe fn resize_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESIZE_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: ResizeButton"]
  pub unsafe fn set_resize_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESIZE_BUTTON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: ShowMapMarkersCheckbox"]
  pub const SHOW_MAP_MARKERS_CHECKBOX_OFFSET: usize = 632;
  #[doc = "source-name: ShowMapMarkersCheckbox"]
  pub unsafe fn show_map_markers_checkbox(&self) -> *mut crate::native::component::gui::AtkComponentCheckBox {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SHOW_MAP_MARKERS_CHECKBOX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ShowMapMarkersCheckbox"]
  pub unsafe fn set_show_map_markers_checkbox(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentCheckBox
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOW_MAP_MARKERS_CHECKBOX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: ShowMapTextCheckbox"]
  pub const SHOW_MAP_TEXT_CHECKBOX_OFFSET: usize = 640;
  #[doc = "source-name: ShowMapTextCheckbox"]
  pub unsafe fn show_map_text_checkbox(&self) -> *mut crate::native::component::gui::AtkComponentCheckBox {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOW_MAP_TEXT_CHECKBOX_OFFSET).cast())
  }
  #[doc = "source-name: ShowMapTextCheckbox"]
  pub unsafe fn set_show_map_text_checkbox(&mut self, value: *mut crate::native::component::gui::AtkComponentCheckBox) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOW_MAP_TEXT_CHECKBOX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: SubAreaTextNode"]
  pub const SUB_AREA_TEXT_NODE_OFFSET: usize = 712;
  #[doc = "source-name: SubAreaTextNode"]
  pub unsafe fn sub_area_text_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUB_AREA_TEXT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: SubAreaTextNode"]
  pub unsafe fn set_sub_area_text_node(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SUB_AREA_TEXT_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: TerritoryDropDownList"]
  pub const TERRITORY_DROP_DOWN_LIST_OFFSET: usize = 696;
  #[doc = "source-name: TerritoryDropDownList"]
  pub unsafe fn territory_drop_down_list(&self) -> *mut crate::native::component::gui::AtkComponentDropDownList {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TERRITORY_DROP_DOWN_LIST_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TerritoryDropDownList"]
  pub unsafe fn set_territory_drop_down_list(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentDropDownList
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TERRITORY_DROP_DOWN_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: TitleContainerNode"]
  pub const TITLE_CONTAINER_NODE_OFFSET: usize = 904;
  #[doc = "source-name: TitleContainerNode"]
  pub unsafe fn title_container_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TITLE_CONTAINER_NODE_OFFSET).cast())
  }
  #[doc = "source-name: TitleContainerNode"]
  pub unsafe fn set_title_container_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TITLE_CONTAINER_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: TitleTextNode"]
  pub const TITLE_TEXT_NODE_OFFSET: usize = 912;
  #[doc = "source-name: TitleTextNode"]
  pub unsafe fn title_text_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TITLE_TEXT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: TitleTextNode"]
  pub unsafe fn set_title_text_node(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TITLE_TEXT_NODE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::addon_area_map_members::AddonAreaMapVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::addon_area_map_members::AddonAreaMapVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: WorldMapButton"]
  pub const WORLD_MAP_BUTTON_OFFSET: usize = 600;
  #[doc = "source-name: WorldMapButton"]
  pub unsafe fn world_map_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WORLD_MAP_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: WorldMapButton"]
  pub unsafe fn set_world_map_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WORLD_MAP_BUTTON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: ZoomInButton"]
  pub const ZOOM_IN_BUTTON_OFFSET: usize = 608;
  #[doc = "source-name: ZoomInButton"]
  pub unsafe fn zoom_in_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ZOOM_IN_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: ZoomInButton"]
  pub unsafe fn set_zoom_in_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ZOOM_IN_BUTTON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: ZoomOutButton"]
  pub const ZOOM_OUT_BUTTON_OFFSET: usize = 616;
  #[doc = "source-name: ZoomOutButton"]
  pub unsafe fn zoom_out_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ZOOM_OUT_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: ZoomOutButton"]
  pub unsafe fn set_zoom_out_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ZOOM_OUT_BUTTON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: ZoomSlider"]
  pub const ZOOM_SLIDER_OFFSET: usize = 672;
  #[doc = "source-name: ZoomSlider"]
  pub unsafe fn zoom_slider(&self) -> *mut crate::native::component::gui::AtkComponentSlider {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ZOOM_SLIDER_OFFSET).cast())
  }
  #[doc = "source-name: ZoomSlider"]
  pub unsafe fn set_zoom_slider(&mut self, value: *mut crate::native::component::gui::AtkComponentSlider) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ZOOM_SLIDER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: _worldRadioButtons"]
  pub const _WORLD_RADIO_BUTTONS_OFFSET: usize = 728;
  #[doc = "source-name: _worldRadioButtons"]
  pub unsafe fn _world_radio_buttons(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_WORLD_RADIO_BUTTONS_OFFSET).cast())
  }
  #[doc = "source-name: _worldRadioButtons"]
  pub unsafe fn set__world_radio_buttons(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton; 16]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_WORLD_RADIO_BUTTONS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.AddonParamUnknown1"]
  pub const BASE_ATK_UNIT_BASE_ADDON_PARAM_UNKNOWN1_OFFSET: usize = 440;
  #[doc = "source-name: AtkUnitBase.AddonParamUnknown1"]
  pub unsafe fn base_atk_unit_base_addon_param_unknown1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_ADDON_PARAM_UNKNOWN1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.Alpha"]
  pub const BASE_ATK_UNIT_BASE_ALPHA_OFFSET: usize = 493;
  #[doc = "source-name: AtkUnitBase.Alpha"]
  pub unsafe fn base_atk_unit_base_alpha_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_ALPHA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.AtkEventListener"]
  pub const BASE_ATK_UNIT_BASE_ATK_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: AtkUnitBase.AtkEventListener"]
  pub unsafe fn base_atk_unit_base_atk_event_listener_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkEventListener {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_ATK_EVENT_LISTENER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.AtkValues"]
  pub const BASE_ATK_UNIT_BASE_ATK_VALUES_OFFSET: usize = 376;
  #[doc = "source-name: AtkUnitBase.AtkValues"]
  pub unsafe fn base_atk_unit_base_atk_values_ptr(&self) -> *const *mut crate::native::component::gui::AtkValue {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_ATK_VALUES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.AtkValuesCount"]
  pub const BASE_ATK_UNIT_BASE_ATK_VALUES_COUNT_OFFSET: usize = 482;
  #[doc = "source-name: AtkUnitBase.AtkValuesCount"]
  pub unsafe fn base_atk_unit_base_atk_values_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_ATK_VALUES_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.BlockedParentId"]
  pub const BASE_ATK_UNIT_BASE_BLOCKED_PARENT_ID_OFFSET: usize = 490;
  #[doc = "source-name: AtkUnitBase.BlockedParentId"]
  pub unsafe fn base_atk_unit_base_blocked_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_BLOCKED_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.CachedAtkValueStrings"]
  pub const BASE_ATK_UNIT_BASE_CACHED_ATK_VALUE_STRINGS_OFFSET: usize = 384;
  #[doc = "source-name: AtkUnitBase.CachedAtkValueStrings"]
  pub unsafe fn base_atk_unit_base_cached_atk_value_strings_ptr(
    &self
  ) -> *const crate::native::std::StdVector__interopgenerator_runtime_cstringpointer {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_CACHED_ATK_VALUE_STRINGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.CollisionNodeList"]
  pub const BASE_ATK_UNIT_BASE_COLLISION_NODE_LIST_OFFSET: usize = 496;
  #[doc = "source-name: AtkUnitBase.CollisionNodeList"]
  pub unsafe fn base_atk_unit_base_collision_node_list_ptr(
    &self
  ) -> *const *mut *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_COLLISION_NODE_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.CollisionNodeListCount"]
  pub const BASE_ATK_UNIT_BASE_COLLISION_NODE_LIST_COUNT_OFFSET: usize = 504;
  #[doc = "source-name: AtkUnitBase.CollisionNodeListCount"]
  pub unsafe fn base_atk_unit_base_collision_node_list_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_COLLISION_NODE_LIST_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.ComponentFocusNode"]
  pub const BASE_ATK_UNIT_BASE_COMPONENT_FOCUS_NODE_OFFSET: usize = 256;
  #[doc = "source-name: AtkUnitBase.ComponentFocusNode"]
  pub unsafe fn base_atk_unit_base_component_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_COMPONENT_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.CurrentDropDownOwnerNode"]
  pub const BASE_ATK_UNIT_BASE_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET: usize = 280;
  #[doc = "source-name: AtkUnitBase.CurrentDropDownOwnerNode"]
  pub unsafe fn base_atk_unit_base_current_drop_down_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.CursorNavigationOwnIndex"]
  pub const BASE_ATK_UNIT_BASE_CURSOR_NAVIGATION_OWN_INDEX_OFFSET: usize = 492;
  #[doc = "source-name: AtkUnitBase.CursorNavigationOwnIndex"]
  pub unsafe fn base_atk_unit_base_cursor_navigation_own_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_CURSOR_NAVIGATION_OWN_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.CursorTarget"]
  pub const BASE_ATK_UNIT_BASE_CURSOR_TARGET_OFFSET: usize = 240;
  #[doc = "source-name: AtkUnitBase.CursorTarget"]
  pub unsafe fn base_atk_unit_base_cursor_target_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_CURSOR_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.DrawOrderIndex"]
  pub const BASE_ATK_UNIT_BASE_DRAW_ORDER_INDEX_OFFSET: usize = 464;
  #[doc = "source-name: AtkUnitBase.DrawOrderIndex"]
  pub unsafe fn base_atk_unit_base_draw_order_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_DRAW_ORDER_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.Flags198"]
  pub const BASE_ATK_UNIT_BASE_FLAGS198_OFFSET: usize = 408;
  #[doc = "source-name: AtkUnitBase.Flags198"]
  pub unsafe fn base_atk_unit_base_flags198_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_FLAGS198_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.Flags1A0"]
  pub const BASE_ATK_UNIT_BASE_FLAGS1A0_OFFSET: usize = 416;
  #[doc = "source-name: AtkUnitBase.Flags1A0"]
  pub unsafe fn base_atk_unit_base_flags1a0_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_FLAGS1A0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.Flags1A1"]
  pub const BASE_ATK_UNIT_BASE_FLAGS1A1_OFFSET: usize = 417;
  #[doc = "source-name: AtkUnitBase.Flags1A1"]
  pub unsafe fn base_atk_unit_base_flags1a1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_FLAGS1A1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.Flags1A2"]
  pub const BASE_ATK_UNIT_BASE_FLAGS1A2_OFFSET: usize = 418;
  #[doc = "source-name: AtkUnitBase.Flags1A2"]
  pub unsafe fn base_atk_unit_base_flags1a2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_FLAGS1A2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.Flags1A3"]
  pub const BASE_ATK_UNIT_BASE_FLAGS1A3_OFFSET: usize = 419;
  #[doc = "source-name: AtkUnitBase.Flags1A3"]
  pub unsafe fn base_atk_unit_base_flags1a3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_FLAGS1A3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.Flags1A4"]
  pub const BASE_ATK_UNIT_BASE_FLAGS1A4_OFFSET: usize = 420;
  #[doc = "source-name: AtkUnitBase.Flags1A4"]
  pub unsafe fn base_atk_unit_base_flags1a4_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_FLAGS1A4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.Flags1A5"]
  pub const BASE_ATK_UNIT_BASE_FLAGS1A5_OFFSET: usize = 421;
  #[doc = "source-name: AtkUnitBase.Flags1A5"]
  pub unsafe fn base_atk_unit_base_flags1a5_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_FLAGS1A5_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.Flags1B4"]
  pub const BASE_ATK_UNIT_BASE_FLAGS1B4_OFFSET: usize = 436;
  #[doc = "source-name: AtkUnitBase.Flags1B4"]
  pub unsafe fn base_atk_unit_base_flags1b4_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_FLAGS1B4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.Flags1C8"]
  pub const BASE_ATK_UNIT_BASE_FLAGS1C8_OFFSET: usize = 456;
  #[doc = "source-name: AtkUnitBase.Flags1C8"]
  pub unsafe fn base_atk_unit_base_flags1c8_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_FLAGS1C8_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.FocusNode"]
  pub const BASE_ATK_UNIT_BASE_FOCUS_NODE_OFFSET: usize = 248;
  #[doc = "source-name: AtkUnitBase.FocusNode"]
  pub unsafe fn base_atk_unit_base_focus_node_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.HUDScaleTableIndex"]
  pub const BASE_ATK_UNIT_BASE_HUD_SCALE_TABLE_INDEX_OFFSET: usize = 461;
  #[doc = "source-name: AtkUnitBase.HUDScaleTableIndex"]
  pub unsafe fn base_atk_unit_base_hud_scale_table_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_HUD_SCALE_TABLE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.HideTransitionDuration"]
  pub const BASE_ATK_UNIT_BASE_HIDE_TRANSITION_DURATION_OFFSET: usize = 432;
  #[doc = "source-name: AtkUnitBase.HideTransitionDuration"]
  pub unsafe fn base_atk_unit_base_hide_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_HIDE_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.HideTransitionOffsetX"]
  pub const BASE_ATK_UNIT_BASE_HIDE_TRANSITION_OFFSET_X_OFFSET: usize = 476;
  #[doc = "source-name: AtkUnitBase.HideTransitionOffsetX"]
  pub unsafe fn base_atk_unit_base_hide_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_HIDE_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.HideTransitionOffsetY"]
  pub const BASE_ATK_UNIT_BASE_HIDE_TRANSITION_OFFSET_Y_OFFSET: usize = 478;
  #[doc = "source-name: AtkUnitBase.HideTransitionOffsetY"]
  pub unsafe fn base_atk_unit_base_hide_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_HIDE_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.HideTransitionScale"]
  pub const BASE_ATK_UNIT_BASE_HIDE_TRANSITION_SCALE_OFFSET: usize = 448;
  #[doc = "source-name: AtkUnitBase.HideTransitionScale"]
  pub unsafe fn base_atk_unit_base_hide_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_HIDE_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.HostId"]
  pub const BASE_ATK_UNIT_BASE_HOST_ID_OFFSET: usize = 488;
  #[doc = "source-name: AtkUnitBase.HostId"]
  pub unsafe fn base_atk_unit_base_host_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_HOST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.HudAnchoringInfoIndex"]
  pub const BASE_ATK_UNIT_BASE_HUD_ANCHORING_INFO_INDEX_OFFSET: usize = 466;
  #[doc = "source-name: AtkUnitBase.HudAnchoringInfoIndex"]
  pub unsafe fn base_atk_unit_base_hud_anchoring_info_index_ptr(&self) -> *const i8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_HUD_ANCHORING_INFO_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.Id"]
  pub const BASE_ATK_UNIT_BASE_ID_OFFSET: usize = 484;
  #[doc = "source-name: AtkUnitBase.Id"]
  pub unsafe fn base_atk_unit_base_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.NumBlockingAddons"]
  pub const BASE_ATK_UNIT_BASE_NUM_BLOCKING_ADDONS_OFFSET: usize = 441;
  #[doc = "source-name: AtkUnitBase.NumBlockingAddons"]
  pub unsafe fn base_atk_unit_base_num_blocking_addons_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_NUM_BLOCKING_ADDONS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.Param"]
  pub const BASE_ATK_UNIT_BASE_PARAM_OFFSET: usize = 424;
  #[doc = "source-name: AtkUnitBase.Param"]
  pub unsafe fn base_atk_unit_base_param_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.ParentId"]
  pub const BASE_ATK_UNIT_BASE_PARENT_ID_OFFSET: usize = 486;
  #[doc = "source-name: AtkUnitBase.ParentId"]
  pub unsafe fn base_atk_unit_base_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.RootNode"]
  pub const BASE_ATK_UNIT_BASE_ROOT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: AtkUnitBase.RootNode"]
  pub unsafe fn base_atk_unit_base_root_node_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_ROOT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.RootNodeTween"]
  pub const BASE_ATK_UNIT_BASE_ROOT_NODE_TWEEN_OFFSET: usize = 296;
  #[doc = "source-name: AtkUnitBase.RootNodeTween"]
  pub unsafe fn base_atk_unit_base_root_node_tween_ptr(&self) -> *const crate::native::component::gui::AtkSimpleTween {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_ROOT_NODE_TWEEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.Scale"]
  pub const BASE_ATK_UNIT_BASE_SCALE_OFFSET: usize = 452;
  #[doc = "source-name: AtkUnitBase.Scale"]
  pub unsafe fn base_atk_unit_base_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.ScdResourceIndex"]
  pub const BASE_ATK_UNIT_BASE_SCD_RESOURCE_INDEX_OFFSET: usize = 460;
  #[doc = "source-name: AtkUnitBase.ScdResourceIndex"]
  pub unsafe fn base_atk_unit_base_scd_resource_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_SCD_RESOURCE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.ShowHideFlags"]
  pub const BASE_ATK_UNIT_BASE_SHOW_HIDE_FLAGS_OFFSET: usize = 494;
  #[doc = "source-name: AtkUnitBase.ShowHideFlags"]
  pub unsafe fn base_atk_unit_base_show_hide_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_SHOW_HIDE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.ShowSoundEffectId"]
  pub const BASE_ATK_UNIT_BASE_SHOW_SOUND_EFFECT_ID_OFFSET: usize = 480;
  #[doc = "source-name: AtkUnitBase.ShowSoundEffectId"]
  pub unsafe fn base_atk_unit_base_show_sound_effect_id_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_SHOW_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.ShowTransitionDuration"]
  pub const BASE_ATK_UNIT_BASE_SHOW_TRANSITION_DURATION_OFFSET: usize = 428;
  #[doc = "source-name: AtkUnitBase.ShowTransitionDuration"]
  pub unsafe fn base_atk_unit_base_show_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_SHOW_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.ShowTransitionOffsetX"]
  pub const BASE_ATK_UNIT_BASE_SHOW_TRANSITION_OFFSET_X_OFFSET: usize = 472;
  #[doc = "source-name: AtkUnitBase.ShowTransitionOffsetX"]
  pub unsafe fn base_atk_unit_base_show_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_SHOW_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.ShowTransitionOffsetY"]
  pub const BASE_ATK_UNIT_BASE_SHOW_TRANSITION_OFFSET_Y_OFFSET: usize = 474;
  #[doc = "source-name: AtkUnitBase.ShowTransitionOffsetY"]
  pub unsafe fn base_atk_unit_base_show_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_SHOW_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.ShowTransitionScale"]
  pub const BASE_ATK_UNIT_BASE_SHOW_TRANSITION_SCALE_OFFSET: usize = 444;
  #[doc = "source-name: AtkUnitBase.ShowTransitionScale"]
  pub unsafe fn base_atk_unit_base_show_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_SHOW_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.UiFlagsHideCount"]
  pub const BASE_ATK_UNIT_BASE_UI_FLAGS_HIDE_COUNT_OFFSET: usize = 442;
  #[doc = "source-name: AtkUnitBase.UiFlagsHideCount"]
  pub unsafe fn base_atk_unit_base_ui_flags_hide_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_UI_FLAGS_HIDE_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.UldManager"]
  pub const BASE_ATK_UNIT_BASE_ULD_MANAGER_OFFSET: usize = 40;
  #[doc = "source-name: AtkUnitBase.UldManager"]
  pub unsafe fn base_atk_unit_base_uld_manager_ptr(&self) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.Unk1BB"]
  pub const BASE_ATK_UNIT_BASE_UNK1BB_OFFSET: usize = 443;
  #[doc = "source-name: AtkUnitBase.Unk1BB"]
  pub unsafe fn base_atk_unit_base_unk1bb_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_UNK1BB_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.Unk1EF"]
  pub const BASE_ATK_UNIT_BASE_UNK1EF_OFFSET: usize = 495;
  #[doc = "source-name: AtkUnitBase.Unk1EF"]
  pub unsafe fn base_atk_unit_base_unk1ef_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_UNK1EF_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.VirtualTable"]
  pub const BASE_ATK_UNIT_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkUnitBase.VirtualTable"]
  pub unsafe fn base_atk_unit_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_unit_base_members::AtkUnitBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.VisibilityFlags"]
  pub const BASE_ATK_UNIT_BASE_VISIBILITY_FLAGS_OFFSET: usize = 462;
  #[doc = "source-name: AtkUnitBase.VisibilityFlags"]
  pub unsafe fn base_atk_unit_base_visibility_flags_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_VISIBILITY_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.WidgetAlignment"]
  pub const BASE_ATK_UNIT_BASE_WIDGET_ALIGNMENT_OFFSET: usize = 184;
  #[doc = "source-name: AtkUnitBase.WidgetAlignment"]
  pub unsafe fn base_atk_unit_base_widget_alignment_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkWidgetAlignment {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_WIDGET_ALIGNMENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.WindowCollisionNode"]
  pub const BASE_ATK_UNIT_BASE_WINDOW_COLLISION_NODE_OFFSET: usize = 208;
  #[doc = "source-name: AtkUnitBase.WindowCollisionNode"]
  pub unsafe fn base_atk_unit_base_window_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_WINDOW_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.WindowHeaderCollisionNode"]
  pub const BASE_ATK_UNIT_BASE_WINDOW_HEADER_COLLISION_NODE_OFFSET: usize = 216;
  #[doc = "source-name: AtkUnitBase.WindowHeaderCollisionNode"]
  pub unsafe fn base_atk_unit_base_window_header_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_WINDOW_HEADER_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.WindowNode"]
  pub const BASE_ATK_UNIT_BASE_WINDOW_NODE_OFFSET: usize = 288;
  #[doc = "source-name: AtkUnitBase.WindowNode"]
  pub unsafe fn base_atk_unit_base_window_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_WINDOW_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.X"]
  pub const BASE_ATK_UNIT_BASE_X_OFFSET: usize = 468;
  #[doc = "source-name: AtkUnitBase.X"]
  pub unsafe fn base_atk_unit_base_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase.Y"]
  pub const BASE_ATK_UNIT_BASE_Y_OFFSET: usize = 470;
  #[doc = "source-name: AtkUnitBase.Y"]
  pub unsafe fn base_atk_unit_base_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase._additionalFocusableNodes"]
  pub const BASE_ATK_UNIT_BASE__ADDITIONAL_FOCUSABLE_NODES_OFFSET: usize = 264;
  #[doc = "source-name: AtkUnitBase._additionalFocusableNodes"]
  pub unsafe fn base_atk_unit_base__additional_focusable_nodes_ptr(
    &self
  ) -> *const [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkresnode; 2] {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE__ADDITIONAL_FOCUSABLE_NODES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase._additionalMoveableNodes"]
  pub const BASE_ATK_UNIT_BASE__ADDITIONAL_MOVEABLE_NODES_OFFSET: usize = 224;
  #[doc = "source-name: AtkUnitBase._additionalMoveableNodes"]
  pub unsafe fn base_atk_unit_base__additional_moveable_nodes_ptr(
    &self
  ) -> *const [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkresnode; 2] {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE__ADDITIONAL_MOVEABLE_NODES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase._name"]
  pub const BASE_ATK_UNIT_BASE__NAME_OFFSET: usize = 8;
  #[doc = "source-name: AtkUnitBase._name"]
  pub unsafe fn base_atk_unit_base__name_ptr(&self) -> *const [u8; 32] {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE__NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonAreaMap {
  #[doc = "source-name: AtkUnitBase._operationGuides"]
  pub const BASE_ATK_UNIT_BASE__OPERATION_GUIDES_OFFSET: usize = 508;
  #[doc = "source-name: AtkUnitBase._operationGuides"]
  pub unsafe fn base_atk_unit_base__operation_guides_ptr(
    &self
  ) -> *const [crate::native::component::gui::OperationGuide; 5] {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_UNIT_BASE__OPERATION_GUIDES_OFFSET)
      .cast()
  }
}
