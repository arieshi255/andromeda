// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ActionBarLayout(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarLayout {
  #[doc = "source-name: Layout12X1"]
  pub const LAYOUT12X1: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarLayout {
  #[doc = "source-name: Layout1X12"]
  pub const LAYOUT1X12: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarLayout {
  #[doc = "source-name: Layout2X6"]
  pub const LAYOUT2X6: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarLayout {
  #[doc = "source-name: Layout3X4"]
  pub const LAYOUT3X4: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarLayout {
  #[doc = "source-name: Layout4X3"]
  pub const LAYOUT4X3: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarLayout {
  #[doc = "source-name: Layout6X2"]
  pub const LAYOUT6X2: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarLayout {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonActionBarX {
  pub __storage: [u8; 688]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: ActionBarLayout"]
  pub const ACTION_BAR_LAYOUT_OFFSET: usize = 648;
  #[doc = "source-name: ActionBarLayout"]
  pub unsafe fn action_bar_layout(&self) -> crate::native::client::ui::ActionBarLayout {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTION_BAR_LAYOUT_OFFSET).cast())
  }
  #[doc = "source-name: ActionBarLayout"]
  pub unsafe fn set_action_bar_layout(&mut self, value: crate::native::client::ui::ActionBarLayout) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTION_BAR_LAYOUT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase"]
  pub const ADDON_ACTION_BAR_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AddonActionBarBase"]
  pub unsafe fn addon_action_bar_base(&self) -> crate::native::client::ui::AddonActionBarBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_ACTION_BAR_BASE_OFFSET).cast())
  }
  #[doc = "source-name: AddonActionBarBase"]
  pub unsafe fn set_addon_action_bar_base(&mut self, value: crate::native::client::ui::AddonActionBarBase) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ADDON_ACTION_BAR_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: ContainerNode"]
  pub const CONTAINER_NODE_OFFSET: usize = 624;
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
impl AddonActionBarX {
  #[doc = "source-name: HotbarNumIconCollisionNode"]
  pub const HOTBAR_NUM_ICON_COLLISION_NODE_OFFSET: usize = 616;
  #[doc = "source-name: HotbarNumIconCollisionNode"]
  pub unsafe fn hotbar_num_icon_collision_node(&self) -> *mut crate::native::component::gui::AtkCollisionNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HOTBAR_NUM_ICON_COLLISION_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HotbarNumIconCollisionNode"]
  pub unsafe fn set_hotbar_num_icon_collision_node(
    &mut self,
    value: *mut crate::native::component::gui::AtkCollisionNode
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HOTBAR_NUM_ICON_COLLISION_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: HotbarNumIconNode"]
  pub const HOTBAR_NUM_ICON_NODE_OFFSET: usize = 632;
  #[doc = "source-name: HotbarNumIconNode"]
  pub unsafe fn hotbar_num_icon_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOTBAR_NUM_ICON_NODE_OFFSET).cast())
  }
  #[doc = "source-name: HotbarNumIconNode"]
  pub unsafe fn set_hotbar_num_icon_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HOTBAR_NUM_ICON_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: HotbarNumIconTextNode"]
  pub const HOTBAR_NUM_ICON_TEXT_NODE_OFFSET: usize = 608;
  #[doc = "source-name: HotbarNumIconTextNode"]
  pub unsafe fn hotbar_num_icon_text_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HOTBAR_NUM_ICON_TEXT_NODE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HotbarNumIconTextNode"]
  pub unsafe fn set_hotbar_num_icon_text_node(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HOTBAR_NUM_ICON_TEXT_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: PadlockNode"]
  pub const PADLOCK_NODE_OFFSET: usize = 640;
  #[doc = "source-name: PadlockNode"]
  pub unsafe fn padlock_node(&self) -> *mut crate::native::component::gui::AtkResNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PADLOCK_NODE_OFFSET).cast())
  }
  #[doc = "source-name: PadlockNode"]
  pub unsafe fn set_padlock_node(&mut self, value: *mut crate::native::component::gui::AtkResNode) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PADLOCK_NODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::addon_action_bar_x_members::AddonActionBarXVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::addon_action_bar_x_members::AddonActionBarXVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: _layoutDimensions"]
  pub const _LAYOUT_DIMENSIONS_OFFSET: usize = 660;
  #[doc = "source-name: _layoutDimensions"]
  pub unsafe fn _layout_dimensions(&self) -> [crate::native::client::ui::addon_action_bar_x_members::Dimensions; 6] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LAYOUT_DIMENSIONS_OFFSET).cast())
  }
  #[doc = "source-name: _layoutDimensions"]
  pub unsafe fn set__layout_dimensions(
    &mut self,
    value: [crate::native::client::ui::addon_action_bar_x_members::Dimensions; 6]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_LAYOUT_DIMENSIONS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.ActionBarSlotVector"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ACTION_BAR_SLOT_VECTOR_OFFSET: usize = 568;
  #[doc = "source-name: AddonActionBarBase.ActionBarSlotVector"]
  pub unsafe fn base_addon_action_bar_base_action_bar_slot_vector_ptr(
    &self
  ) -> *const crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_actionbarslot {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ACTION_BAR_SLOT_VECTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.Alpha"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ALPHA_OFFSET: usize = 493;
  #[doc = "source-name: AddonActionBarBase.Alpha"]
  pub unsafe fn base_addon_action_bar_base_alpha_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ALPHA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.AtkUnitBase"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ATK_UNIT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AddonActionBarBase.AtkUnitBase"]
  pub unsafe fn base_addon_action_bar_base_atk_unit_base_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ATK_UNIT_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.AtkValues"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ATK_VALUES_OFFSET: usize = 376;
  #[doc = "source-name: AddonActionBarBase.AtkValues"]
  pub unsafe fn base_addon_action_bar_base_atk_values_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkValue {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ATK_VALUES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.AtkValuesCount"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ATK_VALUES_COUNT_OFFSET: usize = 482;
  #[doc = "source-name: AddonActionBarBase.AtkValuesCount"]
  pub unsafe fn base_addon_action_bar_base_atk_values_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ATK_VALUES_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.BlockedParentId"]
  pub const BASE_ADDON_ACTION_BAR_BASE_BLOCKED_PARENT_ID_OFFSET: usize = 490;
  #[doc = "source-name: AddonActionBarBase.BlockedParentId"]
  pub unsafe fn base_addon_action_bar_base_blocked_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_BLOCKED_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.CachedAtkValueStrings"]
  pub const BASE_ADDON_ACTION_BAR_BASE_CACHED_ATK_VALUE_STRINGS_OFFSET: usize = 384;
  #[doc = "source-name: AddonActionBarBase.CachedAtkValueStrings"]
  pub unsafe fn base_addon_action_bar_base_cached_atk_value_strings_ptr(
    &self
  ) -> *const crate::native::std::StdVector__interopgenerator_runtime_cstringpointer {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_CACHED_ATK_VALUE_STRINGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.CollisionNodeList"]
  pub const BASE_ADDON_ACTION_BAR_BASE_COLLISION_NODE_LIST_OFFSET: usize = 496;
  #[doc = "source-name: AddonActionBarBase.CollisionNodeList"]
  pub unsafe fn base_addon_action_bar_base_collision_node_list_ptr(
    &self
  ) -> *const *mut *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_COLLISION_NODE_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.CollisionNodeListCount"]
  pub const BASE_ADDON_ACTION_BAR_BASE_COLLISION_NODE_LIST_COUNT_OFFSET: usize = 504;
  #[doc = "source-name: AddonActionBarBase.CollisionNodeListCount"]
  pub unsafe fn base_addon_action_bar_base_collision_node_list_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_COLLISION_NODE_LIST_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.ComponentFocusNode"]
  pub const BASE_ADDON_ACTION_BAR_BASE_COMPONENT_FOCUS_NODE_OFFSET: usize = 256;
  #[doc = "source-name: AddonActionBarBase.ComponentFocusNode"]
  pub unsafe fn base_addon_action_bar_base_component_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_COMPONENT_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.CurrentDropDownOwnerNode"]
  pub const BASE_ADDON_ACTION_BAR_BASE_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET: usize = 280;
  #[doc = "source-name: AddonActionBarBase.CurrentDropDownOwnerNode"]
  pub unsafe fn base_addon_action_bar_base_current_drop_down_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.CurrentPulsingSlots"]
  pub const BASE_ADDON_ACTION_BAR_BASE_CURRENT_PULSING_SLOTS_OFFSET: usize = 592;
  #[doc = "source-name: AddonActionBarBase.CurrentPulsingSlots"]
  pub unsafe fn base_addon_action_bar_base_current_pulsing_slots_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_CURRENT_PULSING_SLOTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.CursorNavigationOwnIndex"]
  pub const BASE_ADDON_ACTION_BAR_BASE_CURSOR_NAVIGATION_OWN_INDEX_OFFSET: usize = 492;
  #[doc = "source-name: AddonActionBarBase.CursorNavigationOwnIndex"]
  pub unsafe fn base_addon_action_bar_base_cursor_navigation_own_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_CURSOR_NAVIGATION_OWN_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.CursorTarget"]
  pub const BASE_ADDON_ACTION_BAR_BASE_CURSOR_TARGET_OFFSET: usize = 240;
  #[doc = "source-name: AddonActionBarBase.CursorTarget"]
  pub unsafe fn base_addon_action_bar_base_cursor_target_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_CURSOR_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.DisplayPetBar"]
  pub const BASE_ADDON_ACTION_BAR_BASE_DISPLAY_PET_BAR_OFFSET: usize = 605;
  #[doc = "source-name: AddonActionBarBase.DisplayPetBar"]
  pub unsafe fn base_addon_action_bar_base_display_pet_bar_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_DISPLAY_PET_BAR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.DragDropInProgress"]
  pub const BASE_ADDON_ACTION_BAR_BASE_DRAG_DROP_IN_PROGRESS_OFFSET: usize = 603;
  #[doc = "source-name: AddonActionBarBase.DragDropInProgress"]
  pub unsafe fn base_addon_action_bar_base_drag_drop_in_progress_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_DRAG_DROP_IN_PROGRESS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.DrawOrderIndex"]
  pub const BASE_ADDON_ACTION_BAR_BASE_DRAW_ORDER_INDEX_OFFSET: usize = 464;
  #[doc = "source-name: AddonActionBarBase.DrawOrderIndex"]
  pub unsafe fn base_addon_action_bar_base_draw_order_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_DRAW_ORDER_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.Flags198"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS198_OFFSET: usize = 408;
  #[doc = "source-name: AddonActionBarBase.Flags198"]
  pub unsafe fn base_addon_action_bar_base_flags198_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS198_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.Flags1A0"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS1A0_OFFSET: usize = 416;
  #[doc = "source-name: AddonActionBarBase.Flags1A0"]
  pub unsafe fn base_addon_action_bar_base_flags1a0_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS1A0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.Flags1A1"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS1A1_OFFSET: usize = 417;
  #[doc = "source-name: AddonActionBarBase.Flags1A1"]
  pub unsafe fn base_addon_action_bar_base_flags1a1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS1A1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.Flags1A2"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS1A2_OFFSET: usize = 418;
  #[doc = "source-name: AddonActionBarBase.Flags1A2"]
  pub unsafe fn base_addon_action_bar_base_flags1a2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS1A2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.Flags1A3"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS1A3_OFFSET: usize = 419;
  #[doc = "source-name: AddonActionBarBase.Flags1A3"]
  pub unsafe fn base_addon_action_bar_base_flags1a3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS1A3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.Flags1A4"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS1A4_OFFSET: usize = 420;
  #[doc = "source-name: AddonActionBarBase.Flags1A4"]
  pub unsafe fn base_addon_action_bar_base_flags1a4_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS1A4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.Flags1A5"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS1A5_OFFSET: usize = 421;
  #[doc = "source-name: AddonActionBarBase.Flags1A5"]
  pub unsafe fn base_addon_action_bar_base_flags1a5_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS1A5_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.Flags1B4"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS1B4_OFFSET: usize = 436;
  #[doc = "source-name: AddonActionBarBase.Flags1B4"]
  pub unsafe fn base_addon_action_bar_base_flags1b4_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS1B4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.Flags1C8"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FLAGS1C8_OFFSET: usize = 456;
  #[doc = "source-name: AddonActionBarBase.Flags1C8"]
  pub unsafe fn base_addon_action_bar_base_flags1c8_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FLAGS1C8_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.FocusNode"]
  pub const BASE_ADDON_ACTION_BAR_BASE_FOCUS_NODE_OFFSET: usize = 248;
  #[doc = "source-name: AddonActionBarBase.FocusNode"]
  pub unsafe fn base_addon_action_bar_base_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.HUDScaleTableIndex"]
  pub const BASE_ADDON_ACTION_BAR_BASE_HUD_SCALE_TABLE_INDEX_OFFSET: usize = 461;
  #[doc = "source-name: AddonActionBarBase.HUDScaleTableIndex"]
  pub unsafe fn base_addon_action_bar_base_hud_scale_table_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_HUD_SCALE_TABLE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.HideTransitionDuration"]
  pub const BASE_ADDON_ACTION_BAR_BASE_HIDE_TRANSITION_DURATION_OFFSET: usize = 432;
  #[doc = "source-name: AddonActionBarBase.HideTransitionDuration"]
  pub unsafe fn base_addon_action_bar_base_hide_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_HIDE_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.HideTransitionOffsetX"]
  pub const BASE_ADDON_ACTION_BAR_BASE_HIDE_TRANSITION_OFFSET_X_OFFSET: usize = 476;
  #[doc = "source-name: AddonActionBarBase.HideTransitionOffsetX"]
  pub unsafe fn base_addon_action_bar_base_hide_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_HIDE_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.HideTransitionOffsetY"]
  pub const BASE_ADDON_ACTION_BAR_BASE_HIDE_TRANSITION_OFFSET_Y_OFFSET: usize = 478;
  #[doc = "source-name: AddonActionBarBase.HideTransitionOffsetY"]
  pub unsafe fn base_addon_action_bar_base_hide_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_HIDE_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.HideTransitionScale"]
  pub const BASE_ADDON_ACTION_BAR_BASE_HIDE_TRANSITION_SCALE_OFFSET: usize = 448;
  #[doc = "source-name: AddonActionBarBase.HideTransitionScale"]
  pub unsafe fn base_addon_action_bar_base_hide_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_HIDE_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.HostId"]
  pub const BASE_ADDON_ACTION_BAR_BASE_HOST_ID_OFFSET: usize = 488;
  #[doc = "source-name: AddonActionBarBase.HostId"]
  pub unsafe fn base_addon_action_bar_base_host_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_HOST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.HudAnchoringInfoIndex"]
  pub const BASE_ADDON_ACTION_BAR_BASE_HUD_ANCHORING_INFO_INDEX_OFFSET: usize = 466;
  #[doc = "source-name: AddonActionBarBase.HudAnchoringInfoIndex"]
  pub unsafe fn base_addon_action_bar_base_hud_anchoring_info_index_ptr(&self) -> *const i8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_HUD_ANCHORING_INFO_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.Id"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ID_OFFSET: usize = 484;
  #[doc = "source-name: AddonActionBarBase.Id"]
  pub unsafe fn base_addon_action_bar_base_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.IsCrossHotbar"]
  pub const BASE_ADDON_ACTION_BAR_BASE_IS_CROSS_HOTBAR_OFFSET: usize = 602;
  #[doc = "source-name: AddonActionBarBase.IsCrossHotbar"]
  pub unsafe fn base_addon_action_bar_base_is_cross_hotbar_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_IS_CROSS_HOTBAR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.IsLocked"]
  pub const BASE_ADDON_ACTION_BAR_BASE_IS_LOCKED_OFFSET: usize = 599;
  #[doc = "source-name: AddonActionBarBase.IsLocked"]
  pub unsafe fn base_addon_action_bar_base_is_locked_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_IS_LOCKED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.IsSharedHotbar"]
  pub const BASE_ADDON_ACTION_BAR_BASE_IS_SHARED_HOTBAR_OFFSET: usize = 600;
  #[doc = "source-name: AddonActionBarBase.IsSharedHotbar"]
  pub unsafe fn base_addon_action_bar_base_is_shared_hotbar_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_IS_SHARED_HOTBAR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.NumBlockingAddons"]
  pub const BASE_ADDON_ACTION_BAR_BASE_NUM_BLOCKING_ADDONS_OFFSET: usize = 441;
  #[doc = "source-name: AddonActionBarBase.NumBlockingAddons"]
  pub unsafe fn base_addon_action_bar_base_num_blocking_addons_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_NUM_BLOCKING_ADDONS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.Param"]
  pub const BASE_ADDON_ACTION_BAR_BASE_PARAM_OFFSET: usize = 424;
  #[doc = "source-name: AddonActionBarBase.Param"]
  pub unsafe fn base_addon_action_bar_base_param_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.ParentId"]
  pub const BASE_ADDON_ACTION_BAR_BASE_PARENT_ID_OFFSET: usize = 486;
  #[doc = "source-name: AddonActionBarBase.ParentId"]
  pub unsafe fn base_addon_action_bar_base_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.RaptureHotbarId"]
  pub const BASE_ADDON_ACTION_BAR_BASE_RAPTURE_HOTBAR_ID_OFFSET: usize = 596;
  #[doc = "source-name: AddonActionBarBase.RaptureHotbarId"]
  pub unsafe fn base_addon_action_bar_base_rapture_hotbar_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_RAPTURE_HOTBAR_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.RootNode"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ROOT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: AddonActionBarBase.RootNode"]
  pub unsafe fn base_addon_action_bar_base_root_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ROOT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.RootNodeTween"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ROOT_NODE_TWEEN_OFFSET: usize = 296;
  #[doc = "source-name: AddonActionBarBase.RootNodeTween"]
  pub unsafe fn base_addon_action_bar_base_root_node_tween_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkSimpleTween {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ROOT_NODE_TWEEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.Scale"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SCALE_OFFSET: usize = 452;
  #[doc = "source-name: AddonActionBarBase.Scale"]
  pub unsafe fn base_addon_action_bar_base_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.ScdResourceIndex"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SCD_RESOURCE_INDEX_OFFSET: usize = 460;
  #[doc = "source-name: AddonActionBarBase.ScdResourceIndex"]
  pub unsafe fn base_addon_action_bar_base_scd_resource_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SCD_RESOURCE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.ShowHideFlags"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SHOW_HIDE_FLAGS_OFFSET: usize = 494;
  #[doc = "source-name: AddonActionBarBase.ShowHideFlags"]
  pub unsafe fn base_addon_action_bar_base_show_hide_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SHOW_HIDE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.ShowSoundEffectId"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SHOW_SOUND_EFFECT_ID_OFFSET: usize = 480;
  #[doc = "source-name: AddonActionBarBase.ShowSoundEffectId"]
  pub unsafe fn base_addon_action_bar_base_show_sound_effect_id_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SHOW_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.ShowTransitionDuration"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SHOW_TRANSITION_DURATION_OFFSET: usize = 428;
  #[doc = "source-name: AddonActionBarBase.ShowTransitionDuration"]
  pub unsafe fn base_addon_action_bar_base_show_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SHOW_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.ShowTransitionOffsetX"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SHOW_TRANSITION_OFFSET_X_OFFSET: usize = 472;
  #[doc = "source-name: AddonActionBarBase.ShowTransitionOffsetX"]
  pub unsafe fn base_addon_action_bar_base_show_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SHOW_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.ShowTransitionOffsetY"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SHOW_TRANSITION_OFFSET_Y_OFFSET: usize = 474;
  #[doc = "source-name: AddonActionBarBase.ShowTransitionOffsetY"]
  pub unsafe fn base_addon_action_bar_base_show_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SHOW_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.ShowTransitionScale"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SHOW_TRANSITION_SCALE_OFFSET: usize = 444;
  #[doc = "source-name: AddonActionBarBase.ShowTransitionScale"]
  pub unsafe fn base_addon_action_bar_base_show_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SHOW_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.SlotCount"]
  pub const BASE_ADDON_ACTION_BAR_BASE_SLOT_COUNT_OFFSET: usize = 598;
  #[doc = "source-name: AddonActionBarBase.SlotCount"]
  pub unsafe fn base_addon_action_bar_base_slot_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_SLOT_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.UiFlagsHideCount"]
  pub const BASE_ADDON_ACTION_BAR_BASE_UI_FLAGS_HIDE_COUNT_OFFSET: usize = 442;
  #[doc = "source-name: AddonActionBarBase.UiFlagsHideCount"]
  pub unsafe fn base_addon_action_bar_base_ui_flags_hide_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_UI_FLAGS_HIDE_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.UldManager"]
  pub const BASE_ADDON_ACTION_BAR_BASE_ULD_MANAGER_OFFSET: usize = 40;
  #[doc = "source-name: AddonActionBarBase.UldManager"]
  pub unsafe fn base_addon_action_bar_base_uld_manager_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.VirtualTable"]
  pub const BASE_ADDON_ACTION_BAR_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AddonActionBarBase.VirtualTable"]
  pub unsafe fn base_addon_action_bar_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::addon_action_bar_base_members::AddonActionBarBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.VisibilityFlags"]
  pub const BASE_ADDON_ACTION_BAR_BASE_VISIBILITY_FLAGS_OFFSET: usize = 462;
  #[doc = "source-name: AddonActionBarBase.VisibilityFlags"]
  pub unsafe fn base_addon_action_bar_base_visibility_flags_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_VISIBILITY_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.WidgetAlignment"]
  pub const BASE_ADDON_ACTION_BAR_BASE_WIDGET_ALIGNMENT_OFFSET: usize = 184;
  #[doc = "source-name: AddonActionBarBase.WidgetAlignment"]
  pub unsafe fn base_addon_action_bar_base_widget_alignment_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkWidgetAlignment {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_WIDGET_ALIGNMENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.WindowCollisionNode"]
  pub const BASE_ADDON_ACTION_BAR_BASE_WINDOW_COLLISION_NODE_OFFSET: usize = 208;
  #[doc = "source-name: AddonActionBarBase.WindowCollisionNode"]
  pub unsafe fn base_addon_action_bar_base_window_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_WINDOW_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.WindowHeaderCollisionNode"]
  pub const BASE_ADDON_ACTION_BAR_BASE_WINDOW_HEADER_COLLISION_NODE_OFFSET: usize = 216;
  #[doc = "source-name: AddonActionBarBase.WindowHeaderCollisionNode"]
  pub unsafe fn base_addon_action_bar_base_window_header_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_WINDOW_HEADER_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.WindowNode"]
  pub const BASE_ADDON_ACTION_BAR_BASE_WINDOW_NODE_OFFSET: usize = 288;
  #[doc = "source-name: AddonActionBarBase.WindowNode"]
  pub unsafe fn base_addon_action_bar_base_window_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_WINDOW_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.X"]
  pub const BASE_ADDON_ACTION_BAR_BASE_X_OFFSET: usize = 468;
  #[doc = "source-name: AddonActionBarBase.X"]
  pub unsafe fn base_addon_action_bar_base_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonActionBarX {
  #[doc = "source-name: AddonActionBarBase.Y"]
  pub const BASE_ADDON_ACTION_BAR_BASE_Y_OFFSET: usize = 470;
  #[doc = "source-name: AddonActionBarBase.Y"]
  pub unsafe fn base_addon_action_bar_base_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_ACTION_BAR_BASE_Y_OFFSET)
      .cast()
  }
}
