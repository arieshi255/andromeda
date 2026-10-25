// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentFishGuide {
  pub __storage: [u8; 424]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: AgentInterface"]
  pub const AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn agent_interface(&self) -> crate::native::client::ui::agent::AgentInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn set_agent_interface(&mut self, value: crate::native::client::ui::agent::AgentInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: Data"]
  pub const DATA_OFFSET: usize = 72;
  #[doc = "source-name: Data"]
  pub unsafe fn data(&self) -> *mut crate::native::client::ui::agent::agent_fish_guide_members::FishGuideDataBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_OFFSET).cast())
  }
  #[doc = "source-name: Data"]
  pub unsafe fn set_data(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_fish_guide_members::FishGuideDataBase
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: DetailsCategoryTitle1"]
  pub const DETAILS_CATEGORY_TITLE1_OFFSET: usize = 216;
  #[doc = "source-name: DetailsCategoryTitle1"]
  pub unsafe fn details_category_title1(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DETAILS_CATEGORY_TITLE1_OFFSET).cast())
  }
  #[doc = "source-name: DetailsCategoryTitle1"]
  pub unsafe fn set_details_category_title1(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DETAILS_CATEGORY_TITLE1_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: DetailsCategoryTitle2"]
  pub const DETAILS_CATEGORY_TITLE2_OFFSET: usize = 320;
  #[doc = "source-name: DetailsCategoryTitle2"]
  pub unsafe fn details_category_title2(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DETAILS_CATEGORY_TITLE2_OFFSET).cast())
  }
  #[doc = "source-name: DetailsCategoryTitle2"]
  pub unsafe fn set_details_category_title2(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DETAILS_CATEGORY_TITLE2_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: FilterAquariumEnabled"]
  pub const FILTER_AQUARIUM_ENABLED_OFFSET: usize = 86;
  #[doc = "source-name: FilterAquariumEnabled"]
  pub unsafe fn filter_aquarium_enabled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FILTER_AQUARIUM_ENABLED_OFFSET).cast())
  }
  #[doc = "source-name: FilterAquariumEnabled"]
  pub unsafe fn set_filter_aquarium_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FILTER_AQUARIUM_ENABLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: FilterAquariumSize"]
  pub const FILTER_AQUARIUM_SIZE_OFFSET: usize = 87;
  #[doc = "source-name: FilterAquariumSize"]
  pub unsafe fn filter_aquarium_size(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FILTER_AQUARIUM_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: FilterAquariumSize"]
  pub unsafe fn set_filter_aquarium_size(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FILTER_AQUARIUM_SIZE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: FilterAquariumWater"]
  pub const FILTER_AQUARIUM_WATER_OFFSET: usize = 88;
  #[doc = "source-name: FilterAquariumWater"]
  pub unsafe fn filter_aquarium_water(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FILTER_AQUARIUM_WATER_OFFSET).cast())
  }
  #[doc = "source-name: FilterAquariumWater"]
  pub unsafe fn set_filter_aquarium_water(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FILTER_AQUARIUM_WATER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: FilterBigFishEnabled"]
  pub const FILTER_BIG_FISH_ENABLED_OFFSET: usize = 84;
  #[doc = "source-name: FilterBigFishEnabled"]
  pub unsafe fn filter_big_fish_enabled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FILTER_BIG_FISH_ENABLED_OFFSET).cast())
  }
  #[doc = "source-name: FilterBigFishEnabled"]
  pub unsafe fn set_filter_big_fish_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FILTER_BIG_FISH_ENABLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: FilterCollectibleEnabled"]
  pub const FILTER_COLLECTIBLE_ENABLED_OFFSET: usize = 85;
  #[doc = "source-name: FilterCollectibleEnabled"]
  pub unsafe fn filter_collectible_enabled(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FILTER_COLLECTIBLE_ENABLED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FilterCollectibleEnabled"]
  pub unsafe fn set_filter_collectible_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FILTER_COLLECTIBLE_ENABLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: FilterGatheringSubCategory"]
  pub const FILTER_GATHERING_SUB_CATEGORY_OFFSET: usize = 82;
  #[doc = "source-name: FilterGatheringSubCategory"]
  pub unsafe fn filter_gathering_sub_category(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FILTER_GATHERING_SUB_CATEGORY_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FilterGatheringSubCategory"]
  pub unsafe fn set_filter_gathering_sub_category(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FILTER_GATHERING_SUB_CATEGORY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: FilterPlaceNameRegion"]
  pub const FILTER_PLACE_NAME_REGION_OFFSET: usize = 80;
  #[doc = "source-name: FilterPlaceNameRegion"]
  pub unsafe fn filter_place_name_region(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FILTER_PLACE_NAME_REGION_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FilterPlaceNameRegion"]
  pub unsafe fn set_filter_place_name_region(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FILTER_PLACE_NAME_REGION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: FilterSettingAddonId"]
  pub const FILTER_SETTING_ADDON_ID_OFFSET: usize = 64;
  #[doc = "source-name: FilterSettingAddonId"]
  pub unsafe fn filter_setting_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FILTER_SETTING_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: FilterSettingAddonId"]
  pub unsafe fn set_filter_setting_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FILTER_SETTING_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: IsSearchTab"]
  pub const IS_SEARCH_TAB_OFFSET: usize = 48;
  #[doc = "source-name: IsSearchTab"]
  pub unsafe fn is_search_tab(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_SEARCH_TAB_OFFSET).cast())
  }
  #[doc = "source-name: IsSearchTab"]
  pub unsafe fn set_is_search_tab(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_SEARCH_TAB_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: IsSpearfishingUnlocked"]
  pub const IS_SPEARFISHING_UNLOCKED_OFFSET: usize = 50;
  #[doc = "source-name: IsSpearfishingUnlocked"]
  pub unsafe fn is_spearfishing_unlocked(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_SPEARFISHING_UNLOCKED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsSpearfishingUnlocked"]
  pub unsafe fn set_is_spearfishing_unlocked(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_SPEARFISHING_UNLOCKED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: Mode"]
  pub const MODE_OFFSET: usize = 49;
  #[doc = "source-name: Mode"]
  pub unsafe fn mode(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODE_OFFSET).cast())
  }
  #[doc = "source-name: Mode"]
  pub unsafe fn set_mode(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: SearchData"]
  pub const SEARCH_DATA_OFFSET: usize = 96;
  #[doc = "source-name: SearchData"]
  pub unsafe fn search_data(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_fish_guide_members::FishGuideSearchData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEARCH_DATA_OFFSET).cast())
  }
  #[doc = "source-name: SearchData"]
  pub unsafe fn set_search_data(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_fish_guide_members::FishGuideSearchData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SEARCH_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: SearchTerm"]
  pub const SEARCH_TERM_OFFSET: usize = 112;
  #[doc = "source-name: SearchTerm"]
  pub unsafe fn search_term(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEARCH_TERM_OFFSET).cast())
  }
  #[doc = "source-name: SearchTerm"]
  pub unsafe fn set_search_term(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SEARCH_TERM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: SelectedIndex"]
  pub const SELECTED_INDEX_OFFSET: usize = 68;
  #[doc = "source-name: SelectedIndex"]
  pub unsafe fn selected_index(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedIndex"]
  pub unsafe fn set_selected_index(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: SelectedItemId"]
  pub const SELECTED_ITEM_ID_OFFSET: usize = 40;
  #[doc = "source-name: SelectedItemId"]
  pub unsafe fn selected_item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: SelectedItemId"]
  pub unsafe fn set_selected_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_ITEM_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_fish_guide_members::AgentFishGuideVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_fish_guide_members::AgentFishGuideVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: _tabSelections"]
  pub const _TAB_SELECTIONS_OFFSET: usize = 44;
  #[doc = "source-name: _tabSelections"]
  pub unsafe fn _tab_selections(
    &self
  ) -> [crate::native::client::ui::agent::agent_fish_guide_members::TabSelection; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TAB_SELECTIONS_OFFSET).cast())
  }
  #[doc = "source-name: _tabSelections"]
  pub unsafe fn set__tab_selections(
    &mut self,
    value: [crate::native::client::ui::agent::agent_fish_guide_members::TabSelection; 2]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TAB_SELECTIONS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: AgentInterface.AddonId"]
  pub const BASE_AGENT_INTERFACE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentInterface.AddonId"]
  pub unsafe fn base_agent_interface_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub const BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub unsafe fn base_agent_interface_atk_event_interface_ptr(
    &self
  ) -> *const crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub const BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub unsafe fn base_agent_interface_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub const BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub unsafe fn base_agent_interface_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentFishGuide {
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub const BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub unsafe fn base_agent_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_interface_members::AgentInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentFishGuide {
  /// source-name: OpenForItemId
  /// Generated native callable for OpenForItemId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_for_item_id_f21f4d514f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item_id: u32,
    is_spearfishing: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f21f4d514fa7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, item_id, is_spearfishing) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentFishGuide {
  /// source-name: UpdateFishList
  /// Generated native callable for UpdateFishList.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_fish_list_262b61f716<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_262b61f716f7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}