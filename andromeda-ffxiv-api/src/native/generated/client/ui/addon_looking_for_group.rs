// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AddonLookingForGroup {
  pub __storage: [u8; 26048]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase"]
  pub const ADDON_LOOKING_FOR_GROUP_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AddonLookingForGroupBase"]
  pub unsafe fn addon_looking_for_group_base(&self) -> crate::native::client::ui::AddonLookingForGroupBase {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ADDON_LOOKING_FOR_GROUP_BASE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AddonLookingForGroupBase"]
  pub unsafe fn set_addon_looking_for_group_base(
    &mut self,
    value: crate::native::client::ui::AddonLookingForGroupBase
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ADDON_LOOKING_FOR_GROUP_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AdvancedSearchButton"]
  pub const ADVANCED_SEARCH_BUTTON_OFFSET: usize = 25568;
  #[doc = "source-name: AdvancedSearchButton"]
  pub unsafe fn advanced_search_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADVANCED_SEARCH_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: AdvancedSearchButton"]
  pub unsafe fn set_advanced_search_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ADVANCED_SEARCH_BUTTON_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: CompactViewList"]
  pub const COMPACT_VIEW_LIST_OFFSET: usize = 25440;
  #[doc = "source-name: CompactViewList"]
  pub unsafe fn compact_view_list(&self) -> *mut crate::native::component::gui::AtkComponentList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPACT_VIEW_LIST_OFFSET).cast())
  }
  #[doc = "source-name: CompactViewList"]
  pub unsafe fn set_compact_view_list(&mut self, value: *mut crate::native::component::gui::AtkComponentList) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPACT_VIEW_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: CurrentPageTextNode"]
  pub const CURRENT_PAGE_TEXT_NODE_OFFSET: usize = 25640;
  #[doc = "source-name: CurrentPageTextNode"]
  pub unsafe fn current_page_text_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_PAGE_TEXT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentPageTextNode"]
  pub unsafe fn set_current_page_text_node(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_PAGE_TEXT_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: DisplaySettingsButton"]
  pub const DISPLAY_SETTINGS_BUTTON_OFFSET: usize = 25624;
  #[doc = "source-name: DisplaySettingsButton"]
  pub unsafe fn display_settings_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISPLAY_SETTINGS_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: DisplaySettingsButton"]
  pub unsafe fn set_display_settings_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DISPLAY_SETTINGS_BUTTON_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: FilterSettingsButton"]
  pub const FILTER_SETTINGS_BUTTON_OFFSET: usize = 25616;
  #[doc = "source-name: FilterSettingsButton"]
  pub unsafe fn filter_settings_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FILTER_SETTINGS_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: FilterSettingsButton"]
  pub unsafe fn set_filter_settings_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FILTER_SETTINGS_BUTTON_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: ListDisplayModeButton"]
  pub const LIST_DISPLAY_MODE_BUTTON_OFFSET: usize = 25632;
  #[doc = "source-name: ListDisplayModeButton"]
  pub unsafe fn list_display_mode_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LIST_DISPLAY_MODE_BUTTON_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ListDisplayModeButton"]
  pub unsafe fn set_list_display_mode_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LIST_DISPLAY_MODE_BUTTON_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: NextPageButton"]
  pub const NEXT_PAGE_BUTTON_OFFSET: usize = 25600;
  #[doc = "source-name: NextPageButton"]
  pub unsafe fn next_page_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEXT_PAGE_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: NextPageButton"]
  pub unsafe fn set_next_page_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NEXT_PAGE_BUTTON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: PreviousPageButton"]
  pub const PREVIOUS_PAGE_BUTTON_OFFSET: usize = 25608;
  #[doc = "source-name: PreviousPageButton"]
  pub unsafe fn previous_page_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PREVIOUS_PAGE_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: PreviousPageButton"]
  pub unsafe fn set_previous_page_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PREVIOUS_PAGE_BUTTON_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: RecruitMembersButton"]
  pub const RECRUIT_MEMBERS_BUTTON_OFFSET: usize = 25560;
  #[doc = "source-name: RecruitMembersButton"]
  pub unsafe fn recruit_members_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECRUIT_MEMBERS_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: RecruitMembersButton"]
  pub unsafe fn set_recruit_members_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RECRUIT_MEMBERS_BUTTON_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: RecruiterSearchButton"]
  pub const RECRUITER_SEARCH_BUTTON_OFFSET: usize = 25592;
  #[doc = "source-name: RecruiterSearchButton"]
  pub unsafe fn recruiter_search_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECRUITER_SEARCH_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: RecruiterSearchButton"]
  pub unsafe fn set_recruiter_search_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RECRUITER_SEARCH_BUTTON_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: RefreshResultsButton"]
  pub const REFRESH_RESULTS_BUTTON_OFFSET: usize = 25576;
  #[doc = "source-name: RefreshResultsButton"]
  pub unsafe fn refresh_results_button(&self) -> *mut crate::native::component::gui::AtkComponentButton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REFRESH_RESULTS_BUTTON_OFFSET).cast())
  }
  #[doc = "source-name: RefreshResultsButton"]
  pub unsafe fn set_refresh_results_button(&mut self, value: *mut crate::native::component::gui::AtkComponentButton) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REFRESH_RESULTS_BUTTON_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: ResultsCountTextNode"]
  pub const RESULTS_COUNT_TEXT_NODE_OFFSET: usize = 25944;
  #[doc = "source-name: ResultsCountTextNode"]
  pub unsafe fn results_count_text_node(&self) -> *mut crate::native::component::gui::AtkTextNode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESULTS_COUNT_TEXT_NODE_OFFSET).cast())
  }
  #[doc = "source-name: ResultsCountTextNode"]
  pub unsafe fn set_results_count_text_node(&mut self, value: *mut crate::native::component::gui::AtkTextNode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RESULTS_COUNT_TEXT_NODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: SortDirectionDropDown"]
  pub const SORT_DIRECTION_DROP_DOWN_OFFSET: usize = 25552;
  #[doc = "source-name: SortDirectionDropDown"]
  pub unsafe fn sort_direction_drop_down(&self) -> *mut crate::native::component::gui::AtkComponentDropDownList {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SORT_DIRECTION_DROP_DOWN_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SortDirectionDropDown"]
  pub unsafe fn set_sort_direction_drop_down(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentDropDownList
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SORT_DIRECTION_DROP_DOWN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: StandardViewList"]
  pub const STANDARD_VIEW_LIST_OFFSET: usize = 25432;
  #[doc = "source-name: StandardViewList"]
  pub unsafe fn standard_view_list(&self) -> *mut crate::native::component::gui::AtkComponentList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STANDARD_VIEW_LIST_OFFSET).cast())
  }
  #[doc = "source-name: StandardViewList"]
  pub unsafe fn set_standard_view_list(&mut self, value: *mut crate::native::component::gui::AtkComponentList) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::STANDARD_VIEW_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::addon_looking_for_group_members::AddonLookingForGroupVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::addon_looking_for_group_members::AddonLookingForGroupVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: _categoryButtons"]
  pub const _CATEGORY_BUTTONS_OFFSET: usize = 25648;
  #[doc = "source-name: _categoryButtons"]
  pub unsafe fn _category_buttons(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton; 17] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CATEGORY_BUTTONS_OFFSET).cast())
  }
  #[doc = "source-name: _categoryButtons"]
  pub unsafe fn set__category_buttons(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton; 17]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CATEGORY_BUTTONS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: _categoryCountTextNodes"]
  pub const _CATEGORY_COUNT_TEXT_NODES_OFFSET: usize = 25784;
  #[doc = "source-name: _categoryCountTextNodes"]
  pub unsafe fn _category_count_text_nodes(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atktextnode; 17] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_CATEGORY_COUNT_TEXT_NODES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _categoryCountTextNodes"]
  pub unsafe fn set__category_count_text_nodes(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atktextnode; 17]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_CATEGORY_COUNT_TEXT_NODES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: _worldSelectButtons"]
  pub const _WORLD_SELECT_BUTTONS_OFFSET: usize = 25920;
  #[doc = "source-name: _worldSelectButtons"]
  pub unsafe fn _world_select_buttons(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_WORLD_SELECT_BUTTONS_OFFSET).cast())
  }
  #[doc = "source-name: _worldSelectButtons"]
  pub unsafe fn set__world_select_buttons(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton; 3]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_WORLD_SELECT_BUTTONS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.Alpha"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_ALPHA_OFFSET: usize = 493;
  #[doc = "source-name: AddonLookingForGroupBase.Alpha"]
  pub unsafe fn base_addon_looking_for_group_base_alpha_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_ALPHA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.AtkUnitBase"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_ATK_UNIT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AddonLookingForGroupBase.AtkUnitBase"]
  pub unsafe fn base_addon_looking_for_group_base_atk_unit_base_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUnitBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_ATK_UNIT_BASE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.AtkValues"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_ATK_VALUES_OFFSET: usize = 376;
  #[doc = "source-name: AddonLookingForGroupBase.AtkValues"]
  pub unsafe fn base_addon_looking_for_group_base_atk_values_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkValue {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_ATK_VALUES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.AtkValuesCount"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_ATK_VALUES_COUNT_OFFSET: usize = 482;
  #[doc = "source-name: AddonLookingForGroupBase.AtkValuesCount"]
  pub unsafe fn base_addon_looking_for_group_base_atk_values_count_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_ATK_VALUES_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.BlockedParentId"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_BLOCKED_PARENT_ID_OFFSET: usize = 490;
  #[doc = "source-name: AddonLookingForGroupBase.BlockedParentId"]
  pub unsafe fn base_addon_looking_for_group_base_blocked_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_BLOCKED_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.CachedAtkValueStrings"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_CACHED_ATK_VALUE_STRINGS_OFFSET: usize = 384;
  #[doc = "source-name: AddonLookingForGroupBase.CachedAtkValueStrings"]
  pub unsafe fn base_addon_looking_for_group_base_cached_atk_value_strings_ptr(
    &self
  ) -> *const crate::native::std::StdVector__interopgenerator_runtime_cstringpointer {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_CACHED_ATK_VALUE_STRINGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.CollisionNodeList"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_COLLISION_NODE_LIST_OFFSET: usize = 496;
  #[doc = "source-name: AddonLookingForGroupBase.CollisionNodeList"]
  pub unsafe fn base_addon_looking_for_group_base_collision_node_list_ptr(
    &self
  ) -> *const *mut *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_COLLISION_NODE_LIST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.CollisionNodeListCount"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_COLLISION_NODE_LIST_COUNT_OFFSET: usize = 504;
  #[doc = "source-name: AddonLookingForGroupBase.CollisionNodeListCount"]
  pub unsafe fn base_addon_looking_for_group_base_collision_node_list_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_COLLISION_NODE_LIST_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.ComponentFocusNode"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_COMPONENT_FOCUS_NODE_OFFSET: usize = 256;
  #[doc = "source-name: AddonLookingForGroupBase.ComponentFocusNode"]
  pub unsafe fn base_addon_looking_for_group_base_component_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_COMPONENT_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.CurrentDropDownOwnerNode"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET: usize = 280;
  #[doc = "source-name: AddonLookingForGroupBase.CurrentDropDownOwnerNode"]
  pub unsafe fn base_addon_looking_for_group_base_current_drop_down_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_CURRENT_DROP_DOWN_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.CursorNavigationOwnIndex"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_CURSOR_NAVIGATION_OWN_INDEX_OFFSET: usize = 492;
  #[doc = "source-name: AddonLookingForGroupBase.CursorNavigationOwnIndex"]
  pub unsafe fn base_addon_looking_for_group_base_cursor_navigation_own_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_CURSOR_NAVIGATION_OWN_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.CursorTarget"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_CURSOR_TARGET_OFFSET: usize = 240;
  #[doc = "source-name: AddonLookingForGroupBase.CursorTarget"]
  pub unsafe fn base_addon_looking_for_group_base_cursor_target_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_CURSOR_TARGET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.DrawOrderIndex"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_DRAW_ORDER_INDEX_OFFSET: usize = 464;
  #[doc = "source-name: AddonLookingForGroupBase.DrawOrderIndex"]
  pub unsafe fn base_addon_looking_for_group_base_draw_order_index_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_DRAW_ORDER_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.Flags198"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS198_OFFSET: usize = 408;
  #[doc = "source-name: AddonLookingForGroupBase.Flags198"]
  pub unsafe fn base_addon_looking_for_group_base_flags198_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS198_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.Flags1A0"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS1A0_OFFSET: usize = 416;
  #[doc = "source-name: AddonLookingForGroupBase.Flags1A0"]
  pub unsafe fn base_addon_looking_for_group_base_flags1a0_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS1A0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.Flags1A1"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS1A1_OFFSET: usize = 417;
  #[doc = "source-name: AddonLookingForGroupBase.Flags1A1"]
  pub unsafe fn base_addon_looking_for_group_base_flags1a1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS1A1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.Flags1A2"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS1A2_OFFSET: usize = 418;
  #[doc = "source-name: AddonLookingForGroupBase.Flags1A2"]
  pub unsafe fn base_addon_looking_for_group_base_flags1a2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS1A2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.Flags1A3"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS1A3_OFFSET: usize = 419;
  #[doc = "source-name: AddonLookingForGroupBase.Flags1A3"]
  pub unsafe fn base_addon_looking_for_group_base_flags1a3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS1A3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.Flags1A4"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS1A4_OFFSET: usize = 420;
  #[doc = "source-name: AddonLookingForGroupBase.Flags1A4"]
  pub unsafe fn base_addon_looking_for_group_base_flags1a4_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS1A4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.Flags1A5"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS1A5_OFFSET: usize = 421;
  #[doc = "source-name: AddonLookingForGroupBase.Flags1A5"]
  pub unsafe fn base_addon_looking_for_group_base_flags1a5_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS1A5_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.Flags1B4"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS1B4_OFFSET: usize = 436;
  #[doc = "source-name: AddonLookingForGroupBase.Flags1B4"]
  pub unsafe fn base_addon_looking_for_group_base_flags1b4_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS1B4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.Flags1C8"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS1C8_OFFSET: usize = 456;
  #[doc = "source-name: AddonLookingForGroupBase.Flags1C8"]
  pub unsafe fn base_addon_looking_for_group_base_flags1c8_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_FLAGS1C8_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.FocusNode"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_FOCUS_NODE_OFFSET: usize = 248;
  #[doc = "source-name: AddonLookingForGroupBase.FocusNode"]
  pub unsafe fn base_addon_looking_for_group_base_focus_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_FOCUS_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.HUDScaleTableIndex"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_HUD_SCALE_TABLE_INDEX_OFFSET: usize = 461;
  #[doc = "source-name: AddonLookingForGroupBase.HUDScaleTableIndex"]
  pub unsafe fn base_addon_looking_for_group_base_hud_scale_table_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_HUD_SCALE_TABLE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.HideTransitionDuration"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_HIDE_TRANSITION_DURATION_OFFSET: usize = 432;
  #[doc = "source-name: AddonLookingForGroupBase.HideTransitionDuration"]
  pub unsafe fn base_addon_looking_for_group_base_hide_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_HIDE_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.HideTransitionOffsetX"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_HIDE_TRANSITION_OFFSET_X_OFFSET: usize = 476;
  #[doc = "source-name: AddonLookingForGroupBase.HideTransitionOffsetX"]
  pub unsafe fn base_addon_looking_for_group_base_hide_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_HIDE_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.HideTransitionOffsetY"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_HIDE_TRANSITION_OFFSET_Y_OFFSET: usize = 478;
  #[doc = "source-name: AddonLookingForGroupBase.HideTransitionOffsetY"]
  pub unsafe fn base_addon_looking_for_group_base_hide_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_HIDE_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.HideTransitionScale"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_HIDE_TRANSITION_SCALE_OFFSET: usize = 448;
  #[doc = "source-name: AddonLookingForGroupBase.HideTransitionScale"]
  pub unsafe fn base_addon_looking_for_group_base_hide_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_HIDE_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.HostId"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_HOST_ID_OFFSET: usize = 488;
  #[doc = "source-name: AddonLookingForGroupBase.HostId"]
  pub unsafe fn base_addon_looking_for_group_base_host_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_HOST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.HudAnchoringInfoIndex"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_HUD_ANCHORING_INFO_INDEX_OFFSET: usize = 466;
  #[doc = "source-name: AddonLookingForGroupBase.HudAnchoringInfoIndex"]
  pub unsafe fn base_addon_looking_for_group_base_hud_anchoring_info_index_ptr(&self) -> *const i8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_HUD_ANCHORING_INFO_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.Id"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_ID_OFFSET: usize = 484;
  #[doc = "source-name: AddonLookingForGroupBase.Id"]
  pub unsafe fn base_addon_looking_for_group_base_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.NumBlockingAddons"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_NUM_BLOCKING_ADDONS_OFFSET: usize = 441;
  #[doc = "source-name: AddonLookingForGroupBase.NumBlockingAddons"]
  pub unsafe fn base_addon_looking_for_group_base_num_blocking_addons_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_NUM_BLOCKING_ADDONS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.Param"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_PARAM_OFFSET: usize = 424;
  #[doc = "source-name: AddonLookingForGroupBase.Param"]
  pub unsafe fn base_addon_looking_for_group_base_param_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.ParentId"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_PARENT_ID_OFFSET: usize = 486;
  #[doc = "source-name: AddonLookingForGroupBase.ParentId"]
  pub unsafe fn base_addon_looking_for_group_base_parent_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_PARENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.RootNode"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_ROOT_NODE_OFFSET: usize = 200;
  #[doc = "source-name: AddonLookingForGroupBase.RootNode"]
  pub unsafe fn base_addon_looking_for_group_base_root_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_ROOT_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.RootNodeTween"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_ROOT_NODE_TWEEN_OFFSET: usize = 296;
  #[doc = "source-name: AddonLookingForGroupBase.RootNodeTween"]
  pub unsafe fn base_addon_looking_for_group_base_root_node_tween_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkSimpleTween {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_ROOT_NODE_TWEEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.Scale"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_SCALE_OFFSET: usize = 452;
  #[doc = "source-name: AddonLookingForGroupBase.Scale"]
  pub unsafe fn base_addon_looking_for_group_base_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.ScdResourceIndex"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_SCD_RESOURCE_INDEX_OFFSET: usize = 460;
  #[doc = "source-name: AddonLookingForGroupBase.ScdResourceIndex"]
  pub unsafe fn base_addon_looking_for_group_base_scd_resource_index_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_SCD_RESOURCE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.ShowHideFlags"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_SHOW_HIDE_FLAGS_OFFSET: usize = 494;
  #[doc = "source-name: AddonLookingForGroupBase.ShowHideFlags"]
  pub unsafe fn base_addon_looking_for_group_base_show_hide_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_SHOW_HIDE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.ShowSoundEffectId"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_SHOW_SOUND_EFFECT_ID_OFFSET: usize = 480;
  #[doc = "source-name: AddonLookingForGroupBase.ShowSoundEffectId"]
  pub unsafe fn base_addon_looking_for_group_base_show_sound_effect_id_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_SHOW_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.ShowTransitionDuration"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_SHOW_TRANSITION_DURATION_OFFSET: usize = 428;
  #[doc = "source-name: AddonLookingForGroupBase.ShowTransitionDuration"]
  pub unsafe fn base_addon_looking_for_group_base_show_transition_duration_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_SHOW_TRANSITION_DURATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.ShowTransitionOffsetX"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_SHOW_TRANSITION_OFFSET_X_OFFSET: usize = 472;
  #[doc = "source-name: AddonLookingForGroupBase.ShowTransitionOffsetX"]
  pub unsafe fn base_addon_looking_for_group_base_show_transition_offset_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_SHOW_TRANSITION_OFFSET_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.ShowTransitionOffsetY"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_SHOW_TRANSITION_OFFSET_Y_OFFSET: usize = 474;
  #[doc = "source-name: AddonLookingForGroupBase.ShowTransitionOffsetY"]
  pub unsafe fn base_addon_looking_for_group_base_show_transition_offset_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_SHOW_TRANSITION_OFFSET_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.ShowTransitionScale"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_SHOW_TRANSITION_SCALE_OFFSET: usize = 444;
  #[doc = "source-name: AddonLookingForGroupBase.ShowTransitionScale"]
  pub unsafe fn base_addon_looking_for_group_base_show_transition_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_SHOW_TRANSITION_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.UiFlagsHideCount"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_UI_FLAGS_HIDE_COUNT_OFFSET: usize = 442;
  #[doc = "source-name: AddonLookingForGroupBase.UiFlagsHideCount"]
  pub unsafe fn base_addon_looking_for_group_base_ui_flags_hide_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_UI_FLAGS_HIDE_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.UldManager"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_ULD_MANAGER_OFFSET: usize = 40;
  #[doc = "source-name: AddonLookingForGroupBase.UldManager"]
  pub unsafe fn base_addon_looking_for_group_base_uld_manager_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.VirtualTable"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AddonLookingForGroupBase.VirtualTable"]
  pub unsafe fn base_addon_looking_for_group_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::addon_looking_for_group_base_members::AddonLookingForGroupBaseVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.VisibilityFlags"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_VISIBILITY_FLAGS_OFFSET: usize = 462;
  #[doc = "source-name: AddonLookingForGroupBase.VisibilityFlags"]
  pub unsafe fn base_addon_looking_for_group_base_visibility_flags_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_VISIBILITY_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.WidgetAlignment"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_WIDGET_ALIGNMENT_OFFSET: usize = 184;
  #[doc = "source-name: AddonLookingForGroupBase.WidgetAlignment"]
  pub unsafe fn base_addon_looking_for_group_base_widget_alignment_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkWidgetAlignment {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_WIDGET_ALIGNMENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.WindowCollisionNode"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_WINDOW_COLLISION_NODE_OFFSET: usize = 208;
  #[doc = "source-name: AddonLookingForGroupBase.WindowCollisionNode"]
  pub unsafe fn base_addon_looking_for_group_base_window_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_WINDOW_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.WindowHeaderCollisionNode"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_WINDOW_HEADER_COLLISION_NODE_OFFSET: usize = 216;
  #[doc = "source-name: AddonLookingForGroupBase.WindowHeaderCollisionNode"]
  pub unsafe fn base_addon_looking_for_group_base_window_header_collision_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkCollisionNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_WINDOW_HEADER_COLLISION_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.WindowNode"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_WINDOW_NODE_OFFSET: usize = 288;
  #[doc = "source-name: AddonLookingForGroupBase.WindowNode"]
  pub unsafe fn base_addon_looking_for_group_base_window_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_WINDOW_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.X"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_X_OFFSET: usize = 468;
  #[doc = "source-name: AddonLookingForGroupBase.X"]
  pub unsafe fn base_addon_looking_for_group_base_x_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AddonLookingForGroup {
  #[doc = "source-name: AddonLookingForGroupBase.Y"]
  pub const BASE_ADDON_LOOKING_FOR_GROUP_BASE_Y_OFFSET: usize = 470;
  #[doc = "source-name: AddonLookingForGroupBase.Y"]
  pub unsafe fn base_addon_looking_for_group_base_y_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ADDON_LOOKING_FOR_GROUP_BASE_Y_OFFSET)
      .cast()
  }
}
