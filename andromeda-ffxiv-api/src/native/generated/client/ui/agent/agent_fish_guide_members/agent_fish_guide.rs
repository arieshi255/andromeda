// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FishGuideData {
  #[doc = "source-name: FishGuideDataBase"]
  pub fish_guide_data_base: crate::native::client::ui::agent::agent_fish_guide_members::FishGuideDataBase,
  #[doc = "source-name: SheetWaiter1"]
  pub sheet_waiter1: crate::native::client::ui::agent::agent_fish_guide_members::FishGuideSheetWaiter,
  #[doc = "source-name: SheetWaiter2"]
  pub sheet_waiter2: crate::native::client::ui::agent::agent_fish_guide_members::FishGuideSheetWaiter,
  #[doc = "source-name: ItemSheetWaiter"]
  pub item_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter,
  #[doc = "source-name: FishParameterSheetWaiter"]
  pub fish_parameter_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase.Agent"]
  pub const BASE_FISH_GUIDE_DATA_BASE_AGENT_OFFSET: usize = 8;
  #[doc = "source-name: FishGuideDataBase.Agent"]
  pub unsafe fn base_fish_guide_data_base_agent_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::AgentFishGuide {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_AGENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase.Entries"]
  pub const BASE_FISH_GUIDE_DATA_BASE_ENTRIES_OFFSET: usize = 16;
  #[doc = "source-name: FishGuideDataBase.Entries"]  pub unsafe fn base_fish_guide_data_base_entries_ptr(&self) -> *const crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentfishguide_fishguidedatabase_fishguidelistentry{
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_ENTRIES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase.FilterAquariumEnabled"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FILTER_AQUARIUM_ENABLED_OFFSET: usize = 894;
  #[doc = "source-name: FishGuideDataBase.FilterAquariumEnabled"]
  pub unsafe fn base_fish_guide_data_base_filter_aquarium_enabled_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FILTER_AQUARIUM_ENABLED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase.FilterAquariumSize"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FILTER_AQUARIUM_SIZE_OFFSET: usize = 895;
  #[doc = "source-name: FishGuideDataBase.FilterAquariumSize"]
  pub unsafe fn base_fish_guide_data_base_filter_aquarium_size_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FILTER_AQUARIUM_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase.FilterAquariumWater"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FILTER_AQUARIUM_WATER_OFFSET: usize = 896;
  #[doc = "source-name: FishGuideDataBase.FilterAquariumWater"]
  pub unsafe fn base_fish_guide_data_base_filter_aquarium_water_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FILTER_AQUARIUM_WATER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase.FilterBigFishEnabled"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FILTER_BIG_FISH_ENABLED_OFFSET: usize = 892;
  #[doc = "source-name: FishGuideDataBase.FilterBigFishEnabled"]
  pub unsafe fn base_fish_guide_data_base_filter_big_fish_enabled_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FILTER_BIG_FISH_ENABLED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase.FilterCollectibleEnabled"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FILTER_COLLECTIBLE_ENABLED_OFFSET: usize = 893;
  #[doc = "source-name: FishGuideDataBase.FilterCollectibleEnabled"]
  pub unsafe fn base_fish_guide_data_base_filter_collectible_enabled_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FILTER_COLLECTIBLE_ENABLED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase.FilterGatheringSubCategory"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FILTER_GATHERING_SUB_CATEGORY_OFFSET: usize = 890;
  #[doc = "source-name: FishGuideDataBase.FilterGatheringSubCategory"]
  pub unsafe fn base_fish_guide_data_base_filter_gathering_sub_category_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FILTER_GATHERING_SUB_CATEGORY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase.FilterPlaceNameRegion"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FILTER_PLACE_NAME_REGION_OFFSET: usize = 888;
  #[doc = "source-name: FishGuideDataBase.FilterPlaceNameRegion"]
  pub unsafe fn base_fish_guide_data_base_filter_place_name_region_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FILTER_PLACE_NAME_REGION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase.FilteredEntries"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FILTERED_ENTRIES_OFFSET: usize = 40;
  #[doc = "source-name: FishGuideDataBase.FilteredEntries"]  pub unsafe fn base_fish_guide_data_base_filtered_entries_ptr(&self) -> *const crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentfishguide_fishguidedatabase_fishguideli_7083e3ca{
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FILTERED_ENTRIES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase.FishInfo"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FISH_INFO_OFFSET: usize = 464;
  #[doc = "source-name: FishGuideDataBase.FishInfo"]
  pub unsafe fn base_fish_guide_data_base_fish_info_ptr(
    &self
  ) -> *const crate::native::client::ui::agent::agent_fish_guide_members::fish_guide_data_base_members::SelectedFishInfo
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FISH_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase.HasCaughtBigFish"]
  pub const BASE_FISH_GUIDE_DATA_BASE_HAS_CAUGHT_BIG_FISH_OFFSET: usize = 899;
  #[doc = "source-name: FishGuideDataBase.HasCaughtBigFish"]
  pub unsafe fn base_fish_guide_data_base_has_caught_big_fish_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_HAS_CAUGHT_BIG_FISH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase.IsFilteredEntriesLoaded"]
  pub const BASE_FISH_GUIDE_DATA_BASE_IS_FILTERED_ENTRIES_LOADED_OFFSET: usize = 898;
  #[doc = "source-name: FishGuideDataBase.IsFilteredEntriesLoaded"]
  pub unsafe fn base_fish_guide_data_base_is_filtered_entries_loaded_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_IS_FILTERED_ENTRIES_LOADED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase.LoadedGatheringSubCategories"]
  pub const BASE_FISH_GUIDE_DATA_BASE_LOADED_GATHERING_SUB_CATEGORIES_OFFSET: usize = 832;
  #[doc = "source-name: FishGuideDataBase.LoadedGatheringSubCategories"]
  pub unsafe fn base_fish_guide_data_base_loaded_gathering_sub_categories_ptr(
    &self
  ) -> *const crate::native::std::StdSet__ushort {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_LOADED_GATHERING_SUB_CATEGORIES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase.LoadedPlaceNameRegions"]
  pub const BASE_FISH_GUIDE_DATA_BASE_LOADED_PLACE_NAME_REGIONS_OFFSET: usize = 848;
  #[doc = "source-name: FishGuideDataBase.LoadedPlaceNameRegions"]
  pub unsafe fn base_fish_guide_data_base_loaded_place_name_regions_ptr(
    &self
  ) -> *const crate::native::std::StdSet__ushort {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_LOADED_PLACE_NAME_REGIONS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase.PlaceNames"]
  pub const BASE_FISH_GUIDE_DATA_BASE_PLACE_NAMES_OFFSET: usize = 864;
  #[doc = "source-name: FishGuideDataBase.PlaceNames"]  pub unsafe fn base_fish_guide_data_base_place_names_ptr(&self) -> *const crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentfishguide_fishguidedatabase_placenameentry{
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_PLACE_NAMES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideData {
  #[doc = "source-name: FishGuideDataBase._pageIcons"]
  pub const BASE_FISH_GUIDE_DATA_BASE__PAGE_ICONS_OFFSET: usize = 64;
  #[doc = "source-name: FishGuideDataBase._pageIcons"]
  pub unsafe fn base_fish_guide_data_base__page_icons_ptr(&self) -> *const [i32; 100] {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE__PAGE_ICONS_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FishGuideDataBase {
    pub __pad_0: [u8; 8],
    #[doc = "source-name: Agent"]
    pub agent: *mut crate::native::client::ui::agent::AgentFishGuide,
    #[doc = "source-name: Entries"]
    pub entries: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentfishguide_fishguidedatabase_fishguidelistentry,
    #[doc = "source-name: FilteredEntries"]
    pub filtered_entries: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentfishguide_fishguidedatabase_fishguideli_7083e3ca,
    #[doc = "source-name: _pageIcons"]
    pub _page_icons: [i32; 100],
    #[doc = "source-name: FishInfo"]
    pub fish_info: crate::native::client::ui::agent::agent_fish_guide_members::fish_guide_data_base_members::SelectedFishInfo,
    #[doc = "source-name: LoadedGatheringSubCategories"]
    pub loaded_gathering_sub_categories: crate::native::std::StdSet__ushort,
    #[doc = "source-name: LoadedPlaceNameRegions"]
    pub loaded_place_name_regions: crate::native::std::StdSet__ushort,
    #[doc = "source-name: PlaceNames"]
    pub place_names: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentfishguide_fishguidedatabase_placenameentry,
    #[doc = "source-name: FilterPlaceNameRegion"]
    pub filter_place_name_region: u16,
    #[doc = "source-name: FilterGatheringSubCategory"]
    pub filter_gathering_sub_category: u16,
    #[doc = "source-name: FilterBigFishEnabled"]
    pub filter_big_fish_enabled: u8,
    #[doc = "source-name: FilterCollectibleEnabled"]
    pub filter_collectible_enabled: u8,
    #[doc = "source-name: FilterAquariumEnabled"]
    pub filter_aquarium_enabled: u8,
    #[doc = "source-name: FilterAquariumSize"]
    pub filter_aquarium_size: u8,
    #[doc = "source-name: FilterAquariumWater"]
    pub filter_aquarium_water: u8,
    pub __pad_1: [u8; 1],
    #[doc = "source-name: IsFilteredEntriesLoaded"]
    pub is_filtered_entries_loaded: u8,
    #[doc = "source-name: HasCaughtBigFish"]
    pub has_caught_big_fish: u8,
    pub __tail: [u8; 212],
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FishGuideSearchData {
    #[doc = "source-name: Agent"]
    pub agent: *mut crate::native::client::ui::agent::AgentFishGuide,
    #[doc = "source-name: Data"]
    pub data: *mut crate::native::client::ui::agent::agent_fish_guide_members::FishGuideDataBase,
    #[doc = "source-name: SearchTerm"]
    pub search_term: crate::native::client::system::string::Utf8String,
    #[doc = "source-name: ItemSheetWaiter"]
    pub item_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter,
    #[doc = "source-name: Items"]
    pub items: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentfishguide_fishguidesearchdata_itementry,
    #[doc = "source-name: UnkItemsOffset"]
    pub unk_items_offset: u32,
    pub __pad_0: [u8; 4],
    #[doc = "source-name: Results"]
    pub results: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentfishguide_fishguidesearchdata_searchresult,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FishGuideSheetWaiter {
  pub __storage: [u8; 160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideSheetWaiter {
  #[doc = "source-name: CallbackFn"]
  pub const CALLBACK_FN_OFFSET: usize = 112;
  #[doc = "source-name: CallbackFn"]
  pub unsafe fn callback_fn(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CALLBACK_FN_OFFSET).cast())
  }
  #[doc = "source-name: CallbackFn"]
  pub unsafe fn set_callback_fn(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CALLBACK_FN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideSheetWaiter {
  #[doc = "source-name: CallbackThisArg"]
  pub const CALLBACK_THIS_ARG_OFFSET: usize = 128;
  #[doc = "source-name: CallbackThisArg"]
  pub unsafe fn callback_this_arg(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CALLBACK_THIS_ARG_OFFSET).cast())
  }
  #[doc = "source-name: CallbackThisArg"]
  pub unsafe fn set_callback_this_arg(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CALLBACK_THIS_ARG_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideSheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter"]
  pub const EXCEL_SHEET_WAITER_OFFSET: usize = 0;
  #[doc = "source-name: ExcelSheetWaiter"]
  pub unsafe fn excel_sheet_waiter(&self) -> crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXCEL_SHEET_WAITER_OFFSET).cast())
  }
  #[doc = "source-name: ExcelSheetWaiter"]
  pub unsafe fn set_excel_sheet_waiter(&mut self, value: crate::native::common::component::excel::ExcelSheetWaiter) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXCEL_SHEET_WAITER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideSheetWaiter {
  #[doc = "source-name: TargetSheetIndex"]
  pub const TARGET_SHEET_INDEX_OFFSET: usize = 136;
  #[doc = "source-name: TargetSheetIndex"]
  pub unsafe fn target_sheet_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_SHEET_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: TargetSheetIndex"]
  pub unsafe fn set_target_sheet_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_SHEET_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideSheetWaiter {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_fish_guide_members::fish_guide_sheet_waiter_members::FishGuideSheetWaiterVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_fish_guide_members::fish_guide_sheet_waiter_members::FishGuideSheetWaiterVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideSheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptorCount"]
  pub const BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTOR_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptorCount"]
  pub unsafe fn base_excel_sheet_waiter_row_descriptor_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTOR_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideSheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptors"]
  pub const BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTORS_OFFSET: usize = 32;
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptors"]
  pub unsafe fn base_excel_sheet_waiter_row_descriptors_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::excel_sheet_waiter_members::DescriptorRowWrapperEntry {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTORS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideSheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.Rows"]
  pub const BASE_EXCEL_SHEET_WAITER_ROWS_OFFSET: usize = 40;
  #[doc = "source-name: ExcelSheetWaiter.Rows"]
  pub unsafe fn base_excel_sheet_waiter_rows_ptr(&self) -> *const *mut *mut crate::native::component::excel::ExcelRow {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_ROWS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideSheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.SheetIndex"]
  pub const BASE_EXCEL_SHEET_WAITER_SHEET_INDEX_OFFSET: usize = 24;
  #[doc = "source-name: ExcelSheetWaiter.SheetIndex"]
  pub unsafe fn base_excel_sheet_waiter_sheet_index_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_SHEET_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideSheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.UnkC"]
  pub const BASE_EXCEL_SHEET_WAITER_UNK_C_OFFSET: usize = 12;
  #[doc = "source-name: ExcelSheetWaiter.UnkC"]
  pub unsafe fn base_excel_sheet_waiter_unk_c_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_UNK_C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FishGuideSheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.VirtualTable"]
  pub const BASE_EXCEL_SHEET_WAITER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ExcelSheetWaiter.VirtualTable"]
  pub unsafe fn base_excel_sheet_waiter_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::excel_sheet_waiter_members::ExcelSheetWaiterVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase"]
  pub fish_guide_data_base: crate::native::client::ui::agent::agent_fish_guide_members::FishGuideDataBase,
  #[doc = "source-name: SheetWaiter1"]
  pub sheet_waiter1: crate::native::client::ui::agent::agent_fish_guide_members::SpearfishGuideSheetWaiter,
  #[doc = "source-name: SheetWaiter2"]
  pub sheet_waiter2: crate::native::client::ui::agent::agent_fish_guide_members::SpearfishGuideSheetWaiter,
  #[doc = "source-name: SpearfishingItemSheetWaiter"]
  pub spearfishing_item_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase.Agent"]
  pub const BASE_FISH_GUIDE_DATA_BASE_AGENT_OFFSET: usize = 8;
  #[doc = "source-name: FishGuideDataBase.Agent"]
  pub unsafe fn base_fish_guide_data_base_agent_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::AgentFishGuide {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_AGENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase.Entries"]
  pub const BASE_FISH_GUIDE_DATA_BASE_ENTRIES_OFFSET: usize = 16;
  #[doc = "source-name: FishGuideDataBase.Entries"]  pub unsafe fn base_fish_guide_data_base_entries_ptr(&self) -> *const crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentfishguide_fishguidedatabase_fishguidelistentry{
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_ENTRIES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase.FilterAquariumEnabled"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FILTER_AQUARIUM_ENABLED_OFFSET: usize = 894;
  #[doc = "source-name: FishGuideDataBase.FilterAquariumEnabled"]
  pub unsafe fn base_fish_guide_data_base_filter_aquarium_enabled_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FILTER_AQUARIUM_ENABLED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase.FilterAquariumSize"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FILTER_AQUARIUM_SIZE_OFFSET: usize = 895;
  #[doc = "source-name: FishGuideDataBase.FilterAquariumSize"]
  pub unsafe fn base_fish_guide_data_base_filter_aquarium_size_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FILTER_AQUARIUM_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase.FilterAquariumWater"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FILTER_AQUARIUM_WATER_OFFSET: usize = 896;
  #[doc = "source-name: FishGuideDataBase.FilterAquariumWater"]
  pub unsafe fn base_fish_guide_data_base_filter_aquarium_water_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FILTER_AQUARIUM_WATER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase.FilterBigFishEnabled"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FILTER_BIG_FISH_ENABLED_OFFSET: usize = 892;
  #[doc = "source-name: FishGuideDataBase.FilterBigFishEnabled"]
  pub unsafe fn base_fish_guide_data_base_filter_big_fish_enabled_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FILTER_BIG_FISH_ENABLED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase.FilterCollectibleEnabled"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FILTER_COLLECTIBLE_ENABLED_OFFSET: usize = 893;
  #[doc = "source-name: FishGuideDataBase.FilterCollectibleEnabled"]
  pub unsafe fn base_fish_guide_data_base_filter_collectible_enabled_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FILTER_COLLECTIBLE_ENABLED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase.FilterGatheringSubCategory"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FILTER_GATHERING_SUB_CATEGORY_OFFSET: usize = 890;
  #[doc = "source-name: FishGuideDataBase.FilterGatheringSubCategory"]
  pub unsafe fn base_fish_guide_data_base_filter_gathering_sub_category_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FILTER_GATHERING_SUB_CATEGORY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase.FilterPlaceNameRegion"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FILTER_PLACE_NAME_REGION_OFFSET: usize = 888;
  #[doc = "source-name: FishGuideDataBase.FilterPlaceNameRegion"]
  pub unsafe fn base_fish_guide_data_base_filter_place_name_region_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FILTER_PLACE_NAME_REGION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase.FilteredEntries"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FILTERED_ENTRIES_OFFSET: usize = 40;
  #[doc = "source-name: FishGuideDataBase.FilteredEntries"]  pub unsafe fn base_fish_guide_data_base_filtered_entries_ptr(&self) -> *const crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentfishguide_fishguidedatabase_fishguideli_7083e3ca{
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FILTERED_ENTRIES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase.FishInfo"]
  pub const BASE_FISH_GUIDE_DATA_BASE_FISH_INFO_OFFSET: usize = 464;
  #[doc = "source-name: FishGuideDataBase.FishInfo"]
  pub unsafe fn base_fish_guide_data_base_fish_info_ptr(
    &self
  ) -> *const crate::native::client::ui::agent::agent_fish_guide_members::fish_guide_data_base_members::SelectedFishInfo
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_FISH_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase.HasCaughtBigFish"]
  pub const BASE_FISH_GUIDE_DATA_BASE_HAS_CAUGHT_BIG_FISH_OFFSET: usize = 899;
  #[doc = "source-name: FishGuideDataBase.HasCaughtBigFish"]
  pub unsafe fn base_fish_guide_data_base_has_caught_big_fish_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_HAS_CAUGHT_BIG_FISH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase.IsFilteredEntriesLoaded"]
  pub const BASE_FISH_GUIDE_DATA_BASE_IS_FILTERED_ENTRIES_LOADED_OFFSET: usize = 898;
  #[doc = "source-name: FishGuideDataBase.IsFilteredEntriesLoaded"]
  pub unsafe fn base_fish_guide_data_base_is_filtered_entries_loaded_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_IS_FILTERED_ENTRIES_LOADED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase.LoadedGatheringSubCategories"]
  pub const BASE_FISH_GUIDE_DATA_BASE_LOADED_GATHERING_SUB_CATEGORIES_OFFSET: usize = 832;
  #[doc = "source-name: FishGuideDataBase.LoadedGatheringSubCategories"]
  pub unsafe fn base_fish_guide_data_base_loaded_gathering_sub_categories_ptr(
    &self
  ) -> *const crate::native::std::StdSet__ushort {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_LOADED_GATHERING_SUB_CATEGORIES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase.LoadedPlaceNameRegions"]
  pub const BASE_FISH_GUIDE_DATA_BASE_LOADED_PLACE_NAME_REGIONS_OFFSET: usize = 848;
  #[doc = "source-name: FishGuideDataBase.LoadedPlaceNameRegions"]
  pub unsafe fn base_fish_guide_data_base_loaded_place_name_regions_ptr(
    &self
  ) -> *const crate::native::std::StdSet__ushort {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_LOADED_PLACE_NAME_REGIONS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase.PlaceNames"]
  pub const BASE_FISH_GUIDE_DATA_BASE_PLACE_NAMES_OFFSET: usize = 864;
  #[doc = "source-name: FishGuideDataBase.PlaceNames"]  pub unsafe fn base_fish_guide_data_base_place_names_ptr(&self) -> *const crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentfishguide_fishguidedatabase_placenameentry{
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE_PLACE_NAMES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideData {
  #[doc = "source-name: FishGuideDataBase._pageIcons"]
  pub const BASE_FISH_GUIDE_DATA_BASE__PAGE_ICONS_OFFSET: usize = 64;
  #[doc = "source-name: FishGuideDataBase._pageIcons"]
  pub unsafe fn base_fish_guide_data_base__page_icons_ptr(&self) -> *const [i32; 100] {
    (self as *const Self as *const u8)
      .add(Self::BASE_FISH_GUIDE_DATA_BASE__PAGE_ICONS_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SpearfishGuideSheetWaiter {
  pub __storage: [u8; 160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideSheetWaiter {
  #[doc = "source-name: CallbackFn"]
  pub const CALLBACK_FN_OFFSET: usize = 112;
  #[doc = "source-name: CallbackFn"]
  pub unsafe fn callback_fn(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CALLBACK_FN_OFFSET).cast())
  }
  #[doc = "source-name: CallbackFn"]
  pub unsafe fn set_callback_fn(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CALLBACK_FN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideSheetWaiter {
  #[doc = "source-name: CallbackThisArg"]
  pub const CALLBACK_THIS_ARG_OFFSET: usize = 128;
  #[doc = "source-name: CallbackThisArg"]
  pub unsafe fn callback_this_arg(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CALLBACK_THIS_ARG_OFFSET).cast())
  }
  #[doc = "source-name: CallbackThisArg"]
  pub unsafe fn set_callback_this_arg(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CALLBACK_THIS_ARG_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideSheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter"]
  pub const EXCEL_SHEET_WAITER_OFFSET: usize = 0;
  #[doc = "source-name: ExcelSheetWaiter"]
  pub unsafe fn excel_sheet_waiter(&self) -> crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXCEL_SHEET_WAITER_OFFSET).cast())
  }
  #[doc = "source-name: ExcelSheetWaiter"]
  pub unsafe fn set_excel_sheet_waiter(&mut self, value: crate::native::common::component::excel::ExcelSheetWaiter) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXCEL_SHEET_WAITER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideSheetWaiter {
  #[doc = "source-name: TargetSheetIndex"]
  pub const TARGET_SHEET_INDEX_OFFSET: usize = 136;
  #[doc = "source-name: TargetSheetIndex"]
  pub unsafe fn target_sheet_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_SHEET_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: TargetSheetIndex"]
  pub unsafe fn set_target_sheet_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_SHEET_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideSheetWaiter {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_fish_guide_members::spearfish_guide_sheet_waiter_members::SpearfishGuideSheetWaiterVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_fish_guide_members::spearfish_guide_sheet_waiter_members::SpearfishGuideSheetWaiterVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideSheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptorCount"]
  pub const BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTOR_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptorCount"]
  pub unsafe fn base_excel_sheet_waiter_row_descriptor_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTOR_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideSheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptors"]
  pub const BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTORS_OFFSET: usize = 32;
  #[doc = "source-name: ExcelSheetWaiter.RowDescriptors"]
  pub unsafe fn base_excel_sheet_waiter_row_descriptors_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::excel_sheet_waiter_members::DescriptorRowWrapperEntry {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_ROW_DESCRIPTORS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideSheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.Rows"]
  pub const BASE_EXCEL_SHEET_WAITER_ROWS_OFFSET: usize = 40;
  #[doc = "source-name: ExcelSheetWaiter.Rows"]
  pub unsafe fn base_excel_sheet_waiter_rows_ptr(&self) -> *const *mut *mut crate::native::component::excel::ExcelRow {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_ROWS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideSheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.SheetIndex"]
  pub const BASE_EXCEL_SHEET_WAITER_SHEET_INDEX_OFFSET: usize = 24;
  #[doc = "source-name: ExcelSheetWaiter.SheetIndex"]
  pub unsafe fn base_excel_sheet_waiter_sheet_index_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_SHEET_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideSheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.UnkC"]
  pub const BASE_EXCEL_SHEET_WAITER_UNK_C_OFFSET: usize = 12;
  #[doc = "source-name: ExcelSheetWaiter.UnkC"]
  pub unsafe fn base_excel_sheet_waiter_unk_c_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_UNK_C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SpearfishGuideSheetWaiter {
  #[doc = "source-name: ExcelSheetWaiter.VirtualTable"]
  pub const BASE_EXCEL_SHEET_WAITER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ExcelSheetWaiter.VirtualTable"]
  pub unsafe fn base_excel_sheet_waiter_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::excel_sheet_waiter_members::ExcelSheetWaiterVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_EXCEL_SHEET_WAITER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct TabSelection {
  #[doc = "source-name: PageIndex"]
  pub page_index: u8,
  #[doc = "source-name: SelectedIndex"]
  pub selected_index: i8
}
