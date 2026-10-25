// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkUnitBase {
  pub __storage: [u8; 568]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: AddonParamUnknown1"]
  pub const ADDON_PARAM_UNKNOWN1_OFFSET: usize = 440;
  #[doc = "source-name: AddonParamUnknown1"]
  pub unsafe fn addon_param_unknown1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_PARAM_UNKNOWN1_OFFSET).cast())
  }
  #[doc = "source-name: AddonParamUnknown1"]
  pub unsafe fn set_addon_param_unknown1(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ADDON_PARAM_UNKNOWN1_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: Alpha"]
  pub const ALPHA_OFFSET: usize = 493;
  #[doc = "source-name: Alpha"]
  pub unsafe fn alpha(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ALPHA_OFFSET).cast())
  }
  #[doc = "source-name: Alpha"]
  pub unsafe fn set_alpha(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ALPHA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: AtkEventListener"]
  pub const ATK_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventListener"]
  pub unsafe fn atk_event_listener(&self) -> crate::native::component::gui::AtkEventListener {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EVENT_LISTENER_OFFSET).cast())
  }
  #[doc = "source-name: AtkEventListener"]
  pub unsafe fn set_atk_event_listener(&mut self, value: crate::native::component::gui::AtkEventListener) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_EVENT_LISTENER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: AtkValues"]
  pub const ATK_VALUES_OFFSET: usize = 376;
  #[doc = "source-name: AtkValues"]
  pub unsafe fn atk_values(&self) -> *mut crate::native::component::gui::AtkValue {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_VALUES_OFFSET).cast())
  }
  #[doc = "source-name: AtkValues"]
  pub unsafe fn set_atk_values(&mut self, value: *mut crate::native::component::gui::AtkValue) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATK_VALUES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: AtkValuesCount"]
  pub const ATK_VALUES_COUNT_OFFSET: usize = 482;
  #[doc = "source-name: AtkValuesCount"]
  pub unsafe fn atk_values_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_VALUES_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: AtkValuesCount"]
  pub unsafe fn set_atk_values_count(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_VALUES_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: BlockedParentId"]
  pub const BLOCKED_PARENT_ID_OFFSET: usize = 490;
  #[doc = "source-name: BlockedParentId"]
  pub unsafe fn blocked_parent_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BLOCKED_PARENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: BlockedParentId"]
  pub unsafe fn set_blocked_parent_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BLOCKED_PARENT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: CachedAtkValueStrings"]
  pub const CACHED_ATK_VALUE_STRINGS_OFFSET: usize = 384;
  #[doc = "source-name: CachedAtkValueStrings"]
  pub unsafe fn cached_atk_value_strings(
    &self
  ) -> crate::native::std::StdVector__interopgenerator_runtime_cstringpointer {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CACHED_ATK_VALUE_STRINGS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CachedAtkValueStrings"]
  pub unsafe fn set_cached_atk_value_strings(
    &mut self,
    value: crate::native::std::StdVector__interopgenerator_runtime_cstringpointer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CACHED_ATK_VALUE_STRINGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: CollisionNodeList"]
  pub const COLLISION_NODE_LIST_OFFSET: usize = 496;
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
impl AtkUnitBase {
  #[doc = "source-name: CollisionNodeListCount"]
  pub const COLLISION_NODE_LIST_COUNT_OFFSET: usize = 504;
  #[doc = "source-name: CollisionNodeListCount"]
  pub unsafe fn collision_node_list_count(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::COLLISION_NODE_LIST_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CollisionNodeListCount"]
  pub unsafe fn set_collision_node_list_count(&mut self, value: u32) {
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
impl AtkUnitBase {
  #[doc = "source-name: ComponentFocusNode"]
  pub const COMPONENT_FOCUS_NODE_OFFSET: usize = 256;
  #[doc = "source-name: ComponentFocusNode"]
  pub unsafe fn component_focus_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPONENT_FOCUS_NODE_OFFSET).cast())
  }
  #[doc = "source-name: ComponentFocusNode"]
  pub unsafe fn set_component_focus_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COMPONENT_FOCUS_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: CurrentDropDownOwnerNode"]
  pub const CURRENT_DROP_DOWN_OWNER_NODE_OFFSET: usize = 280;
  #[doc = "source-name: CurrentDropDownOwnerNode"]
  pub unsafe fn current_drop_down_owner_node(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_DROP_DOWN_OWNER_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentDropDownOwnerNode"]
  pub unsafe fn set_current_drop_down_owner_node(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentNode
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_DROP_DOWN_OWNER_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: CursorNavigationOwnIndex"]
  pub const CURSOR_NAVIGATION_OWN_INDEX_OFFSET: usize = 492;
  #[doc = "source-name: CursorNavigationOwnIndex"]
  pub unsafe fn cursor_navigation_own_index(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURSOR_NAVIGATION_OWN_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CursorNavigationOwnIndex"]
  pub unsafe fn set_cursor_navigation_own_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURSOR_NAVIGATION_OWN_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: CursorTarget"]
  pub const CURSOR_TARGET_OFFSET: usize = 240;
  #[doc = "source-name: CursorTarget"]
  pub unsafe fn cursor_target(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURSOR_TARGET_OFFSET).cast())
  }
  #[doc = "source-name: CursorTarget"]
  pub unsafe fn set_cursor_target(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURSOR_TARGET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: DrawOrderIndex"]
  pub const DRAW_ORDER_INDEX_OFFSET: usize = 464;
  #[doc = "source-name: DrawOrderIndex"]
  pub unsafe fn draw_order_index(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAW_ORDER_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: DrawOrderIndex"]
  pub unsafe fn set_draw_order_index(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DRAW_ORDER_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: Flags198"]
  pub const FLAGS198_OFFSET: usize = 408;
  #[doc = "source-name: Flags198"]
  pub unsafe fn flags198(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS198_OFFSET).cast())
  }
  #[doc = "source-name: Flags198"]
  pub unsafe fn set_flags198(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS198_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: Flags1A0"]
  pub const FLAGS1A0_OFFSET: usize = 416;
  #[doc = "source-name: Flags1A0"]
  pub unsafe fn flags1a0(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS1A0_OFFSET).cast())
  }
  #[doc = "source-name: Flags1A0"]
  pub unsafe fn set_flags1a0(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS1A0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: Flags1A1"]
  pub const FLAGS1A1_OFFSET: usize = 417;
  #[doc = "source-name: Flags1A1"]
  pub unsafe fn flags1a1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS1A1_OFFSET).cast())
  }
  #[doc = "source-name: Flags1A1"]
  pub unsafe fn set_flags1a1(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS1A1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: Flags1A2"]
  pub const FLAGS1A2_OFFSET: usize = 418;
  #[doc = "source-name: Flags1A2"]
  pub unsafe fn flags1a2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS1A2_OFFSET).cast())
  }
  #[doc = "source-name: Flags1A2"]
  pub unsafe fn set_flags1a2(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS1A2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: Flags1A3"]
  pub const FLAGS1A3_OFFSET: usize = 419;
  #[doc = "source-name: Flags1A3"]
  pub unsafe fn flags1a3(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS1A3_OFFSET).cast())
  }
  #[doc = "source-name: Flags1A3"]
  pub unsafe fn set_flags1a3(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS1A3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: Flags1A4"]
  pub const FLAGS1A4_OFFSET: usize = 420;
  #[doc = "source-name: Flags1A4"]
  pub unsafe fn flags1a4(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS1A4_OFFSET).cast())
  }
  #[doc = "source-name: Flags1A4"]
  pub unsafe fn set_flags1a4(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS1A4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: Flags1A5"]
  pub const FLAGS1A5_OFFSET: usize = 421;
  #[doc = "source-name: Flags1A5"]
  pub unsafe fn flags1a5(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS1A5_OFFSET).cast())
  }
  #[doc = "source-name: Flags1A5"]
  pub unsafe fn set_flags1a5(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS1A5_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: Flags1B4"]
  pub const FLAGS1B4_OFFSET: usize = 436;
  #[doc = "source-name: Flags1B4"]
  pub unsafe fn flags1b4(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS1B4_OFFSET).cast())
  }
  #[doc = "source-name: Flags1B4"]
  pub unsafe fn set_flags1b4(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS1B4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: Flags1C8"]
  pub const FLAGS1C8_OFFSET: usize = 456;
  #[doc = "source-name: Flags1C8"]
  pub unsafe fn flags1c8(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS1C8_OFFSET).cast())
  }
  #[doc = "source-name: Flags1C8"]
  pub unsafe fn set_flags1c8(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS1C8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: FocusNode"]
  pub const FOCUS_NODE_OFFSET: usize = 248;
  #[doc = "source-name: FocusNode"]
  pub unsafe fn focus_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FOCUS_NODE_OFFSET).cast())
  }
  #[doc = "source-name: FocusNode"]
  pub unsafe fn set_focus_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FOCUS_NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: HUDScaleTableIndex"]
  pub const HUD_SCALE_TABLE_INDEX_OFFSET: usize = 461;
  #[doc = "source-name: HUDScaleTableIndex"]
  pub unsafe fn hud_scale_table_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HUD_SCALE_TABLE_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: HUDScaleTableIndex"]
  pub unsafe fn set_hud_scale_table_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HUD_SCALE_TABLE_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: HideTransitionDuration"]
  pub const HIDE_TRANSITION_DURATION_OFFSET: usize = 432;
  #[doc = "source-name: HideTransitionDuration"]
  pub unsafe fn hide_transition_duration(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HIDE_TRANSITION_DURATION_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HideTransitionDuration"]
  pub unsafe fn set_hide_transition_duration(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HIDE_TRANSITION_DURATION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: HideTransitionOffsetX"]
  pub const HIDE_TRANSITION_OFFSET_X_OFFSET: usize = 476;
  #[doc = "source-name: HideTransitionOffsetX"]
  pub unsafe fn hide_transition_offset_x(&self) -> i16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HIDE_TRANSITION_OFFSET_X_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HideTransitionOffsetX"]
  pub unsafe fn set_hide_transition_offset_x(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HIDE_TRANSITION_OFFSET_X_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: HideTransitionOffsetY"]
  pub const HIDE_TRANSITION_OFFSET_Y_OFFSET: usize = 478;
  #[doc = "source-name: HideTransitionOffsetY"]
  pub unsafe fn hide_transition_offset_y(&self) -> i16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HIDE_TRANSITION_OFFSET_Y_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HideTransitionOffsetY"]
  pub unsafe fn set_hide_transition_offset_y(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HIDE_TRANSITION_OFFSET_Y_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: HideTransitionScale"]
  pub const HIDE_TRANSITION_SCALE_OFFSET: usize = 448;
  #[doc = "source-name: HideTransitionScale"]
  pub unsafe fn hide_transition_scale(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HIDE_TRANSITION_SCALE_OFFSET).cast())
  }
  #[doc = "source-name: HideTransitionScale"]
  pub unsafe fn set_hide_transition_scale(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HIDE_TRANSITION_SCALE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: HostId"]
  pub const HOST_ID_OFFSET: usize = 488;
  #[doc = "source-name: HostId"]
  pub unsafe fn host_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOST_ID_OFFSET).cast())
  }
  #[doc = "source-name: HostId"]
  pub unsafe fn set_host_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HOST_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: HudAnchoringInfoIndex"]
  pub const HUD_ANCHORING_INFO_INDEX_OFFSET: usize = 466;
  #[doc = "source-name: HudAnchoringInfoIndex"]
  pub unsafe fn hud_anchoring_info_index(&self) -> i8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HUD_ANCHORING_INFO_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HudAnchoringInfoIndex"]
  pub unsafe fn set_hud_anchoring_info_index(&mut self, value: i8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HUD_ANCHORING_INFO_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: Id"]
  pub const ID_OFFSET: usize = 484;
  #[doc = "source-name: Id"]
  pub unsafe fn id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ID_OFFSET).cast())
  }
  #[doc = "source-name: Id"]
  pub unsafe fn set_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: NumBlockingAddons"]
  pub const NUM_BLOCKING_ADDONS_OFFSET: usize = 441;
  #[doc = "source-name: NumBlockingAddons"]
  pub unsafe fn num_blocking_addons(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_BLOCKING_ADDONS_OFFSET).cast())
  }
  #[doc = "source-name: NumBlockingAddons"]
  pub unsafe fn set_num_blocking_addons(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUM_BLOCKING_ADDONS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: Param"]
  pub const PARAM_OFFSET: usize = 424;
  #[doc = "source-name: Param"]
  pub unsafe fn param(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARAM_OFFSET).cast())
  }
  #[doc = "source-name: Param"]
  pub unsafe fn set_param(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PARAM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: ParentId"]
  pub const PARENT_ID_OFFSET: usize = 486;
  #[doc = "source-name: ParentId"]
  pub unsafe fn parent_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: ParentId"]
  pub unsafe fn set_parent_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PARENT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: RootNode"]
  pub const ROOT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: RootNode"]
  pub unsafe fn root_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROOT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: RootNode"]
  pub unsafe fn set_root_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROOT_NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: RootNodeTween"]
  pub const ROOT_NODE_TWEEN_OFFSET: usize = 296;
  #[doc = "source-name: RootNodeTween"]
  pub unsafe fn root_node_tween(&self) -> crate::native::component::gui::AtkSimpleTween {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROOT_NODE_TWEEN_OFFSET).cast())
  }
  #[doc = "source-name: RootNodeTween"]
  pub unsafe fn set_root_node_tween(&mut self, value: crate::native::component::gui::AtkSimpleTween) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ROOT_NODE_TWEEN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: Scale"]
  pub const SCALE_OFFSET: usize = 452;
  #[doc = "source-name: Scale"]
  pub unsafe fn scale(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCALE_OFFSET).cast())
  }
  #[doc = "source-name: Scale"]
  pub unsafe fn set_scale(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCALE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: ScdResourceIndex"]
  pub const SCD_RESOURCE_INDEX_OFFSET: usize = 460;
  #[doc = "source-name: ScdResourceIndex"]
  pub unsafe fn scd_resource_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCD_RESOURCE_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ScdResourceIndex"]
  pub unsafe fn set_scd_resource_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCD_RESOURCE_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: ShowHideFlags"]
  pub const SHOW_HIDE_FLAGS_OFFSET: usize = 494;
  #[doc = "source-name: ShowHideFlags"]
  pub unsafe fn show_hide_flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOW_HIDE_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: ShowHideFlags"]
  pub unsafe fn set_show_hide_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHOW_HIDE_FLAGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: ShowSoundEffectId"]
  pub const SHOW_SOUND_EFFECT_ID_OFFSET: usize = 480;
  #[doc = "source-name: ShowSoundEffectId"]
  pub unsafe fn show_sound_effect_id(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOW_SOUND_EFFECT_ID_OFFSET).cast())
  }
  #[doc = "source-name: ShowSoundEffectId"]
  pub unsafe fn set_show_sound_effect_id(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOW_SOUND_EFFECT_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: ShowTransitionDuration"]
  pub const SHOW_TRANSITION_DURATION_OFFSET: usize = 428;
  #[doc = "source-name: ShowTransitionDuration"]
  pub unsafe fn show_transition_duration(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SHOW_TRANSITION_DURATION_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ShowTransitionDuration"]
  pub unsafe fn set_show_transition_duration(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOW_TRANSITION_DURATION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: ShowTransitionOffsetX"]
  pub const SHOW_TRANSITION_OFFSET_X_OFFSET: usize = 472;
  #[doc = "source-name: ShowTransitionOffsetX"]
  pub unsafe fn show_transition_offset_x(&self) -> i16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SHOW_TRANSITION_OFFSET_X_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ShowTransitionOffsetX"]
  pub unsafe fn set_show_transition_offset_x(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOW_TRANSITION_OFFSET_X_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: ShowTransitionOffsetY"]
  pub const SHOW_TRANSITION_OFFSET_Y_OFFSET: usize = 474;
  #[doc = "source-name: ShowTransitionOffsetY"]
  pub unsafe fn show_transition_offset_y(&self) -> i16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SHOW_TRANSITION_OFFSET_Y_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ShowTransitionOffsetY"]
  pub unsafe fn set_show_transition_offset_y(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOW_TRANSITION_OFFSET_Y_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: ShowTransitionScale"]
  pub const SHOW_TRANSITION_SCALE_OFFSET: usize = 444;
  #[doc = "source-name: ShowTransitionScale"]
  pub unsafe fn show_transition_scale(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOW_TRANSITION_SCALE_OFFSET).cast())
  }
  #[doc = "source-name: ShowTransitionScale"]
  pub unsafe fn set_show_transition_scale(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOW_TRANSITION_SCALE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: UiFlagsHideCount"]
  pub const UI_FLAGS_HIDE_COUNT_OFFSET: usize = 442;
  #[doc = "source-name: UiFlagsHideCount"]
  pub unsafe fn ui_flags_hide_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UI_FLAGS_HIDE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: UiFlagsHideCount"]
  pub unsafe fn set_ui_flags_hide_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UI_FLAGS_HIDE_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: UldManager"]
  pub const ULD_MANAGER_OFFSET: usize = 40;
  #[doc = "source-name: UldManager"]
  pub unsafe fn uld_manager(&self) -> crate::native::component::gui::AtkUldManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ULD_MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: UldManager"]
  pub unsafe fn set_uld_manager(&mut self, value: crate::native::component::gui::AtkUldManager) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ULD_MANAGER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: Unk1BB"]
  pub const UNK1BB_OFFSET: usize = 443;
  #[doc = "source-name: Unk1BB"]
  pub unsafe fn unk1bb(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1BB_OFFSET).cast())
  }
  #[doc = "source-name: Unk1BB"]
  pub unsafe fn set_unk1bb(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1BB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: Unk1EF"]
  pub const UNK1EF_OFFSET: usize = 495;
  #[doc = "source-name: Unk1EF"]
  pub unsafe fn unk1ef(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1EF_OFFSET).cast())
  }
  #[doc = "source-name: Unk1EF"]
  pub unsafe fn set_unk1ef(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1EF_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::component::gui::atk_unit_base_members::AtkUnitBaseVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_unit_base_members::AtkUnitBaseVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: VisibilityFlags"]
  pub const VISIBILITY_FLAGS_OFFSET: usize = 462;
  #[doc = "source-name: VisibilityFlags"]
  pub unsafe fn visibility_flags(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VISIBILITY_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: VisibilityFlags"]
  pub unsafe fn set_visibility_flags(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VISIBILITY_FLAGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: WidgetAlignment"]
  pub const WIDGET_ALIGNMENT_OFFSET: usize = 184;
  #[doc = "source-name: WidgetAlignment"]
  pub unsafe fn widget_alignment(&self) -> crate::native::component::gui::AtkWidgetAlignment {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WIDGET_ALIGNMENT_OFFSET).cast())
  }
  #[doc = "source-name: WidgetAlignment"]
  pub unsafe fn set_widget_alignment(&mut self, value: crate::native::component::gui::AtkWidgetAlignment) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WIDGET_ALIGNMENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: WindowCollisionNode"]
  pub const WINDOW_COLLISION_NODE_OFFSET: usize = 208;
  #[doc = "source-name: WindowCollisionNode"]
  pub unsafe fn window_collision_node(&self) -> *mut crate::native::component::gui::AtkCollisionNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WINDOW_COLLISION_NODE_OFFSET).cast())
  }
  #[doc = "source-name: WindowCollisionNode"]
  pub unsafe fn set_window_collision_node(&mut self, value: *mut crate::native::component::gui::AtkCollisionNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WINDOW_COLLISION_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: WindowHeaderCollisionNode"]
  pub const WINDOW_HEADER_COLLISION_NODE_OFFSET: usize = 216;
  #[doc = "source-name: WindowHeaderCollisionNode"]
  pub unsafe fn window_header_collision_node(&self) -> *mut crate::native::component::gui::AtkCollisionNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WINDOW_HEADER_COLLISION_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WindowHeaderCollisionNode"]
  pub unsafe fn set_window_header_collision_node(
    &mut self,
    value: *mut crate::native::component::gui::AtkCollisionNode
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WINDOW_HEADER_COLLISION_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: WindowNode"]
  pub const WINDOW_NODE_OFFSET: usize = 288;
  #[doc = "source-name: WindowNode"]
  pub unsafe fn window_node(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WINDOW_NODE_OFFSET).cast())
  }
  #[doc = "source-name: WindowNode"]
  pub unsafe fn set_window_node(&mut self, value: *mut crate::native::component::gui::AtkComponentNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WINDOW_NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: X"]
  pub const X_OFFSET: usize = 468;
  #[doc = "source-name: X"]
  pub unsafe fn x(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::X_OFFSET).cast())
  }
  #[doc = "source-name: X"]
  pub unsafe fn set_x(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::X_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: Y"]
  pub const Y_OFFSET: usize = 470;
  #[doc = "source-name: Y"]
  pub unsafe fn y(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::Y_OFFSET).cast())
  }
  #[doc = "source-name: Y"]
  pub unsafe fn set_y(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::Y_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: _additionalFocusableNodes"]
  pub const _ADDITIONAL_FOCUSABLE_NODES_OFFSET: usize = 264;
  #[doc = "source-name: _additionalFocusableNodes"]
  pub unsafe fn _additional_focusable_nodes(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkresnode; 2] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_ADDITIONAL_FOCUSABLE_NODES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _additionalFocusableNodes"]
  pub unsafe fn set__additional_focusable_nodes(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkresnode; 2]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_ADDITIONAL_FOCUSABLE_NODES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: _additionalMoveableNodes"]
  pub const _ADDITIONAL_MOVEABLE_NODES_OFFSET: usize = 224;
  #[doc = "source-name: _additionalMoveableNodes"]
  pub unsafe fn _additional_moveable_nodes(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkresnode; 2] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_ADDITIONAL_MOVEABLE_NODES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _additionalMoveableNodes"]
  pub unsafe fn set__additional_moveable_nodes(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkresnode; 2]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_ADDITIONAL_MOVEABLE_NODES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: _name"]
  pub const _NAME_OFFSET: usize = 8;
  #[doc = "source-name: _name"]
  pub unsafe fn _name(&self) -> [u8; 32] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_NAME_OFFSET).cast())
  }
  #[doc = "source-name: _name"]
  pub unsafe fn set__name(&mut self, value: [u8; 32]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: _operationGuides"]
  pub const _OPERATION_GUIDES_OFFSET: usize = 508;
  #[doc = "source-name: _operationGuides"]
  pub unsafe fn _operation_guides(&self) -> [crate::native::component::gui::OperationGuide; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_OPERATION_GUIDES_OFFSET).cast())
  }
  #[doc = "source-name: _operationGuides"]
  pub unsafe fn set__operation_guides(&mut self, value: [crate::native::component::gui::OperationGuide; 5]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_OPERATION_GUIDES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBase {
  #[doc = "source-name: AtkEventListener.VirtualTable"]
  pub const BASE_ATK_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkEventListener.VirtualTable"]
  pub unsafe fn base_atk_event_listener_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_event_listener_members::AtkEventListenerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EVENT_LISTENER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AtkUnitBaseLoadState(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBaseLoadState {
  #[doc = "source-name: FullyLoaded"]
  pub const FULLY_LOADED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBaseLoadState {
  #[doc = "source-name: LoadingResources"]
  pub const LOADING_RESOURCES: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBaseLoadState {
  #[doc = "source-name: LoadingUldResource"]
  pub const LOADING_ULD_RESOURCE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBaseLoadState {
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
pub struct AtkUnitBaseVisibilityState(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBaseVisibilityState {
  #[doc = "source-name: Hide"]
  pub const HIDE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBaseVisibilityState {
  #[doc = "source-name: IsHiddenDueToModal"]
  pub const IS_HIDDEN_DUE_TO_MODAL: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBaseVisibilityState {
  #[doc = "source-name: IsVisible"]
  pub const IS_VISIBLE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBaseVisibilityState {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBaseVisibilityState {
  #[doc = "source-name: Show"]
  pub const SHOW: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBaseVisibilityState {
  #[doc = "source-name: TransitionComplete"]
  pub const TRANSITION_COMPLETE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBaseVisibilityState {
  #[doc = "source-name: Unk1"]
  pub const UNK1: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUnitBaseVisibilityState {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct OperationGuide {
  #[doc = "source-name: Index"]
  pub index: u8,
  #[doc = "source-name: PositionFlags"]
  pub position_flags: u8,
  #[doc = "source-name: OffsetX"]
  pub offset_x: i16,
  #[doc = "source-name: OffsetY"]
  pub offset_y: i16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: AddonTransientId"]
  pub addon_transient_id: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct OperationGuidePoint(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuidePoint {
  #[doc = "source-name: Bottom"]
  pub const BOTTOM: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuidePoint {
  #[doc = "source-name: BottomLeft"]
  pub const BOTTOM_LEFT: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuidePoint {
  #[doc = "source-name: BottomRight"]
  pub const BOTTOM_RIGHT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuidePoint {
  #[doc = "source-name: Center"]
  pub const CENTER: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuidePoint {
  #[doc = "source-name: Left"]
  pub const LEFT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuidePoint {
  #[doc = "source-name: Right"]
  pub const RIGHT: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuidePoint {
  #[doc = "source-name: Top"]
  pub const TOP: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuidePoint {
  #[doc = "source-name: TopLeft"]
  pub const TOP_LEFT: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuidePoint {
  #[doc = "source-name: TopRight"]
  pub const TOP_RIGHT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OperationGuidePoint {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: CheckWindowCollisionAtCoords
  /// Generated native callable for CheckWindowCollisionAtCoords.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn check_window_collision_at_coords_a7241d8fed<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    x: i16,
    y: i16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a7241d8fedce>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i16, i16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, x, y) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: ClearOperationGuide
  /// Generated native callable for ClearOperationGuide.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clear_operation_guide_b28c33ed59<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b28c33ed599b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: Close
  /// Generated native callable for Close.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn close_59c5b45945<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    fire_callback: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_59c5b4594529>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, fire_callback) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: ContainsNode
  /// Generated native callable for ContainsNode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn contains_node_4570c70d95<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    node: *mut crate::native::component::gui::AtkResNode
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4570c70d9573>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkResNode
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, node) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: Ctor
  /// Generated native callable for Ctor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn ctor_0ed9c5c971<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::component::gui::AtkUnitBase, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0ed9c5c971de>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::component::gui::AtkUnitBase =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: Destructor
  /// Generated native callable for Destructor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn destructor_d6f61f8757<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d6f61f875713>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: Draw
  /// Generated native callable for Draw.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn draw_f29b3bfa35<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f29b3bfa3588>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: Finalizer
  /// Generated native callable for Finalizer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn finalizer_007d01a8e9<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_007d01a8e9e5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: FireCallback
  /// Generated native callable for FireCallback.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn fire_callback_3804b1774d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    value_count: u32,
    values: *mut crate::native::component::gui::AtkValue,
    close: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3804b1774d77>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::component::gui::AtkValue,
        u8
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, value_count, values, close) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: FireCallbackInt
  /// Generated native callable for FireCallbackInt.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn fire_callback_int_f366ff23b2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    callback_value: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f366ff23b23b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, callback_value) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: FireCallbackWithResult
  /// Generated native callable for FireCallbackWithResult.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn fire_callback_with_result_25667c4a8c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    return_value: *mut crate::native::component::gui::AtkValue,
    value_count: u32,
    values: *mut crate::native::component::gui::AtkValue
  ) -> Result<*mut crate::native::component::gui::AtkValue, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_25667c4a8c4a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkValue,
        u32,
        *mut crate::native::component::gui::AtkValue
      ) -> *mut crate::native::component::gui::AtkValue = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, return_value, value_count, values) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: FireCloseCallback
  /// Generated native callable for FireCloseCallback.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn fire_close_callback_cff959c8dd<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cff959c8dde7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: Focus
  /// Generated native callable for Focus.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn focus_a395fd1c7a<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a395fd1c7abf>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: GetComponentButtonById
  /// Generated native callable for GetComponentButtonById.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_component_button_by_id_d8821dce15<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    node_id: u32
  ) -> Result<*mut crate::native::component::gui::AtkComponentButton, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d8821dce15bf>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      )
        -> *mut crate::native::component::gui::AtkComponentButton =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, node_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: GetComponentByNodeId
  /// Generated native callable for GetComponentByNodeId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_component_by_node_id_a2fd53190a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    node_id: u32
  ) -> Result<*mut crate::native::component::gui::AtkComponentBase, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a2fd53190ab4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      )
        -> *mut crate::native::component::gui::AtkComponentBase =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, node_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: GetComponentListById
  /// Generated native callable for GetComponentListById.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_component_list_by_id_08c15f5bad<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    node_id: u32
  ) -> Result<*mut crate::native::component::gui::AtkComponentList, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_08c15f5bad30>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      )
        -> *mut crate::native::component::gui::AtkComponentList =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, node_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkUnitBase {
  /// source-name: GetGlobalUIScale
  /// Generated native callable for GetGlobalUIScale.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_global_ui_scale_c079044cbc<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<f32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c079044cbc08>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> f32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}