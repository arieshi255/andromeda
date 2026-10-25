// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CraftData {
  #[doc = "source-name: ItemId"]
  pub item_id: u16,
  #[doc = "source-name: _themeIds"]
  pub _theme_ids: [u16; 3],
  #[doc = "source-name: _materialItemPouchRowIds"]
  pub _material_item_pouch_row_ids: [u16; 4],
  #[doc = "source-name: _materialCosts"]
  pub _material_costs: [u16; 4],
  #[doc = "source-name: LevelReq"]
  pub level_req: u16,
  #[doc = "source-name: CraftingTime"]
  pub crafting_time: u16,
  #[doc = "source-name: Value"]
  pub value: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: CraftObjectId"]
  pub craft_object_id: u16,
  #[doc = "source-name: CraftIndex"]
  pub craft_index: u16,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: SortedByNameIndex"]
  pub sorted_by_name_index: u16,
  #[doc = "source-name: NumThemes"]
  pub num_themes: u8,
  #[doc = "source-name: Favor"]
  pub favor: u8,
  #[doc = "source-name: ThisWeekPopularity"]
  pub this_week_popularity: u8,
  #[doc = "source-name: NextWeekPopularity"]
  pub next_week_popularity: u8,
  #[doc = "source-name: Supply"]
  pub supply: u8,
  #[doc = "source-name: DemandShift"]
  pub demand_shift: u8,
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DataFlags1(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DataFlags1 {
  #[doc = "source-name: DataInitialized"]
  pub const DATA_INITIALIZED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DataFlags1 {
  #[doc = "source-name: MainAddonDirty"]
  pub const MAIN_ADDON_DIRTY: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DataFlags1 {
  #[doc = "source-name: MaterialsUpdated"]
  pub const MATERIALS_UPDATED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DataFlags1 {
  #[doc = "source-name: RequisiteMaterialsAddonDirty"]
  pub const REQUISITE_MATERIALS_ADDON_DIRTY: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DataFlags1 {
  #[doc = "source-name: ReviewMaterialsAddonDirty"]
  pub const REVIEW_MATERIALS_ADDON_DIRTY: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DataFlags1 {
  #[doc = "source-name: ScheduleSettingAddonDirty"]
  pub const SCHEDULE_SETTING_ADDON_DIRTY: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DataFlags1 {
  #[doc = "source-name: SelectedItemDirty"]
  pub const SELECTED_ITEM_DIRTY: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DataFlags1 {
  #[doc = "source-name: ShowHelp"]
  pub const SHOW_HELP: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DataFlags1 {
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
pub struct DataFlags2(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DataFlags2 {
  #[doc = "source-name: DerivedDataDirty"]
  pub const DERIVED_DATA_DIRTY: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DataFlags2 {
  #[doc = "source-name: DisableInteraction"]
  pub const DISABLE_INTERACTION: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DataFlags2 {
  #[doc = "source-name: PlayScheduleUpdateSFX"]
  pub const PLAY_SCHEDULE_UPDATE_SFX: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DataFlags2 {
  #[doc = "source-name: ReviewMaterialsOnly"]
  pub const REVIEW_MATERIALS_ONLY: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DataFlags2 {
  #[doc = "source-name: ScheduleDataAvailable"]
  pub const SCHEDULE_DATA_AVAILABLE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DataFlags2 {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct EntryData {
  #[doc = "source-name: CraftObjectId"]
  pub craft_object_id: u32,
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::ui::agent::agent_mji_craft_schedule_members::EntryFlags,
  #[doc = "source-name: StartingSlot"]
  pub starting_slot: u8,
  #[doc = "source-name: Duration"]
  pub duration: u8,
  #[doc = "source-name: Started"]
  pub started: u8,
  #[doc = "source-name: Efficient"]
  pub efficient: u8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct EntryFlags(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntryFlags {
  #[doc = "source-name: Efficient"]
  pub const EFFICIENT: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntryFlags {
  #[doc = "source-name: Failed"]
  pub const FAILED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntryFlags {
  #[doc = "source-name: InPast"]
  pub const IN_PAST: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntryFlags {
  #[doc = "source-name: InPresent"]
  pub const IN_PRESENT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntryFlags {
  #[doc = "source-name: InProgress"]
  pub const IN_PROGRESS: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntryFlags {
  #[doc = "source-name: Linked"]
  pub const LINKED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntryFlags {
  #[doc = "source-name: LinkedToPrev"]
  pub const LINKED_TO_PREV: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntryFlags {
  #[doc = "source-name: NextWeekFavor"]
  pub const NEXT_WEEK_FAVOR: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntryFlags {
  #[doc = "source-name: Succeeded"]
  pub const SUCCEEDED: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntryFlags {
  #[doc = "source-name: ThisWeekFavor"]
  pub const THIS_WEEK_FAVOR: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EntryFlags {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct MaterialAllocation {
  pub __storage: [u8; 728]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialAllocation {
  #[doc = "source-name: Cycle"]
  pub const CYCLE_OFFSET: usize = 672;
  #[doc = "source-name: Cycle"]
  pub unsafe fn cycle(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CYCLE_OFFSET).cast())
  }
  #[doc = "source-name: Cycle"]
  pub unsafe fn set_cycle(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CYCLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialAllocation {
  #[doc = "source-name: _craftIds"]
  pub const _CRAFT_IDS_OFFSET: usize = 697;
  #[doc = "source-name: _craftIds"]
  pub unsafe fn _craft_ids(&self) -> [u8; 24] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CRAFT_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _craftIds"]
  pub unsafe fn set__craft_ids(&mut self, value: [u8; 24]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_CRAFT_IDS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialAllocation {
  #[doc = "source-name: _entries"]
  pub const _ENTRIES_OFFSET: usize = 0;
  #[doc = "source-name: _entries"]
  pub unsafe fn _entries(
    &self
  ) -> [crate::native::client::ui::agent::agent_mji_craft_schedule_members::MaterialAllocationEntry; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: _entries"]
  pub unsafe fn set__entries(
    &mut self,
    value: [crate::native::client::ui::agent::agent_mji_craft_schedule_members::MaterialAllocationEntry; 3]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ENTRIES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialAllocation {
  #[doc = "source-name: _startingHours"]
  pub const _STARTING_HOURS_OFFSET: usize = 673;
  #[doc = "source-name: _startingHours"]
  pub unsafe fn _starting_hours(&self) -> [u8; 24] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_STARTING_HOURS_OFFSET).cast())
  }
  #[doc = "source-name: _startingHours"]
  pub unsafe fn set__starting_hours(&mut self, value: [u8; 24]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_STARTING_HOURS_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct MaterialAllocationEntry {
  #[doc = "source-name: EntryIndex"]
  pub entry_index: u16,
  #[doc = "source-name: _usedAmounts"]
  pub _used_amounts: [u16; 109],
  #[doc = "source-name: uDC"]
  pub u_dc: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MaterialData {
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: IconRowId"]
  pub icon_row_id: u32,
  #[doc = "source-name: ItemRowId"]
  pub item_row_id: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ScheduleData {
    #[doc = "source-name: UpdateState"]
    pub update_state: i32,
    #[doc = "source-name: OpenedModalAddonHandle"]
    pub opened_modal_addon_handle: i32,
    #[doc = "source-name: OpenedModalAddonId"]
    pub opened_modal_addon_id: i32,
    #[doc = "source-name: ReviewMaterialsAddonHandle"]
    pub review_materials_addon_handle: i32,
    #[doc = "source-name: ConfirmAddonHandle"]
    pub confirm_addon_handle: i32,
    pub __pad_0: [u8; 164],
    #[doc = "source-name: ThemeNames"]
    pub theme_names: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_string_utf8string,
    #[doc = "source-name: Crafts"]
    pub crafts: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentmjicraftschedule_craftdata,
    #[doc = "source-name: _unlockedObjectsPerTheme"]
    pub _unlocked_objects_per_theme: [crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjicraftschedule_craftdata; 32],
    #[doc = "source-name: CraftsSortedByName"]
    pub crafts_sorted_by_name: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjicraftschedule_craftdata,
    #[doc = "source-name: _workshopSchedules"]
    pub _workshop_schedules: [crate::native::client::ui::agent::agent_mji_craft_schedule_members::WorkshopData; 4],
    #[doc = "source-name: CopiedSchedule"]
    pub copied_schedule: crate::native::client::ui::agent::agent_mji_craft_schedule_members::WorkshopData,
    pub __pad_1: [u8; 4],
    #[doc = "source-name: CurScheduleSettingCraftIndex"]
    pub cur_schedule_setting_craft_index: u32,
    #[doc = "source-name: CurScheduleSettingWorkshop"]
    pub cur_schedule_setting_workshop: i32,
    #[doc = "source-name: CurScheduleSettingStartingSlot"]
    pub cur_schedule_setting_starting_slot: i32,
    pub __pad_2: [u8; 4],
    #[doc = "source-name: _curScheduleSettingMaterials"]
    pub _cur_schedule_setting_materials: [crate::native::client::ui::agent::agent_mji_craft_schedule_members::MaterialData; 5],
    #[doc = "source-name: CurScheduleSettingNumMaterials"]
    pub cur_schedule_setting_num_materials: u8,
    #[doc = "source-name: CurScheduleSettingMaterialsInitializedMask"]
    pub cur_schedule_setting_materials_initialized_mask: u8,
    #[doc = "source-name: CurScheduleSettingThisWeekPopularity"]
    pub cur_schedule_setting_this_week_popularity: u8,
    #[doc = "source-name: CurScheduleSettingNextWeekPopularity"]
    pub cur_schedule_setting_next_week_popularity: u8,
    #[doc = "source-name: CurScheduleSettingSupply"]
    pub cur_schedule_setting_supply: u8,
    #[doc = "source-name: CurScheduleSettingDemandShift"]
    pub cur_schedule_setting_demand_shift: u8,
    pub __pad_3: [u8; 2],
    #[doc = "source-name: CurSupplyDemandSort"]
    pub cur_supply_demand_sort: i32,
    #[doc = "source-name: CurSupplyDemandFilterTime"]
    pub cur_supply_demand_filter_time: u8,
    #[doc = "source-name: CurSupplyDemandFilterCategory"]
    pub cur_supply_demand_filter_category: u8,
    #[doc = "source-name: CurSupplyDemandFilterThisWeekPopularity"]
    pub cur_supply_demand_filter_this_week_popularity: u8,
    #[doc = "source-name: CurSupplyDemandFilterNextWeekPopularity"]
    pub cur_supply_demand_filter_next_week_popularity: u8,
    #[doc = "source-name: CurSupplyDemandFilterSupply"]
    pub cur_supply_demand_filter_supply: u8,
    #[doc = "source-name: CurSupplyDemandFilterDemandShift"]
    pub cur_supply_demand_filter_demand_shift: u8,
    #[doc = "source-name: CurSupplyDemandFilterFavors"]
    pub cur_supply_demand_filter_favors: u8,
    pub __pad_4: [u8; 1],
    #[doc = "source-name: CurContextMenuScheduleEntryWorkshop"]
    pub cur_context_menu_schedule_entry_workshop: i32,
    #[doc = "source-name: CurContextMenuScheduleEntrySlot"]
    pub cur_context_menu_schedule_entry_slot: i32,
    #[doc = "source-name: CurContextMenuSupplyDemandRow"]
    pub cur_context_menu_supply_demand_row: i32,
    #[doc = "source-name: CurContextMenuPresetIndex"]
    pub cur_context_menu_preset_index: i32,
    #[doc = "source-name: Groove"]
    pub groove: u32,
    #[doc = "source-name: RestCycles"]
    pub rest_cycles: u32,
    #[doc = "source-name: NewRestCycles"]
    pub new_rest_cycles: u32,
    #[doc = "source-name: ConfirmPrompt"]
    pub confirm_prompt: crate::native::client::system::string::Utf8String,
    #[doc = "source-name: MaterialUse"]
    pub material_use: crate::native::client::ui::agent::agent_mji_craft_schedule_members::MaterialAllocation,
    #[doc = "source-name: CycleDisplayed"]
    pub cycle_displayed: u8,
    #[doc = "source-name: CycleInProgress"]
    pub cycle_in_progress: u8,
    #[doc = "source-name: HourSinceCycleStart"]
    pub hour_since_cycle_start: u8,
    #[doc = "source-name: IslandLevel"]
    pub island_level: u8,
    #[doc = "source-name: Flags1"]
    pub flags1: crate::native::client::ui::agent::agent_mji_craft_schedule_members::DataFlags1,
    #[doc = "source-name: Flags2"]
    pub flags2: crate::native::client::ui::agent::agent_mji_craft_schedule_members::DataFlags2,
    pub __tail: [u8; 2],
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct WorkshopData {
  #[doc = "source-name: NumScheduleEntries"]
  pub num_schedule_entries: u8,
  #[doc = "source-name: NumEfficientCrafts"]
  pub num_efficient_crafts: u8,
  pub __pad_0: [u8; 6],
  #[doc = "source-name: _entryData"]
  pub _entry_data: [crate::native::client::ui::agent::agent_mji_craft_schedule_members::EntryData; 6],
  #[doc = "source-name: UsedTimeSlots"]
  pub used_time_slots: u32
}
