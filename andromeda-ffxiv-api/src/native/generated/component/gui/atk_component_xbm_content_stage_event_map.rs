// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkComponentXBMContentStageEventMap {
  pub __storage: [u8; 2408]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: AtkComponentBase"]
  pub const ATK_COMPONENT_BASE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentBase"]
  pub unsafe fn atk_component_base(&self) -> crate::native::component::gui::AtkComponentBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_COMPONENT_BASE_OFFSET).cast())
  }
  #[doc = "source-name: AtkComponentBase"]
  pub unsafe fn set_atk_component_base(&mut self, value: crate::native::component::gui::AtkComponentBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_COMPONENT_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: CurrentEventIndex"]
  pub const CURRENT_EVENT_INDEX_OFFSET: usize = 2393;
  #[doc = "source-name: CurrentEventIndex"]
  pub unsafe fn current_event_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_EVENT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: CurrentEventIndex"]
  pub unsafe fn set_current_event_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_EVENT_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: CurrentEventMarkerComponent"]
  pub const CURRENT_EVENT_MARKER_COMPONENT_OFFSET: usize = 2368;
  #[doc = "source-name: CurrentEventMarkerComponent"]
  pub unsafe fn current_event_marker_component(&self) -> *mut crate::native::component::gui::AtkComponentBase {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_EVENT_MARKER_COMPONENT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentEventMarkerComponent"]
  pub unsafe fn set_current_event_marker_component(
    &mut self,
    value: *mut crate::native::component::gui::AtkComponentBase
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_EVENT_MARKER_COMPONENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: EventMapEntries"]
  pub const EVENT_MAP_ENTRIES_OFFSET: usize = 2376;
  #[doc = "source-name: EventMapEntries"]
  pub unsafe fn event_map_entries(
    &self
  ) -> *mut crate::native::component::gui::atk_component_xbm_content_stage_event_map_members::EventMapRowEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_MAP_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: EventMapEntries"]
  pub unsafe fn set_event_map_entries(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_xbm_content_stage_event_map_members::EventMapRowEntry
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_MAP_ENTRIES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: EventMapEntryCapacity"]
  pub const EVENT_MAP_ENTRY_CAPACITY_OFFSET: usize = 2384;
  #[doc = "source-name: EventMapEntryCapacity"]
  pub unsafe fn event_map_entry_capacity(&self) -> u64 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EVENT_MAP_ENTRY_CAPACITY_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: EventMapEntryCapacity"]
  pub unsafe fn set_event_map_entry_capacity(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EVENT_MAP_ENTRY_CAPACITY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: EventMapEntryCount"]
  pub const EVENT_MAP_ENTRY_COUNT_OFFSET: usize = 2392;
  #[doc = "source-name: EventMapEntryCount"]
  pub unsafe fn event_map_entry_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_MAP_ENTRY_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: EventMapEntryCount"]
  pub unsafe fn set_event_map_entry_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EVENT_MAP_ENTRY_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: GridHalfSize"]
  pub const GRID_HALF_SIZE_OFFSET: usize = 2354;
  #[doc = "source-name: GridHalfSize"]
  pub unsafe fn grid_half_size(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRID_HALF_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: GridHalfSize"]
  pub unsafe fn set_grid_half_size(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GRID_HALF_SIZE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: GridSize"]
  pub const GRID_SIZE_OFFSET: usize = 2352;
  #[doc = "source-name: GridSize"]
  pub unsafe fn grid_size(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRID_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: GridSize"]
  pub unsafe fn set_grid_size(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GRID_SIZE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: IsEventMapLoaded"]
  pub const IS_EVENT_MAP_LOADED_OFFSET: usize = 2394;
  #[doc = "source-name: IsEventMapLoaded"]
  pub unsafe fn is_event_map_loaded(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_EVENT_MAP_LOADED_OFFSET).cast())
  }
  #[doc = "source-name: IsEventMapLoaded"]
  pub unsafe fn set_is_event_map_loaded(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_EVENT_MAP_LOADED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: IsEventMapLoading"]
  pub const IS_EVENT_MAP_LOADING_OFFSET: usize = 2396;
  #[doc = "source-name: IsEventMapLoading"]
  pub unsafe fn is_event_map_loading(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_EVENT_MAP_LOADING_OFFSET).cast())
  }
  #[doc = "source-name: IsEventMapLoading"]
  pub unsafe fn set_is_event_map_loading(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_EVENT_MAP_LOADING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: LoadState"]
  pub const LOAD_STATE_OFFSET: usize = 2360;
  #[doc = "source-name: LoadState"]
  pub unsafe fn load_state(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOAD_STATE_OFFSET).cast())
  }
  #[doc = "source-name: LoadState"]
  pub unsafe fn set_load_state(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOAD_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: SheetWaiter"]
  pub const SHEET_WAITER_OFFSET: usize = 2400;
  #[doc = "source-name: SheetWaiter"]
  pub unsafe fn sheet_waiter(&self) -> *mut crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_WAITER_OFFSET).cast())
  }
  #[doc = "source-name: SheetWaiter"]
  pub unsafe fn set_sheet_waiter(&mut self, value: *mut crate::native::common::component::excel::ExcelSheetWaiter) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHEET_WAITER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: ShouldReloadEventMap"]
  pub const SHOULD_RELOAD_EVENT_MAP_OFFSET: usize = 2395;
  #[doc = "source-name: ShouldReloadEventMap"]
  pub unsafe fn should_reload_event_map(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOULD_RELOAD_EVENT_MAP_OFFSET).cast())
  }
  #[doc = "source-name: ShouldReloadEventMap"]
  pub unsafe fn set_should_reload_event_map(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOULD_RELOAD_EVENT_MAP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: UseEventHandlerState"]
  pub const USE_EVENT_HANDLER_STATE_OFFSET: usize = 2397;
  #[doc = "source-name: UseEventHandlerState"]
  pub unsafe fn use_event_handler_state(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::USE_EVENT_HANDLER_STATE_OFFSET).cast())
  }
  #[doc = "source-name: UseEventHandlerState"]
  pub unsafe fn set_use_event_handler_state(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::USE_EVENT_HANDLER_STATE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::component::gui::atk_component_xbm_content_stage_event_map_members::AtkComponentXBMContentStageEventMapVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_component_xbm_content_stage_event_map_members::AtkComponentXBMContentStageEventMapVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: XBMContentStageEventMapRowId"]
  pub const XBM_CONTENT_STAGE_EVENT_MAP_ROW_ID_OFFSET: usize = 2356;
  #[doc = "source-name: XBMContentStageEventMapRowId"]
  pub unsafe fn xbm_content_stage_event_map_row_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::XBM_CONTENT_STAGE_EVENT_MAP_ROW_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: XBMContentStageEventMapRowId"]
  pub unsafe fn set_xbm_content_stage_event_map_row_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::XBM_CONTENT_STAGE_EVENT_MAP_ROW_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: _entries"]
  pub const _ENTRIES_OFFSET: usize = 192;
  #[doc = "source-name: _entries"]
  pub unsafe fn _entries(
    &self
  ) -> [crate::native::component::gui::atk_component_xbm_content_stage_event_map_members::Entry; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: _entries"]
  pub unsafe fn set__entries(
    &mut self,
    value: [crate::native::component::gui::atk_component_xbm_content_stage_event_map_members::Entry; 5]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ENTRIES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: AtkComponentBase.AtkEventListener"]
  pub const BASE_ATK_COMPONENT_BASE_ATK_EVENT_LISTENER_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentBase.AtkEventListener"]
  pub unsafe fn base_atk_component_base_atk_event_listener_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkEventListener {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_ATK_EVENT_LISTENER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: AtkComponentBase.AtkResNode"]
  pub const BASE_ATK_COMPONENT_BASE_ATK_RES_NODE_OFFSET: usize = 160;
  #[doc = "source-name: AtkComponentBase.AtkResNode"]
  pub unsafe fn base_atk_component_base_atk_res_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_ATK_RES_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: AtkComponentBase.ComponentFlags"]
  pub const BASE_ATK_COMPONENT_BASE_COMPONENT_FLAGS_OFFSET: usize = 152;
  #[doc = "source-name: AtkComponentBase.ComponentFlags"]
  pub unsafe fn base_atk_component_base_component_flags_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_COMPONENT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: AtkComponentBase.CursorNavigationInfo"]
  pub const BASE_ATK_COMPONENT_BASE_CURSOR_NAVIGATION_INFO_OFFSET: usize = 180;
  #[doc = "source-name: AtkComponentBase.CursorNavigationInfo"]
  pub unsafe fn base_atk_component_base_cursor_navigation_info_ptr(
    &self
  ) -> *const crate::native::component::gui::AtkCursorNavigationInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_CURSOR_NAVIGATION_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: AtkComponentBase.OwnerNode"]
  pub const BASE_ATK_COMPONENT_BASE_OWNER_NODE_OFFSET: usize = 168;
  #[doc = "source-name: AtkComponentBase.OwnerNode"]
  pub unsafe fn base_atk_component_base_owner_node_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_OWNER_NODE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: AtkComponentBase.SoundEffectId"]
  pub const BASE_ATK_COMPONENT_BASE_SOUND_EFFECT_ID_OFFSET: usize = 176;
  #[doc = "source-name: AtkComponentBase.SoundEffectId"]
  pub unsafe fn base_atk_component_base_sound_effect_id_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_SOUND_EFFECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: AtkComponentBase.UldManager"]
  pub const BASE_ATK_COMPONENT_BASE_ULD_MANAGER_OFFSET: usize = 8;
  #[doc = "source-name: AtkComponentBase.UldManager"]
  pub unsafe fn base_atk_component_base_uld_manager_ptr(&self) -> *const crate::native::component::gui::AtkUldManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_ULD_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkComponentXBMContentStageEventMap {
  #[doc = "source-name: AtkComponentBase.VirtualTable"]
  pub const BASE_ATK_COMPONENT_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkComponentBase.VirtualTable"]
  pub unsafe fn base_atk_component_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_component_base_members::AtkComponentBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_COMPONENT_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
