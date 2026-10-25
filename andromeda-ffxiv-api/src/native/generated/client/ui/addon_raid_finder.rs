// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonRaidFinder {
  pub __storage: [u8; 3984]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
  #[doc = "source-name: AddonControl"]
  pub const ADDON_CONTROL_OFFSET: usize = 568;
  #[doc = "source-name: AddonControl"]
  pub unsafe fn addon_control(&self) -> crate::native::component::gui::AtkAddonControl {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_CONTROL_OFFSET).cast())
  }
  #[doc = "source-name: AddonControl"]
  pub unsafe fn set_addon_control(&mut self, value: crate::native::component::gui::AtkAddonControl) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADDON_CONTROL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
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
impl AddonRaidFinder {
  #[doc = "source-name: CategoryDescriptionComponent"]
  pub const CATEGORY_DESCRIPTION_COMPONENT_OFFSET: usize = 680;
  #[doc = "source-name: CategoryDescriptionComponent"]
  pub unsafe fn category_description_component(&self) -> *mut crate::native::component::gui::AtkComponentNode {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CATEGORY_DESCRIPTION_COMPONENT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CategoryDescriptionComponent"]
  pub unsafe fn set_category_description_component(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentNode
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CATEGORY_DESCRIPTION_COMPONENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
  #[doc = "source-name: CategoryDescriptionScrollBar"]
  pub const CATEGORY_DESCRIPTION_SCROLL_BAR_OFFSET: usize = 688;
  #[doc = "source-name: CategoryDescriptionScrollBar"]
  pub unsafe fn category_description_scroll_bar(&self) -> *mut crate::native::component::gui::AtkComponentScrollBar {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CATEGORY_DESCRIPTION_SCROLL_BAR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CategoryDescriptionScrollBar"]
  pub unsafe fn set_category_description_scroll_bar(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentScrollBar
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CATEGORY_DESCRIPTION_SCROLL_BAR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
  #[doc = "source-name: DutyList"]
  pub const DUTY_LIST_OFFSET: usize = 672;
  #[doc = "source-name: DutyList"]
  pub unsafe fn duty_list(&self) -> *mut crate::native::component::gui::AtkComponentList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DUTY_LIST_OFFSET).cast())
  }
  #[doc = "source-name: DutyList"]
  pub unsafe fn set_duty_list(&mut self, value: *mut crate::native::component::gui::AtkComponentList) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DUTY_LIST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
  #[doc = "source-name: DutyTypeButton"]
  pub const DUTY_TYPE_BUTTON_OFFSET: usize = 720;
  #[doc = "source-name: DutyTypeButton"]
  pub unsafe fn duty_type_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DUTY_TYPE_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: DutyTypeButton"]
  pub unsafe fn set_duty_type_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DUTY_TYPE_BUTTON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
  #[doc = "source-name: HighlightedRow"]
  pub const HIGHLIGHTED_ROW_OFFSET: usize = 1388;
  #[doc = "source-name: HighlightedRow"]
  pub unsafe fn highlighted_row(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HIGHLIGHTED_ROW_OFFSET).cast())
  }
  #[doc = "source-name: HighlightedRow"]
  pub unsafe fn set_highlighted_row(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HIGHLIGHTED_ROW_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
  #[doc = "source-name: ItemLevelText"]
  pub const ITEM_LEVEL_TEXT_OFFSET: usize = 696;
  #[doc = "source-name: ItemLevelText"]
  pub unsafe fn item_level_text(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_LEVEL_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: ItemLevelText"]
  pub unsafe fn set_item_level_text(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ITEM_LEVEL_TEXT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
  #[doc = "source-name: NumDisplayedEntries"]
  pub const NUM_DISPLAYED_ENTRIES_OFFSET: usize = 1396;
  #[doc = "source-name: NumDisplayedEntries"]
  pub unsafe fn num_displayed_entries(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_DISPLAYED_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: NumDisplayedEntries"]
  pub unsafe fn set_num_displayed_entries(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NUM_DISPLAYED_ENTRIES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
  #[doc = "source-name: OrderByDropDownList"]
  pub const ORDER_BY_DROP_DOWN_LIST_OFFSET: usize = 712;
  #[doc = "source-name: OrderByDropDownList"]
  pub unsafe fn order_by_drop_down_list(&self) -> *mut crate::native::component::gui::AtkComponentDropDownList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ORDER_BY_DROP_DOWN_LIST_OFFSET).cast())
  }
  #[doc = "source-name: OrderByDropDownList"]
  pub unsafe fn set_order_by_drop_down_list(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentDropDownList
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ORDER_BY_DROP_DOWN_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
  #[doc = "source-name: RaidsTooltipString"]
  pub const RAIDS_TOOLTIP_STRING_OFFSET: usize = 920;
  #[doc = "source-name: RaidsTooltipString"]
  pub unsafe fn raids_tooltip_string(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RAIDS_TOOLTIP_STRING_OFFSET).cast())
  }
  #[doc = "source-name: RaidsTooltipString"]
  pub unsafe fn set_raids_tooltip_string(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RAIDS_TOOLTIP_STRING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
  #[doc = "source-name: SelectedTab"]
  pub const SELECTED_TAB_OFFSET: usize = 1400;
  #[doc = "source-name: SelectedTab"]
  pub unsafe fn selected_tab(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_TAB_OFFSET).cast())
  }
  #[doc = "source-name: SelectedTab"]
  pub unsafe fn set_selected_tab(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SELECTED_TAB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
  #[doc = "source-name: TrialsTooltipString"]
  pub const TRIALS_TOOLTIP_STRING_OFFSET: usize = 1024;
  #[doc = "source-name: TrialsTooltipString"]
  pub unsafe fn trials_tooltip_string(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRIALS_TOOLTIP_STRING_OFFSET).cast())
  }
  #[doc = "source-name: TrialsTooltipString"]
  pub unsafe fn set_trials_tooltip_string(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TRIALS_TOOLTIP_STRING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
  #[doc = "source-name: UltimatesTooltipString"]
  pub const ULTIMATES_TOOLTIP_STRING_OFFSET: usize = 1232;
  #[doc = "source-name: UltimatesTooltipString"]
  pub unsafe fn ultimates_tooltip_string(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ULTIMATES_TOOLTIP_STRING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: UltimatesTooltipString"]
  pub unsafe fn set_ultimates_tooltip_string(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ULTIMATES_TOOLTIP_STRING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
  #[doc = "source-name: UnselectButton"]
  pub const UNSELECT_BUTTON_OFFSET: usize = 704;
  #[doc = "source-name: UnselectButton"]
  pub unsafe fn unselect_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNSELECT_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: UnselectButton"]
  pub unsafe fn set_unselect_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNSELECT_BUTTON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::addon_raid_finder_members::AddonRaidFinderVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::addon_raid_finder_members::AddonRaidFinderVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
  #[doc = "source-name: _entries"]
  pub const _ENTRIES_OFFSET: usize = 1408;
  #[doc = "source-name: _entries"]
  pub unsafe fn _entries(&self) -> [crate::native::client::ui::RaidFinderDutyEntry; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: _entries"]
  pub unsafe fn set__entries(&mut self, value: [crate::native::client::ui::RaidFinderDutyEntry; 8]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ENTRIES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
  #[doc = "source-name: _tabTooltipStrings"]
  pub const _TAB_TOOLTIP_STRINGS_OFFSET: usize = 920;
  #[doc = "source-name: _tabTooltipStrings"]
  pub unsafe fn _tab_tooltip_strings(&self) -> [crate::native::client::system::string::Utf8String; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TAB_TOOLTIP_STRINGS_OFFSET).cast())
  }
  #[doc = "source-name: _tabTooltipStrings"]
  pub unsafe fn set__tab_tooltip_strings(&mut self, value: [crate::native::client::system::string::Utf8String; 4]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_TAB_TOOLTIP_STRINGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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
impl AddonRaidFinder {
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

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RaidFinderDutyEntry {
  #[doc = "source-name: DutyName"]
  pub duty_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: DutyLevel"]
  pub duty_level: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: CurrentlyRecruitingPartiesCount"]
  pub currently_recruiting_parties_count: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::ui::RaidFinderEntryFlags,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RaidFinderEntryFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaidFinderEntryFlags {
  #[doc = "source-name: AvailableForSelection"]
  pub const AVAILABLE_FOR_SELECTION: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaidFinderEntryFlags {
  #[doc = "source-name: Extreme"]
  pub const EXTREME: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaidFinderEntryFlags {
  #[doc = "source-name: Locked"]
  pub const LOCKED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaidFinderEntryFlags {
  #[doc = "source-name: Selected"]
  pub const SELECTED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaidFinderEntryFlags {
  #[doc = "source-name: Ultimate"]
  pub const ULTIMATE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaidFinderEntryFlags {
  #[doc = "source-name: Unreal"]
  pub const UNREAL: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaidFinderEntryFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
