// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonImage {
  pub __storage: [u8; 696]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild"]
  pub const ADDON_SCREEN_INFO_CHILD_OFFSET: usize = 0;
  #[doc = "source-name: AddonScreenInfoChild"]
  pub unsafe fn addon_screen_info_child(&self) -> crate::native::client::ui::AddonScreenInfoChild {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_SCREEN_INFO_CHILD_OFFSET).cast())
  }
  #[doc = "source-name: AddonScreenInfoChild"]
  pub unsafe fn set_addon_screen_info_child(&mut self, value: crate::native::client::ui::AddonScreenInfoChild) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ADDON_SCREEN_INFO_CHILD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: Height"]
  pub const HEIGHT_OFFSET: usize = 680;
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
impl AddonImage {
  #[doc = "source-name: ImageNode"]
  pub const IMAGE_NODE_OFFSET: usize = 664;
  #[doc = "source-name: ImageNode"]
  pub unsafe fn image_node(&self) -> *mut crate::native::component::gui::AtkImageNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IMAGE_NODE_OFFSET).cast())
  }
  #[doc = "source-name: ImageNode"]
  pub unsafe fn set_image_node(&mut self, value: *mut crate::native::component::gui::AtkImageNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IMAGE_NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: ResNode1"]
  pub const RES_NODE1_OFFSET: usize = 648;
  #[doc = "source-name: ResNode1"]
  pub unsafe fn res_node1(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RES_NODE1_OFFSET).cast())
  }
  #[doc = "source-name: ResNode1"]
  pub unsafe fn set_res_node1(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RES_NODE1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: ResNode2"]
  pub const RES_NODE2_OFFSET: usize = 656;
  #[doc = "source-name: ResNode2"]
  pub unsafe fn res_node2(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RES_NODE2_OFFSET).cast())
  }
  #[doc = "source-name: ResNode2"]
  pub unsafe fn set_res_node2(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RES_NODE2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::addon_image_members::AddonImageVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::addon_image_members::AddonImageVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: Width"]
  pub const WIDTH_OFFSET: usize = 676;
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
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.Alpha"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_ALPHA_OFFSET: usize = 493;
  #[doc = "source-name: AddonScreenInfoChild.Alpha"]
  pub unsafe fn base_addon_screen_info_child_alpha_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_ALPHA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.AtkUnitBase"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_ATK_UNIT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AddonScreenInfoChild.AtkUnitBase"]
  pub unsafe fn base_addon_screen_info_child_atk_unit_base_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_ATK_UNIT_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.AtkValues"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_ATK_VALUES_OFFSET: usize = 376;
  #[doc = "source-name: AddonScreenInfoChild.AtkValues"]
  pub unsafe fn base_addon_screen_info_child_atk_values_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkValue {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_ATK_VALUES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.AtkValuesCount"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_ATK_VALUES_COUNT_OFFSET: usize = 482;
  #[doc = "source-name: AddonScreenInfoChild.AtkValuesCount"]
  pub unsafe fn base_addon_screen_info_child_atk_values_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_ATK_VALUES_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.BlockedParentId"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_BLOCKED_PARENT_ID_OFFSET: usize = 490;
  #[doc = "source-name: AddonScreenInfoChild.BlockedParentId"]
  pub unsafe fn base_addon_screen_info_child_blocked_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_BLOCKED_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.CachedAtkValueStrings"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_CACHED_ATK_VALUE_STRINGS_OFFSET: usize = 384;
  #[doc = "source-name: AddonScreenInfoChild.CachedAtkValueStrings"]
  pub unsafe fn base_addon_screen_info_child_cached_atk_value_strings_ptr(
    &self
  ) -> *const crate::native::std::StdVector__interopgenerator_runtime_cstringpointer {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_CACHED_ATK_VALUE_STRINGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.CollisionNodeList"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_COLLISION_NODE_LIST_OFFSET: usize = 496;
  #[doc = "source-name: AddonScreenInfoChild.CollisionNodeList"]
  pub unsafe fn base_addon_screen_info_child_collision_node_list_ptr(
    &self
  ) -> *const *mut *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_COLLISION_NODE_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.CollisionNodeListCount"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_COLLISION_NODE_LIST_COUNT_OFFSET: usize = 504;
  #[doc = "source-name: AddonScreenInfoChild.CollisionNodeListCount"]
  pub unsafe fn base_addon_screen_info_child_collision_node_list_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_COLLISION_NODE_LIST_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.ComponentFocusNode"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_COMPONENT_FOCUS_NODE_OFFSET: usize = 256;
  #[doc = "source-name: AddonScreenInfoChild.ComponentFocusNode"]
  pub unsafe fn base_addon_screen_info_child_component_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_COMPONENT_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.CurrentDropDownOwnerNode"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET: usize = 280;
  #[doc = "source-name: AddonScreenInfoChild.CurrentDropDownOwnerNode"]
  pub unsafe fn base_addon_screen_info_child_current_drop_down_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.CursorNavigationOwnIndex"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_CURSOR_NAVIGATION_OWN_INDEX_OFFSET: usize = 492;
  #[doc = "source-name: AddonScreenInfoChild.CursorNavigationOwnIndex"]
  pub unsafe fn base_addon_screen_info_child_cursor_navigation_own_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_CURSOR_NAVIGATION_OWN_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.CursorTarget"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_CURSOR_TARGET_OFFSET: usize = 240;
  #[doc = "source-name: AddonScreenInfoChild.CursorTarget"]
  pub unsafe fn base_addon_screen_info_child_cursor_target_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_CURSOR_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.DrawOrderIndex"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_DRAW_ORDER_INDEX_OFFSET: usize = 464;
  #[doc = "source-name: AddonScreenInfoChild.DrawOrderIndex"]
  pub unsafe fn base_addon_screen_info_child_draw_order_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_DRAW_ORDER_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.Flags198"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_FLAGS198_OFFSET: usize = 408;
  #[doc = "source-name: AddonScreenInfoChild.Flags198"]
  pub unsafe fn base_addon_screen_info_child_flags198_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_FLAGS198_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.Flags1A0"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_FLAGS1A0_OFFSET: usize = 416;
  #[doc = "source-name: AddonScreenInfoChild.Flags1A0"]
  pub unsafe fn base_addon_screen_info_child_flags1a0_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_FLAGS1A0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.Flags1A1"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_FLAGS1A1_OFFSET: usize = 417;
  #[doc = "source-name: AddonScreenInfoChild.Flags1A1"]
  pub unsafe fn base_addon_screen_info_child_flags1a1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_FLAGS1A1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.Flags1A2"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_FLAGS1A2_OFFSET: usize = 418;
  #[doc = "source-name: AddonScreenInfoChild.Flags1A2"]
  pub unsafe fn base_addon_screen_info_child_flags1a2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_FLAGS1A2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.Flags1A3"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_FLAGS1A3_OFFSET: usize = 419;
  #[doc = "source-name: AddonScreenInfoChild.Flags1A3"]
  pub unsafe fn base_addon_screen_info_child_flags1a3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_FLAGS1A3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.Flags1A4"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_FLAGS1A4_OFFSET: usize = 420;
  #[doc = "source-name: AddonScreenInfoChild.Flags1A4"]
  pub unsafe fn base_addon_screen_info_child_flags1a4_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_FLAGS1A4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.Flags1A5"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_FLAGS1A5_OFFSET: usize = 421;
  #[doc = "source-name: AddonScreenInfoChild.Flags1A5"]
  pub unsafe fn base_addon_screen_info_child_flags1a5_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_FLAGS1A5_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.Flags1B4"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_FLAGS1B4_OFFSET: usize = 436;
  #[doc = "source-name: AddonScreenInfoChild.Flags1B4"]
  pub unsafe fn base_addon_screen_info_child_flags1b4_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_FLAGS1B4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.Flags1C8"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_FLAGS1C8_OFFSET: usize = 456;
  #[doc = "source-name: AddonScreenInfoChild.Flags1C8"]
  pub unsafe fn base_addon_screen_info_child_flags1c8_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_FLAGS1C8_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.FocusNode"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_FOCUS_NODE_OFFSET: usize = 248;
  #[doc = "source-name: AddonScreenInfoChild.FocusNode"]
  pub unsafe fn base_addon_screen_info_child_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.HUDScaleTableIndex"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_HUD_SCALE_TABLE_INDEX_OFFSET: usize = 461;
  #[doc = "source-name: AddonScreenInfoChild.HUDScaleTableIndex"]
  pub unsafe fn base_addon_screen_info_child_hud_scale_table_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_HUD_SCALE_TABLE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.HideTransitionDuration"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_HIDE_TRANSITION_DURATION_OFFSET: usize = 432;
  #[doc = "source-name: AddonScreenInfoChild.HideTransitionDuration"]
  pub unsafe fn base_addon_screen_info_child_hide_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_HIDE_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.HideTransitionOffsetX"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_HIDE_TRANSITION_OFFSET_X_OFFSET: usize = 476;
  #[doc = "source-name: AddonScreenInfoChild.HideTransitionOffsetX"]
  pub unsafe fn base_addon_screen_info_child_hide_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_HIDE_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.HideTransitionOffsetY"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_HIDE_TRANSITION_OFFSET_Y_OFFSET: usize = 478;
  #[doc = "source-name: AddonScreenInfoChild.HideTransitionOffsetY"]
  pub unsafe fn base_addon_screen_info_child_hide_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_HIDE_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.HideTransitionScale"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_HIDE_TRANSITION_SCALE_OFFSET: usize = 448;
  #[doc = "source-name: AddonScreenInfoChild.HideTransitionScale"]
  pub unsafe fn base_addon_screen_info_child_hide_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_HIDE_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.HostId"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_HOST_ID_OFFSET: usize = 488;
  #[doc = "source-name: AddonScreenInfoChild.HostId"]
  pub unsafe fn base_addon_screen_info_child_host_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_HOST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.HudAnchoringInfoIndex"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_HUD_ANCHORING_INFO_INDEX_OFFSET: usize = 466;
  #[doc = "source-name: AddonScreenInfoChild.HudAnchoringInfoIndex"]
  pub unsafe fn base_addon_screen_info_child_hud_anchoring_info_index_ptr(&self) -> *const i8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_HUD_ANCHORING_INFO_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.Id"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_ID_OFFSET: usize = 484;
  #[doc = "source-name: AddonScreenInfoChild.Id"]
  pub unsafe fn base_addon_screen_info_child_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.NumBlockingAddons"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_NUM_BLOCKING_ADDONS_OFFSET: usize = 441;
  #[doc = "source-name: AddonScreenInfoChild.NumBlockingAddons"]
  pub unsafe fn base_addon_screen_info_child_num_blocking_addons_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_NUM_BLOCKING_ADDONS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.Param"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_PARAM_OFFSET: usize = 424;
  #[doc = "source-name: AddonScreenInfoChild.Param"]
  pub unsafe fn base_addon_screen_info_child_param_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.ParentId"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_PARENT_ID_OFFSET: usize = 486;
  #[doc = "source-name: AddonScreenInfoChild.ParentId"]
  pub unsafe fn base_addon_screen_info_child_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.RootNode"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_ROOT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: AddonScreenInfoChild.RootNode"]
  pub unsafe fn base_addon_screen_info_child_root_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_ROOT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.RootNodeTween"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_ROOT_NODE_TWEEN_OFFSET: usize = 296;
  #[doc = "source-name: AddonScreenInfoChild.RootNodeTween"]
  pub unsafe fn base_addon_screen_info_child_root_node_tween_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkSimpleTween {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_ROOT_NODE_TWEEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.Scale"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_SCALE_OFFSET: usize = 452;
  #[doc = "source-name: AddonScreenInfoChild.Scale"]
  pub unsafe fn base_addon_screen_info_child_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.ScdResourceIndex"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_SCD_RESOURCE_INDEX_OFFSET: usize = 460;
  #[doc = "source-name: AddonScreenInfoChild.ScdResourceIndex"]
  pub unsafe fn base_addon_screen_info_child_scd_resource_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_SCD_RESOURCE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.ShowHideFlags"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_SHOW_HIDE_FLAGS_OFFSET: usize = 494;
  #[doc = "source-name: AddonScreenInfoChild.ShowHideFlags"]
  pub unsafe fn base_addon_screen_info_child_show_hide_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_SHOW_HIDE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.ShowSoundEffectId"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_SHOW_SOUND_EFFECT_ID_OFFSET: usize = 480;
  #[doc = "source-name: AddonScreenInfoChild.ShowSoundEffectId"]
  pub unsafe fn base_addon_screen_info_child_show_sound_effect_id_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_SHOW_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.ShowTransitionDuration"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_SHOW_TRANSITION_DURATION_OFFSET: usize = 428;
  #[doc = "source-name: AddonScreenInfoChild.ShowTransitionDuration"]
  pub unsafe fn base_addon_screen_info_child_show_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_SHOW_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.ShowTransitionOffsetX"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_SHOW_TRANSITION_OFFSET_X_OFFSET: usize = 472;
  #[doc = "source-name: AddonScreenInfoChild.ShowTransitionOffsetX"]
  pub unsafe fn base_addon_screen_info_child_show_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_SHOW_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.ShowTransitionOffsetY"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_SHOW_TRANSITION_OFFSET_Y_OFFSET: usize = 474;
  #[doc = "source-name: AddonScreenInfoChild.ShowTransitionOffsetY"]
  pub unsafe fn base_addon_screen_info_child_show_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_SHOW_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.ShowTransitionScale"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_SHOW_TRANSITION_SCALE_OFFSET: usize = 444;
  #[doc = "source-name: AddonScreenInfoChild.ShowTransitionScale"]
  pub unsafe fn base_addon_screen_info_child_show_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_SHOW_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.UiFlagsHideCount"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_UI_FLAGS_HIDE_COUNT_OFFSET: usize = 442;
  #[doc = "source-name: AddonScreenInfoChild.UiFlagsHideCount"]
  pub unsafe fn base_addon_screen_info_child_ui_flags_hide_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_UI_FLAGS_HIDE_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.UldManager"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_ULD_MANAGER_OFFSET: usize = 40;
  #[doc = "source-name: AddonScreenInfoChild.UldManager"]
  pub unsafe fn base_addon_screen_info_child_uld_manager_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.VirtualTable"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AddonScreenInfoChild.VirtualTable"]
  pub unsafe fn base_addon_screen_info_child_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::addon_screen_info_child_members::AddonScreenInfoChildVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.VisibilityFlags"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_VISIBILITY_FLAGS_OFFSET: usize = 462;
  #[doc = "source-name: AddonScreenInfoChild.VisibilityFlags"]
  pub unsafe fn base_addon_screen_info_child_visibility_flags_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_VISIBILITY_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.WidgetAlignment"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_WIDGET_ALIGNMENT_OFFSET: usize = 184;
  #[doc = "source-name: AddonScreenInfoChild.WidgetAlignment"]
  pub unsafe fn base_addon_screen_info_child_widget_alignment_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkWidgetAlignment {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_WIDGET_ALIGNMENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.WindowCollisionNode"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_WINDOW_COLLISION_NODE_OFFSET: usize = 208;
  #[doc = "source-name: AddonScreenInfoChild.WindowCollisionNode"]
  pub unsafe fn base_addon_screen_info_child_window_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_WINDOW_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.WindowHeaderCollisionNode"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_WINDOW_HEADER_COLLISION_NODE_OFFSET: usize = 216;
  #[doc = "source-name: AddonScreenInfoChild.WindowHeaderCollisionNode"]
  pub unsafe fn base_addon_screen_info_child_window_header_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_WINDOW_HEADER_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.WindowNode"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_WINDOW_NODE_OFFSET: usize = 288;
  #[doc = "source-name: AddonScreenInfoChild.WindowNode"]
  pub unsafe fn base_addon_screen_info_child_window_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_WINDOW_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.X"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_X_OFFSET: usize = 468;
  #[doc = "source-name: AddonScreenInfoChild.X"]
  pub unsafe fn base_addon_screen_info_child_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage {
  #[doc = "source-name: AddonScreenInfoChild.Y"]
  pub const BASE_ADDON_SCREEN_INFO_CHILD_Y_OFFSET: usize = 470;
  #[doc = "source-name: AddonScreenInfoChild.Y"]
  pub unsafe fn base_addon_screen_info_child_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_SCREEN_INFO_CHILD_Y_OFFSET)
      .cast()
  }
}
