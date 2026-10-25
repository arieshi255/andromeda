// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonMiragePrismExecute {
  pub __storage: [u8; 672]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase"]
  pub const ADDON_MIRAGE_PRISM_DIALOG_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AddonMiragePrismDialogBase"]
  pub unsafe fn addon_mirage_prism_dialog_base(&self) -> crate::native::client::ui::AddonMiragePrismDialogBase {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ADDON_MIRAGE_PRISM_DIALOG_BASE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AddonMiragePrismDialogBase"]
  pub unsafe fn set_addon_mirage_prism_dialog_base(
    &mut self,
    value: crate::native::client::ui::AddonMiragePrismDialogBase
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ADDON_MIRAGE_PRISM_DIALOG_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::addon_mirage_prism_execute_members::AddonMiragePrismExecuteVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::addon_mirage_prism_execute_members::AddonMiragePrismExecuteVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.Alpha"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_ALPHA_OFFSET: usize = 493;
  #[doc = "source-name: AddonMiragePrismDialogBase.Alpha"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_alpha_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_ALPHA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.AtkUnitBase"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_ATK_UNIT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AddonMiragePrismDialogBase.AtkUnitBase"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_atk_unit_base_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_ATK_UNIT_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.AtkValues"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_ATK_VALUES_OFFSET: usize = 376;
  #[doc = "source-name: AddonMiragePrismDialogBase.AtkValues"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_atk_values_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkValue {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_ATK_VALUES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.AtkValuesCount"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_ATK_VALUES_COUNT_OFFSET: usize = 482;
  #[doc = "source-name: AddonMiragePrismDialogBase.AtkValuesCount"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_atk_values_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_ATK_VALUES_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.BlockedParentId"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_BLOCKED_PARENT_ID_OFFSET: usize = 490;
  #[doc = "source-name: AddonMiragePrismDialogBase.BlockedParentId"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_blocked_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_BLOCKED_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.CachedAtkValueStrings"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_CACHED_ATK_VALUE_STRINGS_OFFSET: usize = 384;
  #[doc = "source-name: AddonMiragePrismDialogBase.CachedAtkValueStrings"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_cached_atk_value_strings_ptr(
    &self
  ) -> *const crate::native::std::StdVector__interopgenerator_runtime_cstringpointer {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_CACHED_ATK_VALUE_STRINGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.CollisionNodeList"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_COLLISION_NODE_LIST_OFFSET: usize = 496;
  #[doc = "source-name: AddonMiragePrismDialogBase.CollisionNodeList"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_collision_node_list_ptr(
    &self
  ) -> *const *mut *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_COLLISION_NODE_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.CollisionNodeListCount"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_COLLISION_NODE_LIST_COUNT_OFFSET: usize = 504;
  #[doc = "source-name: AddonMiragePrismDialogBase.CollisionNodeListCount"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_collision_node_list_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_COLLISION_NODE_LIST_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.ComponentFocusNode"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_COMPONENT_FOCUS_NODE_OFFSET: usize = 256;
  #[doc = "source-name: AddonMiragePrismDialogBase.ComponentFocusNode"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_component_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_COMPONENT_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.CurrentDropDownOwnerNode"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET: usize = 280;
  #[doc = "source-name: AddonMiragePrismDialogBase.CurrentDropDownOwnerNode"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_current_drop_down_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.CursorNavigationOwnIndex"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_CURSOR_NAVIGATION_OWN_INDEX_OFFSET: usize = 492;
  #[doc = "source-name: AddonMiragePrismDialogBase.CursorNavigationOwnIndex"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_cursor_navigation_own_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_CURSOR_NAVIGATION_OWN_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.CursorTarget"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_CURSOR_TARGET_OFFSET: usize = 240;
  #[doc = "source-name: AddonMiragePrismDialogBase.CursorTarget"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_cursor_target_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_CURSOR_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.DrawOrderIndex"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_DRAW_ORDER_INDEX_OFFSET: usize = 464;
  #[doc = "source-name: AddonMiragePrismDialogBase.DrawOrderIndex"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_draw_order_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_DRAW_ORDER_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags198"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS198_OFFSET: usize = 408;
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags198"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_flags198_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS198_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags1A0"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS1A0_OFFSET: usize = 416;
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags1A0"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_flags1a0_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS1A0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags1A1"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS1A1_OFFSET: usize = 417;
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags1A1"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_flags1a1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS1A1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags1A2"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS1A2_OFFSET: usize = 418;
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags1A2"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_flags1a2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS1A2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags1A3"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS1A3_OFFSET: usize = 419;
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags1A3"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_flags1a3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS1A3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags1A4"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS1A4_OFFSET: usize = 420;
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags1A4"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_flags1a4_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS1A4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags1A5"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS1A5_OFFSET: usize = 421;
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags1A5"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_flags1a5_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS1A5_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags1B4"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS1B4_OFFSET: usize = 436;
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags1B4"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_flags1b4_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS1B4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags1C8"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS1C8_OFFSET: usize = 456;
  #[doc = "source-name: AddonMiragePrismDialogBase.Flags1C8"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_flags1c8_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FLAGS1C8_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.FocusNode"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FOCUS_NODE_OFFSET: usize = 248;
  #[doc = "source-name: AddonMiragePrismDialogBase.FocusNode"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.HUDScaleTableIndex"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_HUD_SCALE_TABLE_INDEX_OFFSET: usize = 461;
  #[doc = "source-name: AddonMiragePrismDialogBase.HUDScaleTableIndex"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_hud_scale_table_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_HUD_SCALE_TABLE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.HideTransitionDuration"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_HIDE_TRANSITION_DURATION_OFFSET: usize = 432;
  #[doc = "source-name: AddonMiragePrismDialogBase.HideTransitionDuration"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_hide_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_HIDE_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.HideTransitionOffsetX"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_HIDE_TRANSITION_OFFSET_X_OFFSET: usize = 476;
  #[doc = "source-name: AddonMiragePrismDialogBase.HideTransitionOffsetX"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_hide_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_HIDE_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.HideTransitionOffsetY"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_HIDE_TRANSITION_OFFSET_Y_OFFSET: usize = 478;
  #[doc = "source-name: AddonMiragePrismDialogBase.HideTransitionOffsetY"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_hide_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_HIDE_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.HideTransitionScale"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_HIDE_TRANSITION_SCALE_OFFSET: usize = 448;
  #[doc = "source-name: AddonMiragePrismDialogBase.HideTransitionScale"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_hide_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_HIDE_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.HostId"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_HOST_ID_OFFSET: usize = 488;
  #[doc = "source-name: AddonMiragePrismDialogBase.HostId"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_host_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_HOST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.HudAnchoringInfoIndex"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_HUD_ANCHORING_INFO_INDEX_OFFSET: usize = 466;
  #[doc = "source-name: AddonMiragePrismDialogBase.HudAnchoringInfoIndex"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_hud_anchoring_info_index_ptr(&self) -> *const i8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_HUD_ANCHORING_INFO_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.Id"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_ID_OFFSET: usize = 484;
  #[doc = "source-name: AddonMiragePrismDialogBase.Id"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.NumBlockingAddons"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_NUM_BLOCKING_ADDONS_OFFSET: usize = 441;
  #[doc = "source-name: AddonMiragePrismDialogBase.NumBlockingAddons"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_num_blocking_addons_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_NUM_BLOCKING_ADDONS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.Param"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_PARAM_OFFSET: usize = 424;
  #[doc = "source-name: AddonMiragePrismDialogBase.Param"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_param_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.ParentId"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_PARENT_ID_OFFSET: usize = 486;
  #[doc = "source-name: AddonMiragePrismDialogBase.ParentId"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.RootNode"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_ROOT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: AddonMiragePrismDialogBase.RootNode"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_root_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_ROOT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.RootNodeTween"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_ROOT_NODE_TWEEN_OFFSET: usize = 296;
  #[doc = "source-name: AddonMiragePrismDialogBase.RootNodeTween"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_root_node_tween_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkSimpleTween {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_ROOT_NODE_TWEEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.Scale"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_SCALE_OFFSET: usize = 452;
  #[doc = "source-name: AddonMiragePrismDialogBase.Scale"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.ScdResourceIndex"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_SCD_RESOURCE_INDEX_OFFSET: usize = 460;
  #[doc = "source-name: AddonMiragePrismDialogBase.ScdResourceIndex"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_scd_resource_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_SCD_RESOURCE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.ShowHideFlags"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_SHOW_HIDE_FLAGS_OFFSET: usize = 494;
  #[doc = "source-name: AddonMiragePrismDialogBase.ShowHideFlags"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_show_hide_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_SHOW_HIDE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.ShowSoundEffectId"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_SHOW_SOUND_EFFECT_ID_OFFSET: usize = 480;
  #[doc = "source-name: AddonMiragePrismDialogBase.ShowSoundEffectId"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_show_sound_effect_id_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_SHOW_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.ShowTransitionDuration"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_SHOW_TRANSITION_DURATION_OFFSET: usize = 428;
  #[doc = "source-name: AddonMiragePrismDialogBase.ShowTransitionDuration"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_show_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_SHOW_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.ShowTransitionOffsetX"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_SHOW_TRANSITION_OFFSET_X_OFFSET: usize = 472;
  #[doc = "source-name: AddonMiragePrismDialogBase.ShowTransitionOffsetX"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_show_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_SHOW_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.ShowTransitionOffsetY"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_SHOW_TRANSITION_OFFSET_Y_OFFSET: usize = 474;
  #[doc = "source-name: AddonMiragePrismDialogBase.ShowTransitionOffsetY"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_show_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_SHOW_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.ShowTransitionScale"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_SHOW_TRANSITION_SCALE_OFFSET: usize = 444;
  #[doc = "source-name: AddonMiragePrismDialogBase.ShowTransitionScale"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_show_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_SHOW_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.UiFlagsHideCount"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_UI_FLAGS_HIDE_COUNT_OFFSET: usize = 442;
  #[doc = "source-name: AddonMiragePrismDialogBase.UiFlagsHideCount"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_ui_flags_hide_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_UI_FLAGS_HIDE_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.UldManager"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_ULD_MANAGER_OFFSET: usize = 40;
  #[doc = "source-name: AddonMiragePrismDialogBase.UldManager"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_uld_manager_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.Unk238"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_UNK238_OFFSET: usize = 568;
  #[doc = "source-name: AddonMiragePrismDialogBase.Unk238"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_unk238_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_UNK238_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.VirtualTable"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AddonMiragePrismDialogBase.VirtualTable"]  pub unsafe fn base_addon_mirage_prism_dialog_base_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::addon_mirage_prism_dialog_base_members::AddonMiragePrismDialogBaseVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.VisibilityFlags"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_VISIBILITY_FLAGS_OFFSET: usize = 462;
  #[doc = "source-name: AddonMiragePrismDialogBase.VisibilityFlags"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_visibility_flags_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_VISIBILITY_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.WidgetAlignment"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_WIDGET_ALIGNMENT_OFFSET: usize = 184;
  #[doc = "source-name: AddonMiragePrismDialogBase.WidgetAlignment"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_widget_alignment_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkWidgetAlignment {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_WIDGET_ALIGNMENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.WindowCollisionNode"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_WINDOW_COLLISION_NODE_OFFSET: usize = 208;
  #[doc = "source-name: AddonMiragePrismDialogBase.WindowCollisionNode"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_window_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_WINDOW_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.WindowHeaderCollisionNode"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_WINDOW_HEADER_COLLISION_NODE_OFFSET: usize = 216;
  #[doc = "source-name: AddonMiragePrismDialogBase.WindowHeaderCollisionNode"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_window_header_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_WINDOW_HEADER_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.WindowNode"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_WINDOW_NODE_OFFSET: usize = 288;
  #[doc = "source-name: AddonMiragePrismDialogBase.WindowNode"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_window_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_WINDOW_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.X"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_X_OFFSET: usize = 468;
  #[doc = "source-name: AddonMiragePrismDialogBase.X"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonMiragePrismExecute {
  #[doc = "source-name: AddonMiragePrismDialogBase.Y"]
  pub const BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_Y_OFFSET: usize = 470;
  #[doc = "source-name: AddonMiragePrismDialogBase.Y"]
  pub unsafe fn base_addon_mirage_prism_dialog_base_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_MIRAGE_PRISM_DIALOG_BASE_Y_OFFSET)
      .cast()
  }
}
