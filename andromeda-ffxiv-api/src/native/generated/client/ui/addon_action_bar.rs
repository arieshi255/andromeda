// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonActionBar {
  pub __storage: [u8; 720]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX"]
  pub const ADDON_ACTION_BAR_X_OFFSET: usize = 0;
  #[doc = "source-name: AddonActionBarX"]
  pub unsafe fn addon_action_bar_x(&self) -> crate::native::client::ui::AddonActionBarX {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_ACTION_BAR_X_OFFSET).cast())
  }
  #[doc = "source-name: AddonActionBarX"]
  pub unsafe fn set_addon_action_bar_x(&mut self, value: crate::native::client::ui::AddonActionBarX) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADDON_ACTION_BAR_X_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: CycleDownArrow"]
  pub const CYCLE_DOWN_ARROW_OFFSET: usize = 696;
  #[doc = "source-name: CycleDownArrow"]
  pub unsafe fn cycle_down_arrow(&self) -> *mut crate::native::component::gui::AtkComponentBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CYCLE_DOWN_ARROW_OFFSET).cast())
  }
  #[doc = "source-name: CycleDownArrow"]
  pub unsafe fn set_cycle_down_arrow(&mut self, value: *mut crate::native::component::gui::AtkComponentBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CYCLE_DOWN_ARROW_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: CycleUpArrow"]
  pub const CYCLE_UP_ARROW_OFFSET: usize = 688;
  #[doc = "source-name: CycleUpArrow"]
  pub unsafe fn cycle_up_arrow(&self) -> *mut crate::native::component::gui::AtkComponentBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CYCLE_UP_ARROW_OFFSET).cast())
  }
  #[doc = "source-name: CycleUpArrow"]
  pub unsafe fn set_cycle_up_arrow(&mut self, value: *mut crate::native::component::gui::AtkComponentBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CYCLE_UP_ARROW_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: HotbarId"]
  pub const HOTBAR_ID_OFFSET: usize = 715;
  #[doc = "source-name: HotbarId"]
  pub unsafe fn hotbar_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOTBAR_ID_OFFSET).cast())
  }
  #[doc = "source-name: HotbarId"]
  pub unsafe fn set_hotbar_id(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HOTBAR_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: HotbarIdPet"]
  pub const HOTBAR_ID_PET_OFFSET: usize = 713;
  #[doc = "source-name: HotbarIdPet"]
  pub unsafe fn hotbar_id_pet(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOTBAR_ID_PET_OFFSET).cast())
  }
  #[doc = "source-name: HotbarIdPet"]
  pub unsafe fn set_hotbar_id_pet(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HOTBAR_ID_PET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: IncludePetBarWhenCycling"]
  pub const INCLUDE_PET_BAR_WHEN_CYCLING_OFFSET: usize = 717;
  #[doc = "source-name: IncludePetBarWhenCycling"]
  pub unsafe fn include_pet_bar_when_cycling(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INCLUDE_PET_BAR_WHEN_CYCLING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IncludePetBarWhenCycling"]
  pub unsafe fn set_include_pet_bar_when_cycling(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INCLUDE_PET_BAR_WHEN_CYCLING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: PadlockCheckbox"]
  pub const PADLOCK_CHECKBOX_OFFSET: usize = 704;
  #[doc = "source-name: PadlockCheckbox"]
  pub unsafe fn padlock_checkbox(&self) -> *mut crate::native::component::gui::AtkComponentCheckBox {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PADLOCK_CHECKBOX_OFFSET).cast())
  }
  #[doc = "source-name: PadlockCheckbox"]
  pub unsafe fn set_padlock_checkbox(&mut self, value: *mut crate::native::component::gui::AtkComponentCheckBox) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PADLOCK_CHECKBOX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::addon_action_bar_members::AddonActionBarVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::addon_action_bar_members::AddonActionBarVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.ActionBarLayout"]
  pub const BASE_ADDON_ACTION_BAR_X_ACTION_BAR_LAYOUT_OFFSET: usize = 648;
  #[doc = "source-name: AddonActionBarX.ActionBarLayout"]
  pub unsafe fn base_addon_action_bar_x_action_bar_layout_ptr(
    &self
  ) -> *const crate::native::client::ui::ActionBarLayout {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_ACTION_BAR_LAYOUT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.ActionBarSlotVector"]
  pub const BASE_ADDON_ACTION_BAR_X_ACTION_BAR_SLOT_VECTOR_OFFSET: usize = 568;
  #[doc = "source-name: AddonActionBarX.ActionBarSlotVector"]
  pub unsafe fn base_addon_action_bar_x_action_bar_slot_vector_ptr(
    &self
  ) -> *const crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_actionbarslot {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_ACTION_BAR_SLOT_VECTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.AddonActionBarBase"]
  pub const BASE_ADDON_ACTION_BAR_X_ADDON_ACTION_BAR_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AddonActionBarX.AddonActionBarBase"]
  pub unsafe fn base_addon_action_bar_x_addon_action_bar_base_ptr(
    &self
  ) -> *const crate::native::client::ui::AddonActionBarBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_ADDON_ACTION_BAR_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.Alpha"]
  pub const BASE_ADDON_ACTION_BAR_X_ALPHA_OFFSET: usize = 493;
  #[doc = "source-name: AddonActionBarX.Alpha"]
  pub unsafe fn base_addon_action_bar_x_alpha_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_ALPHA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.AtkValues"]
  pub const BASE_ADDON_ACTION_BAR_X_ATK_VALUES_OFFSET: usize = 376;
  #[doc = "source-name: AddonActionBarX.AtkValues"]
  pub unsafe fn base_addon_action_bar_x_atk_values_ptr(&self) -> *const *mut crate::native::component::gui::AtkValue {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_ATK_VALUES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.AtkValuesCount"]
  pub const BASE_ADDON_ACTION_BAR_X_ATK_VALUES_COUNT_OFFSET: usize = 482;
  #[doc = "source-name: AddonActionBarX.AtkValuesCount"]
  pub unsafe fn base_addon_action_bar_x_atk_values_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_ATK_VALUES_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.BlockedParentId"]
  pub const BASE_ADDON_ACTION_BAR_X_BLOCKED_PARENT_ID_OFFSET: usize = 490;
  #[doc = "source-name: AddonActionBarX.BlockedParentId"]
  pub unsafe fn base_addon_action_bar_x_blocked_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_BLOCKED_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.CachedAtkValueStrings"]
  pub const BASE_ADDON_ACTION_BAR_X_CACHED_ATK_VALUE_STRINGS_OFFSET: usize = 384;
  #[doc = "source-name: AddonActionBarX.CachedAtkValueStrings"]
  pub unsafe fn base_addon_action_bar_x_cached_atk_value_strings_ptr(
    &self
  ) -> *const crate::native::std::StdVector__interopgenerator_runtime_cstringpointer {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_CACHED_ATK_VALUE_STRINGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.CollisionNodeList"]
  pub const BASE_ADDON_ACTION_BAR_X_COLLISION_NODE_LIST_OFFSET: usize = 496;
  #[doc = "source-name: AddonActionBarX.CollisionNodeList"]
  pub unsafe fn base_addon_action_bar_x_collision_node_list_ptr(
    &self
  ) -> *const *mut *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_COLLISION_NODE_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.CollisionNodeListCount"]
  pub const BASE_ADDON_ACTION_BAR_X_COLLISION_NODE_LIST_COUNT_OFFSET: usize = 504;
  #[doc = "source-name: AddonActionBarX.CollisionNodeListCount"]
  pub unsafe fn base_addon_action_bar_x_collision_node_list_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_COLLISION_NODE_LIST_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.ComponentFocusNode"]
  pub const BASE_ADDON_ACTION_BAR_X_COMPONENT_FOCUS_NODE_OFFSET: usize = 256;
  #[doc = "source-name: AddonActionBarX.ComponentFocusNode"]
  pub unsafe fn base_addon_action_bar_x_component_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_COMPONENT_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.ContainerNode"]
  pub const BASE_ADDON_ACTION_BAR_X_CONTAINER_NODE_OFFSET: usize = 624;
  #[doc = "source-name: AddonActionBarX.ContainerNode"]
  pub unsafe fn base_addon_action_bar_x_container_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_CONTAINER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.CurrentDropDownOwnerNode"]
  pub const BASE_ADDON_ACTION_BAR_X_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET: usize = 280;
  #[doc = "source-name: AddonActionBarX.CurrentDropDownOwnerNode"]
  pub unsafe fn base_addon_action_bar_x_current_drop_down_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.CurrentPulsingSlots"]
  pub const BASE_ADDON_ACTION_BAR_X_CURRENT_PULSING_SLOTS_OFFSET: usize = 592;
  #[doc = "source-name: AddonActionBarX.CurrentPulsingSlots"]
  pub unsafe fn base_addon_action_bar_x_current_pulsing_slots_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_CURRENT_PULSING_SLOTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.CursorNavigationOwnIndex"]
  pub const BASE_ADDON_ACTION_BAR_X_CURSOR_NAVIGATION_OWN_INDEX_OFFSET: usize = 492;
  #[doc = "source-name: AddonActionBarX.CursorNavigationOwnIndex"]
  pub unsafe fn base_addon_action_bar_x_cursor_navigation_own_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_CURSOR_NAVIGATION_OWN_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.CursorTarget"]
  pub const BASE_ADDON_ACTION_BAR_X_CURSOR_TARGET_OFFSET: usize = 240;
  #[doc = "source-name: AddonActionBarX.CursorTarget"]
  pub unsafe fn base_addon_action_bar_x_cursor_target_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_CURSOR_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.DisplayPetBar"]
  pub const BASE_ADDON_ACTION_BAR_X_DISPLAY_PET_BAR_OFFSET: usize = 605;
  #[doc = "source-name: AddonActionBarX.DisplayPetBar"]
  pub unsafe fn base_addon_action_bar_x_display_pet_bar_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_DISPLAY_PET_BAR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.DragDropInProgress"]
  pub const BASE_ADDON_ACTION_BAR_X_DRAG_DROP_IN_PROGRESS_OFFSET: usize = 603;
  #[doc = "source-name: AddonActionBarX.DragDropInProgress"]
  pub unsafe fn base_addon_action_bar_x_drag_drop_in_progress_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_DRAG_DROP_IN_PROGRESS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.DrawOrderIndex"]
  pub const BASE_ADDON_ACTION_BAR_X_DRAW_ORDER_INDEX_OFFSET: usize = 464;
  #[doc = "source-name: AddonActionBarX.DrawOrderIndex"]
  pub unsafe fn base_addon_action_bar_x_draw_order_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_DRAW_ORDER_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.Flags198"]
  pub const BASE_ADDON_ACTION_BAR_X_FLAGS198_OFFSET: usize = 408;
  #[doc = "source-name: AddonActionBarX.Flags198"]
  pub unsafe fn base_addon_action_bar_x_flags198_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_FLAGS198_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.Flags1A0"]
  pub const BASE_ADDON_ACTION_BAR_X_FLAGS1A0_OFFSET: usize = 416;
  #[doc = "source-name: AddonActionBarX.Flags1A0"]
  pub unsafe fn base_addon_action_bar_x_flags1a0_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_FLAGS1A0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.Flags1A1"]
  pub const BASE_ADDON_ACTION_BAR_X_FLAGS1A1_OFFSET: usize = 417;
  #[doc = "source-name: AddonActionBarX.Flags1A1"]
  pub unsafe fn base_addon_action_bar_x_flags1a1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_FLAGS1A1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.Flags1A2"]
  pub const BASE_ADDON_ACTION_BAR_X_FLAGS1A2_OFFSET: usize = 418;
  #[doc = "source-name: AddonActionBarX.Flags1A2"]
  pub unsafe fn base_addon_action_bar_x_flags1a2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_FLAGS1A2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.Flags1A3"]
  pub const BASE_ADDON_ACTION_BAR_X_FLAGS1A3_OFFSET: usize = 419;
  #[doc = "source-name: AddonActionBarX.Flags1A3"]
  pub unsafe fn base_addon_action_bar_x_flags1a3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_FLAGS1A3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.Flags1A4"]
  pub const BASE_ADDON_ACTION_BAR_X_FLAGS1A4_OFFSET: usize = 420;
  #[doc = "source-name: AddonActionBarX.Flags1A4"]
  pub unsafe fn base_addon_action_bar_x_flags1a4_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_FLAGS1A4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.Flags1A5"]
  pub const BASE_ADDON_ACTION_BAR_X_FLAGS1A5_OFFSET: usize = 421;
  #[doc = "source-name: AddonActionBarX.Flags1A5"]
  pub unsafe fn base_addon_action_bar_x_flags1a5_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_FLAGS1A5_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.Flags1B4"]
  pub const BASE_ADDON_ACTION_BAR_X_FLAGS1B4_OFFSET: usize = 436;
  #[doc = "source-name: AddonActionBarX.Flags1B4"]
  pub unsafe fn base_addon_action_bar_x_flags1b4_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_FLAGS1B4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.Flags1C8"]
  pub const BASE_ADDON_ACTION_BAR_X_FLAGS1C8_OFFSET: usize = 456;
  #[doc = "source-name: AddonActionBarX.Flags1C8"]
  pub unsafe fn base_addon_action_bar_x_flags1c8_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_FLAGS1C8_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.FocusNode"]
  pub const BASE_ADDON_ACTION_BAR_X_FOCUS_NODE_OFFSET: usize = 248;
  #[doc = "source-name: AddonActionBarX.FocusNode"]
  pub unsafe fn base_addon_action_bar_x_focus_node_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.HUDScaleTableIndex"]
  pub const BASE_ADDON_ACTION_BAR_X_HUD_SCALE_TABLE_INDEX_OFFSET: usize = 461;
  #[doc = "source-name: AddonActionBarX.HUDScaleTableIndex"]
  pub unsafe fn base_addon_action_bar_x_hud_scale_table_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_HUD_SCALE_TABLE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.HideTransitionDuration"]
  pub const BASE_ADDON_ACTION_BAR_X_HIDE_TRANSITION_DURATION_OFFSET: usize = 432;
  #[doc = "source-name: AddonActionBarX.HideTransitionDuration"]
  pub unsafe fn base_addon_action_bar_x_hide_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_HIDE_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.HideTransitionOffsetX"]
  pub const BASE_ADDON_ACTION_BAR_X_HIDE_TRANSITION_OFFSET_X_OFFSET: usize = 476;
  #[doc = "source-name: AddonActionBarX.HideTransitionOffsetX"]
  pub unsafe fn base_addon_action_bar_x_hide_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_HIDE_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.HideTransitionOffsetY"]
  pub const BASE_ADDON_ACTION_BAR_X_HIDE_TRANSITION_OFFSET_Y_OFFSET: usize = 478;
  #[doc = "source-name: AddonActionBarX.HideTransitionOffsetY"]
  pub unsafe fn base_addon_action_bar_x_hide_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_HIDE_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.HideTransitionScale"]
  pub const BASE_ADDON_ACTION_BAR_X_HIDE_TRANSITION_SCALE_OFFSET: usize = 448;
  #[doc = "source-name: AddonActionBarX.HideTransitionScale"]
  pub unsafe fn base_addon_action_bar_x_hide_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_HIDE_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.HostId"]
  pub const BASE_ADDON_ACTION_BAR_X_HOST_ID_OFFSET: usize = 488;
  #[doc = "source-name: AddonActionBarX.HostId"]
  pub unsafe fn base_addon_action_bar_x_host_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_HOST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.HotbarNumIconCollisionNode"]
  pub const BASE_ADDON_ACTION_BAR_X_HOTBAR_NUM_ICON_COLLISION_NODE_OFFSET: usize = 616;
  #[doc = "source-name: AddonActionBarX.HotbarNumIconCollisionNode"]
  pub unsafe fn base_addon_action_bar_x_hotbar_num_icon_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_HOTBAR_NUM_ICON_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.HotbarNumIconNode"]
  pub const BASE_ADDON_ACTION_BAR_X_HOTBAR_NUM_ICON_NODE_OFFSET: usize = 632;
  #[doc = "source-name: AddonActionBarX.HotbarNumIconNode"]
  pub unsafe fn base_addon_action_bar_x_hotbar_num_icon_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_HOTBAR_NUM_ICON_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.HotbarNumIconTextNode"]
  pub const BASE_ADDON_ACTION_BAR_X_HOTBAR_NUM_ICON_TEXT_NODE_OFFSET: usize = 608;
  #[doc = "source-name: AddonActionBarX.HotbarNumIconTextNode"]
  pub unsafe fn base_addon_action_bar_x_hotbar_num_icon_text_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkTextNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_HOTBAR_NUM_ICON_TEXT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.HudAnchoringInfoIndex"]
  pub const BASE_ADDON_ACTION_BAR_X_HUD_ANCHORING_INFO_INDEX_OFFSET: usize = 466;
  #[doc = "source-name: AddonActionBarX.HudAnchoringInfoIndex"]
  pub unsafe fn base_addon_action_bar_x_hud_anchoring_info_index_ptr(&self) -> *const i8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_HUD_ANCHORING_INFO_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.Id"]
  pub const BASE_ADDON_ACTION_BAR_X_ID_OFFSET: usize = 484;
  #[doc = "source-name: AddonActionBarX.Id"]
  pub unsafe fn base_addon_action_bar_x_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.IsCrossHotbar"]
  pub const BASE_ADDON_ACTION_BAR_X_IS_CROSS_HOTBAR_OFFSET: usize = 602;
  #[doc = "source-name: AddonActionBarX.IsCrossHotbar"]
  pub unsafe fn base_addon_action_bar_x_is_cross_hotbar_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_IS_CROSS_HOTBAR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.IsLocked"]
  pub const BASE_ADDON_ACTION_BAR_X_IS_LOCKED_OFFSET: usize = 599;
  #[doc = "source-name: AddonActionBarX.IsLocked"]
  pub unsafe fn base_addon_action_bar_x_is_locked_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_IS_LOCKED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.IsSharedHotbar"]
  pub const BASE_ADDON_ACTION_BAR_X_IS_SHARED_HOTBAR_OFFSET: usize = 600;
  #[doc = "source-name: AddonActionBarX.IsSharedHotbar"]
  pub unsafe fn base_addon_action_bar_x_is_shared_hotbar_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_IS_SHARED_HOTBAR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.NumBlockingAddons"]
  pub const BASE_ADDON_ACTION_BAR_X_NUM_BLOCKING_ADDONS_OFFSET: usize = 441;
  #[doc = "source-name: AddonActionBarX.NumBlockingAddons"]
  pub unsafe fn base_addon_action_bar_x_num_blocking_addons_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_NUM_BLOCKING_ADDONS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.PadlockNode"]
  pub const BASE_ADDON_ACTION_BAR_X_PADLOCK_NODE_OFFSET: usize = 640;
  #[doc = "source-name: AddonActionBarX.PadlockNode"]
  pub unsafe fn base_addon_action_bar_x_padlock_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_PADLOCK_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.Param"]
  pub const BASE_ADDON_ACTION_BAR_X_PARAM_OFFSET: usize = 424;
  #[doc = "source-name: AddonActionBarX.Param"]
  pub unsafe fn base_addon_action_bar_x_param_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.ParentId"]
  pub const BASE_ADDON_ACTION_BAR_X_PARENT_ID_OFFSET: usize = 486;
  #[doc = "source-name: AddonActionBarX.ParentId"]
  pub unsafe fn base_addon_action_bar_x_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.RaptureHotbarId"]
  pub const BASE_ADDON_ACTION_BAR_X_RAPTURE_HOTBAR_ID_OFFSET: usize = 596;
  #[doc = "source-name: AddonActionBarX.RaptureHotbarId"]
  pub unsafe fn base_addon_action_bar_x_rapture_hotbar_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_RAPTURE_HOTBAR_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.RootNode"]
  pub const BASE_ADDON_ACTION_BAR_X_ROOT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: AddonActionBarX.RootNode"]
  pub unsafe fn base_addon_action_bar_x_root_node_ptr(&self) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_ROOT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.RootNodeTween"]
  pub const BASE_ADDON_ACTION_BAR_X_ROOT_NODE_TWEEN_OFFSET: usize = 296;
  #[doc = "source-name: AddonActionBarX.RootNodeTween"]
  pub unsafe fn base_addon_action_bar_x_root_node_tween_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkSimpleTween {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_ROOT_NODE_TWEEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.Scale"]
  pub const BASE_ADDON_ACTION_BAR_X_SCALE_OFFSET: usize = 452;
  #[doc = "source-name: AddonActionBarX.Scale"]
  pub unsafe fn base_addon_action_bar_x_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.ScdResourceIndex"]
  pub const BASE_ADDON_ACTION_BAR_X_SCD_RESOURCE_INDEX_OFFSET: usize = 460;
  #[doc = "source-name: AddonActionBarX.ScdResourceIndex"]
  pub unsafe fn base_addon_action_bar_x_scd_resource_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_SCD_RESOURCE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.ShowHideFlags"]
  pub const BASE_ADDON_ACTION_BAR_X_SHOW_HIDE_FLAGS_OFFSET: usize = 494;
  #[doc = "source-name: AddonActionBarX.ShowHideFlags"]
  pub unsafe fn base_addon_action_bar_x_show_hide_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_SHOW_HIDE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.ShowSoundEffectId"]
  pub const BASE_ADDON_ACTION_BAR_X_SHOW_SOUND_EFFECT_ID_OFFSET: usize = 480;
  #[doc = "source-name: AddonActionBarX.ShowSoundEffectId"]
  pub unsafe fn base_addon_action_bar_x_show_sound_effect_id_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_SHOW_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.ShowTransitionDuration"]
  pub const BASE_ADDON_ACTION_BAR_X_SHOW_TRANSITION_DURATION_OFFSET: usize = 428;
  #[doc = "source-name: AddonActionBarX.ShowTransitionDuration"]
  pub unsafe fn base_addon_action_bar_x_show_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_SHOW_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.ShowTransitionOffsetX"]
  pub const BASE_ADDON_ACTION_BAR_X_SHOW_TRANSITION_OFFSET_X_OFFSET: usize = 472;
  #[doc = "source-name: AddonActionBarX.ShowTransitionOffsetX"]
  pub unsafe fn base_addon_action_bar_x_show_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_SHOW_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.ShowTransitionOffsetY"]
  pub const BASE_ADDON_ACTION_BAR_X_SHOW_TRANSITION_OFFSET_Y_OFFSET: usize = 474;
  #[doc = "source-name: AddonActionBarX.ShowTransitionOffsetY"]
  pub unsafe fn base_addon_action_bar_x_show_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_SHOW_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.ShowTransitionScale"]
  pub const BASE_ADDON_ACTION_BAR_X_SHOW_TRANSITION_SCALE_OFFSET: usize = 444;
  #[doc = "source-name: AddonActionBarX.ShowTransitionScale"]
  pub unsafe fn base_addon_action_bar_x_show_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_SHOW_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.SlotCount"]
  pub const BASE_ADDON_ACTION_BAR_X_SLOT_COUNT_OFFSET: usize = 598;
  #[doc = "source-name: AddonActionBarX.SlotCount"]
  pub unsafe fn base_addon_action_bar_x_slot_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_SLOT_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.UiFlagsHideCount"]
  pub const BASE_ADDON_ACTION_BAR_X_UI_FLAGS_HIDE_COUNT_OFFSET: usize = 442;
  #[doc = "source-name: AddonActionBarX.UiFlagsHideCount"]
  pub unsafe fn base_addon_action_bar_x_ui_flags_hide_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_UI_FLAGS_HIDE_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.UldManager"]
  pub const BASE_ADDON_ACTION_BAR_X_ULD_MANAGER_OFFSET: usize = 40;
  #[doc = "source-name: AddonActionBarX.UldManager"]
  pub unsafe fn base_addon_action_bar_x_uld_manager_ptr(&self) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.VirtualTable"]
  pub const BASE_ADDON_ACTION_BAR_X_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AddonActionBarX.VirtualTable"]
  pub unsafe fn base_addon_action_bar_x_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::addon_action_bar_x_members::AddonActionBarXVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.VisibilityFlags"]
  pub const BASE_ADDON_ACTION_BAR_X_VISIBILITY_FLAGS_OFFSET: usize = 462;
  #[doc = "source-name: AddonActionBarX.VisibilityFlags"]
  pub unsafe fn base_addon_action_bar_x_visibility_flags_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_VISIBILITY_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.WidgetAlignment"]
  pub const BASE_ADDON_ACTION_BAR_X_WIDGET_ALIGNMENT_OFFSET: usize = 184;
  #[doc = "source-name: AddonActionBarX.WidgetAlignment"]
  pub unsafe fn base_addon_action_bar_x_widget_alignment_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkWidgetAlignment {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_WIDGET_ALIGNMENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.WindowCollisionNode"]
  pub const BASE_ADDON_ACTION_BAR_X_WINDOW_COLLISION_NODE_OFFSET: usize = 208;
  #[doc = "source-name: AddonActionBarX.WindowCollisionNode"]
  pub unsafe fn base_addon_action_bar_x_window_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_WINDOW_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.WindowHeaderCollisionNode"]
  pub const BASE_ADDON_ACTION_BAR_X_WINDOW_HEADER_COLLISION_NODE_OFFSET: usize = 216;
  #[doc = "source-name: AddonActionBarX.WindowHeaderCollisionNode"]
  pub unsafe fn base_addon_action_bar_x_window_header_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_WINDOW_HEADER_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.WindowNode"]
  pub const BASE_ADDON_ACTION_BAR_X_WINDOW_NODE_OFFSET: usize = 288;
  #[doc = "source-name: AddonActionBarX.WindowNode"]
  pub unsafe fn base_addon_action_bar_x_window_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_WINDOW_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.X"]
  pub const BASE_ADDON_ACTION_BAR_X_X_OFFSET: usize = 468;
  #[doc = "source-name: AddonActionBarX.X"]
  pub unsafe fn base_addon_action_bar_x_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX.Y"]
  pub const BASE_ADDON_ACTION_BAR_X_Y_OFFSET: usize = 470;
  #[doc = "source-name: AddonActionBarX.Y"]
  pub unsafe fn base_addon_action_bar_x_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBar {
  #[doc = "source-name: AddonActionBarX._layoutDimensions"]
  pub const BASE_ADDON_ACTION_BAR_X__LAYOUT_DIMENSIONS_OFFSET: usize = 660;
  #[doc = "source-name: AddonActionBarX._layoutDimensions"]
  pub unsafe fn base_addon_action_bar_x__layout_dimensions_ptr(
    &self
  ) -> *const [crate::native::client::ui::addon_action_bar_x_members::Dimensions; 6] {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_X__LAYOUT_DIMENSIONS_OFFSET)
      .cast()
  }
}
