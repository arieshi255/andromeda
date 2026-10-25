// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonImage3 {
  pub __storage: [u8; 696]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage"]
  pub const ADDON_IMAGE_OFFSET: usize = 0;
  #[doc = "source-name: AddonImage"]
  pub unsafe fn addon_image(&self) -> crate::native::client::ui::AddonImage {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_IMAGE_OFFSET).cast())
  }
  #[doc = "source-name: AddonImage"]
  pub unsafe fn set_addon_image(&mut self, value: crate::native::client::ui::AddonImage) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADDON_IMAGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::addon_image3_members::AddonImage3VirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::addon_image3_members::AddonImage3VirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.AddonScreenInfoChild"]
  pub const BASE_ADDON_IMAGE_ADDON_SCREEN_INFO_CHILD_OFFSET: usize = 0;
  #[doc = "source-name: AddonImage.AddonScreenInfoChild"]
  pub unsafe fn base_addon_image_addon_screen_info_child_ptr(
    &self
  ) -> *const crate::native::client::ui::AddonScreenInfoChild {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_ADDON_SCREEN_INFO_CHILD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.Alpha"]
  pub const BASE_ADDON_IMAGE_ALPHA_OFFSET: usize = 493;
  #[doc = "source-name: AddonImage.Alpha"]
  pub unsafe fn base_addon_image_alpha_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_ALPHA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.AtkValues"]
  pub const BASE_ADDON_IMAGE_ATK_VALUES_OFFSET: usize = 376;
  #[doc = "source-name: AddonImage.AtkValues"]
  pub unsafe fn base_addon_image_atk_values_ptr(&self) -> *const *mut crate::native::component::gui::AtkValue {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_ATK_VALUES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.AtkValuesCount"]
  pub const BASE_ADDON_IMAGE_ATK_VALUES_COUNT_OFFSET: usize = 482;
  #[doc = "source-name: AddonImage.AtkValuesCount"]
  pub unsafe fn base_addon_image_atk_values_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_ATK_VALUES_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.BlockedParentId"]
  pub const BASE_ADDON_IMAGE_BLOCKED_PARENT_ID_OFFSET: usize = 490;
  #[doc = "source-name: AddonImage.BlockedParentId"]
  pub unsafe fn base_addon_image_blocked_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_BLOCKED_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.CachedAtkValueStrings"]
  pub const BASE_ADDON_IMAGE_CACHED_ATK_VALUE_STRINGS_OFFSET: usize = 384;
  #[doc = "source-name: AddonImage.CachedAtkValueStrings"]
  pub unsafe fn base_addon_image_cached_atk_value_strings_ptr(
    &self
  ) -> *const crate::native::std::StdVector__interopgenerator_runtime_cstringpointer {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_CACHED_ATK_VALUE_STRINGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.CollisionNodeList"]
  pub const BASE_ADDON_IMAGE_COLLISION_NODE_LIST_OFFSET: usize = 496;
  #[doc = "source-name: AddonImage.CollisionNodeList"]
  pub unsafe fn base_addon_image_collision_node_list_ptr(
    &self
  ) -> *const *mut *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_COLLISION_NODE_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.CollisionNodeListCount"]
  pub const BASE_ADDON_IMAGE_COLLISION_NODE_LIST_COUNT_OFFSET: usize = 504;
  #[doc = "source-name: AddonImage.CollisionNodeListCount"]
  pub unsafe fn base_addon_image_collision_node_list_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_COLLISION_NODE_LIST_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.ComponentFocusNode"]
  pub const BASE_ADDON_IMAGE_COMPONENT_FOCUS_NODE_OFFSET: usize = 256;
  #[doc = "source-name: AddonImage.ComponentFocusNode"]
  pub unsafe fn base_addon_image_component_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_COMPONENT_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.CurrentDropDownOwnerNode"]
  pub const BASE_ADDON_IMAGE_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET: usize = 280;
  #[doc = "source-name: AddonImage.CurrentDropDownOwnerNode"]
  pub unsafe fn base_addon_image_current_drop_down_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.CursorNavigationOwnIndex"]
  pub const BASE_ADDON_IMAGE_CURSOR_NAVIGATION_OWN_INDEX_OFFSET: usize = 492;
  #[doc = "source-name: AddonImage.CursorNavigationOwnIndex"]
  pub unsafe fn base_addon_image_cursor_navigation_own_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_CURSOR_NAVIGATION_OWN_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.CursorTarget"]
  pub const BASE_ADDON_IMAGE_CURSOR_TARGET_OFFSET: usize = 240;
  #[doc = "source-name: AddonImage.CursorTarget"]
  pub unsafe fn base_addon_image_cursor_target_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_CURSOR_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.DrawOrderIndex"]
  pub const BASE_ADDON_IMAGE_DRAW_ORDER_INDEX_OFFSET: usize = 464;
  #[doc = "source-name: AddonImage.DrawOrderIndex"]
  pub unsafe fn base_addon_image_draw_order_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_DRAW_ORDER_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.Flags198"]
  pub const BASE_ADDON_IMAGE_FLAGS198_OFFSET: usize = 408;
  #[doc = "source-name: AddonImage.Flags198"]
  pub unsafe fn base_addon_image_flags198_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_FLAGS198_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.Flags1A0"]
  pub const BASE_ADDON_IMAGE_FLAGS1A0_OFFSET: usize = 416;
  #[doc = "source-name: AddonImage.Flags1A0"]
  pub unsafe fn base_addon_image_flags1a0_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_FLAGS1A0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.Flags1A1"]
  pub const BASE_ADDON_IMAGE_FLAGS1A1_OFFSET: usize = 417;
  #[doc = "source-name: AddonImage.Flags1A1"]
  pub unsafe fn base_addon_image_flags1a1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_FLAGS1A1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.Flags1A2"]
  pub const BASE_ADDON_IMAGE_FLAGS1A2_OFFSET: usize = 418;
  #[doc = "source-name: AddonImage.Flags1A2"]
  pub unsafe fn base_addon_image_flags1a2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_FLAGS1A2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.Flags1A3"]
  pub const BASE_ADDON_IMAGE_FLAGS1A3_OFFSET: usize = 419;
  #[doc = "source-name: AddonImage.Flags1A3"]
  pub unsafe fn base_addon_image_flags1a3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_FLAGS1A3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.Flags1A4"]
  pub const BASE_ADDON_IMAGE_FLAGS1A4_OFFSET: usize = 420;
  #[doc = "source-name: AddonImage.Flags1A4"]
  pub unsafe fn base_addon_image_flags1a4_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_FLAGS1A4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.Flags1A5"]
  pub const BASE_ADDON_IMAGE_FLAGS1A5_OFFSET: usize = 421;
  #[doc = "source-name: AddonImage.Flags1A5"]
  pub unsafe fn base_addon_image_flags1a5_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_FLAGS1A5_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.Flags1B4"]
  pub const BASE_ADDON_IMAGE_FLAGS1B4_OFFSET: usize = 436;
  #[doc = "source-name: AddonImage.Flags1B4"]
  pub unsafe fn base_addon_image_flags1b4_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_FLAGS1B4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.Flags1C8"]
  pub const BASE_ADDON_IMAGE_FLAGS1C8_OFFSET: usize = 456;
  #[doc = "source-name: AddonImage.Flags1C8"]
  pub unsafe fn base_addon_image_flags1c8_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_FLAGS1C8_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.FocusNode"]
  pub const BASE_ADDON_IMAGE_FOCUS_NODE_OFFSET: usize = 248;
  #[doc = "source-name: AddonImage.FocusNode"]
  pub unsafe fn base_addon_image_focus_node_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.HUDScaleTableIndex"]
  pub const BASE_ADDON_IMAGE_HUD_SCALE_TABLE_INDEX_OFFSET: usize = 461;
  #[doc = "source-name: AddonImage.HUDScaleTableIndex"]
  pub unsafe fn base_addon_image_hud_scale_table_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_HUD_SCALE_TABLE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.Height"]
  pub const BASE_ADDON_IMAGE_HEIGHT_OFFSET: usize = 680;
  #[doc = "source-name: AddonImage.Height"]
  pub unsafe fn base_addon_image_height_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_HEIGHT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.HideTransitionDuration"]
  pub const BASE_ADDON_IMAGE_HIDE_TRANSITION_DURATION_OFFSET: usize = 432;
  #[doc = "source-name: AddonImage.HideTransitionDuration"]
  pub unsafe fn base_addon_image_hide_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_HIDE_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.HideTransitionOffsetX"]
  pub const BASE_ADDON_IMAGE_HIDE_TRANSITION_OFFSET_X_OFFSET: usize = 476;
  #[doc = "source-name: AddonImage.HideTransitionOffsetX"]
  pub unsafe fn base_addon_image_hide_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_HIDE_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.HideTransitionOffsetY"]
  pub const BASE_ADDON_IMAGE_HIDE_TRANSITION_OFFSET_Y_OFFSET: usize = 478;
  #[doc = "source-name: AddonImage.HideTransitionOffsetY"]
  pub unsafe fn base_addon_image_hide_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_HIDE_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.HideTransitionScale"]
  pub const BASE_ADDON_IMAGE_HIDE_TRANSITION_SCALE_OFFSET: usize = 448;
  #[doc = "source-name: AddonImage.HideTransitionScale"]
  pub unsafe fn base_addon_image_hide_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_HIDE_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.HostId"]
  pub const BASE_ADDON_IMAGE_HOST_ID_OFFSET: usize = 488;
  #[doc = "source-name: AddonImage.HostId"]
  pub unsafe fn base_addon_image_host_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_HOST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.HudAnchoringInfoIndex"]
  pub const BASE_ADDON_IMAGE_HUD_ANCHORING_INFO_INDEX_OFFSET: usize = 466;
  #[doc = "source-name: AddonImage.HudAnchoringInfoIndex"]
  pub unsafe fn base_addon_image_hud_anchoring_info_index_ptr(&self) -> *const i8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_HUD_ANCHORING_INFO_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.Id"]
  pub const BASE_ADDON_IMAGE_ID_OFFSET: usize = 484;
  #[doc = "source-name: AddonImage.Id"]
  pub unsafe fn base_addon_image_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.ImageNode"]
  pub const BASE_ADDON_IMAGE_IMAGE_NODE_OFFSET: usize = 664;
  #[doc = "source-name: AddonImage.ImageNode"]
  pub unsafe fn base_addon_image_image_node_ptr(&self) -> *const *mut crate::native::component::gui::AtkImageNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_IMAGE_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.NumBlockingAddons"]
  pub const BASE_ADDON_IMAGE_NUM_BLOCKING_ADDONS_OFFSET: usize = 441;
  #[doc = "source-name: AddonImage.NumBlockingAddons"]
  pub unsafe fn base_addon_image_num_blocking_addons_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_NUM_BLOCKING_ADDONS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.Param"]
  pub const BASE_ADDON_IMAGE_PARAM_OFFSET: usize = 424;
  #[doc = "source-name: AddonImage.Param"]
  pub unsafe fn base_addon_image_param_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.ParentId"]
  pub const BASE_ADDON_IMAGE_PARENT_ID_OFFSET: usize = 486;
  #[doc = "source-name: AddonImage.ParentId"]
  pub unsafe fn base_addon_image_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.ResNode1"]
  pub const BASE_ADDON_IMAGE_RES_NODE1_OFFSET: usize = 648;
  #[doc = "source-name: AddonImage.ResNode1"]
  pub unsafe fn base_addon_image_res_node1_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_RES_NODE1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.ResNode2"]
  pub const BASE_ADDON_IMAGE_RES_NODE2_OFFSET: usize = 656;
  #[doc = "source-name: AddonImage.ResNode2"]
  pub unsafe fn base_addon_image_res_node2_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_RES_NODE2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.RootNode"]
  pub const BASE_ADDON_IMAGE_ROOT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: AddonImage.RootNode"]
  pub unsafe fn base_addon_image_root_node_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_ROOT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.RootNodeTween"]
  pub const BASE_ADDON_IMAGE_ROOT_NODE_TWEEN_OFFSET: usize = 296;
  #[doc = "source-name: AddonImage.RootNodeTween"]
  pub unsafe fn base_addon_image_root_node_tween_ptr(&self) -> *const crate::native::component::gui::AtkSimpleTween {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_ROOT_NODE_TWEEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.Scale"]
  pub const BASE_ADDON_IMAGE_SCALE_OFFSET: usize = 452;
  #[doc = "source-name: AddonImage.Scale"]
  pub unsafe fn base_addon_image_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.ScdResourceIndex"]
  pub const BASE_ADDON_IMAGE_SCD_RESOURCE_INDEX_OFFSET: usize = 460;
  #[doc = "source-name: AddonImage.ScdResourceIndex"]
  pub unsafe fn base_addon_image_scd_resource_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_SCD_RESOURCE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.ShowHideFlags"]
  pub const BASE_ADDON_IMAGE_SHOW_HIDE_FLAGS_OFFSET: usize = 494;
  #[doc = "source-name: AddonImage.ShowHideFlags"]
  pub unsafe fn base_addon_image_show_hide_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_SHOW_HIDE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.ShowSoundEffectId"]
  pub const BASE_ADDON_IMAGE_SHOW_SOUND_EFFECT_ID_OFFSET: usize = 480;
  #[doc = "source-name: AddonImage.ShowSoundEffectId"]
  pub unsafe fn base_addon_image_show_sound_effect_id_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_SHOW_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.ShowTransitionDuration"]
  pub const BASE_ADDON_IMAGE_SHOW_TRANSITION_DURATION_OFFSET: usize = 428;
  #[doc = "source-name: AddonImage.ShowTransitionDuration"]
  pub unsafe fn base_addon_image_show_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_SHOW_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.ShowTransitionOffsetX"]
  pub const BASE_ADDON_IMAGE_SHOW_TRANSITION_OFFSET_X_OFFSET: usize = 472;
  #[doc = "source-name: AddonImage.ShowTransitionOffsetX"]
  pub unsafe fn base_addon_image_show_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_SHOW_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.ShowTransitionOffsetY"]
  pub const BASE_ADDON_IMAGE_SHOW_TRANSITION_OFFSET_Y_OFFSET: usize = 474;
  #[doc = "source-name: AddonImage.ShowTransitionOffsetY"]
  pub unsafe fn base_addon_image_show_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_SHOW_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.ShowTransitionScale"]
  pub const BASE_ADDON_IMAGE_SHOW_TRANSITION_SCALE_OFFSET: usize = 444;
  #[doc = "source-name: AddonImage.ShowTransitionScale"]
  pub unsafe fn base_addon_image_show_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_SHOW_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.UiFlagsHideCount"]
  pub const BASE_ADDON_IMAGE_UI_FLAGS_HIDE_COUNT_OFFSET: usize = 442;
  #[doc = "source-name: AddonImage.UiFlagsHideCount"]
  pub unsafe fn base_addon_image_ui_flags_hide_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_UI_FLAGS_HIDE_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.UldManager"]
  pub const BASE_ADDON_IMAGE_ULD_MANAGER_OFFSET: usize = 40;
  #[doc = "source-name: AddonImage.UldManager"]
  pub unsafe fn base_addon_image_uld_manager_ptr(&self) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.VirtualTable"]
  pub const BASE_ADDON_IMAGE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AddonImage.VirtualTable"]
  pub unsafe fn base_addon_image_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::addon_image_members::AddonImageVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.VisibilityFlags"]
  pub const BASE_ADDON_IMAGE_VISIBILITY_FLAGS_OFFSET: usize = 462;
  #[doc = "source-name: AddonImage.VisibilityFlags"]
  pub unsafe fn base_addon_image_visibility_flags_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_VISIBILITY_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.WidgetAlignment"]
  pub const BASE_ADDON_IMAGE_WIDGET_ALIGNMENT_OFFSET: usize = 184;
  #[doc = "source-name: AddonImage.WidgetAlignment"]
  pub unsafe fn base_addon_image_widget_alignment_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkWidgetAlignment {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_WIDGET_ALIGNMENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.Width"]
  pub const BASE_ADDON_IMAGE_WIDTH_OFFSET: usize = 676;
  #[doc = "source-name: AddonImage.Width"]
  pub unsafe fn base_addon_image_width_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_WIDTH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.WindowCollisionNode"]
  pub const BASE_ADDON_IMAGE_WINDOW_COLLISION_NODE_OFFSET: usize = 208;
  #[doc = "source-name: AddonImage.WindowCollisionNode"]
  pub unsafe fn base_addon_image_window_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_WINDOW_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.WindowHeaderCollisionNode"]
  pub const BASE_ADDON_IMAGE_WINDOW_HEADER_COLLISION_NODE_OFFSET: usize = 216;
  #[doc = "source-name: AddonImage.WindowHeaderCollisionNode"]
  pub unsafe fn base_addon_image_window_header_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_WINDOW_HEADER_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.WindowNode"]
  pub const BASE_ADDON_IMAGE_WINDOW_NODE_OFFSET: usize = 288;
  #[doc = "source-name: AddonImage.WindowNode"]
  pub unsafe fn base_addon_image_window_node_ptr(&self) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_WINDOW_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.X"]
  pub const BASE_ADDON_IMAGE_X_OFFSET: usize = 468;
  #[doc = "source-name: AddonImage.X"]
  pub unsafe fn base_addon_image_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonImage3 {
  #[doc = "source-name: AddonImage.Y"]
  pub const BASE_ADDON_IMAGE_Y_OFFSET: usize = 470;
  #[doc = "source-name: AddonImage.Y"]
  pub unsafe fn base_addon_image_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_IMAGE_Y_OFFSET)
      .cast()
  }
}
