// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray600__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 4792]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray60__bool {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 59]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray60__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 59]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray60__ffxivclientstructs_ffxiv_client_game_event_shopeventhandler_shopitem {
  pub __storage: [u8; 10080]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray60__ffxivclientstructs_ffxiv_client_game_event_shopeventhandler_shopitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::event::shop_event_handler_members::ShopItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::event::shop_event_handler_members::ShopItem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray60__ffxivclientstructs_ffxiv_client_game_instancecontent_instancecontentoceanfishing_fishdatastruct
{
  pub __storage: [u8; 960]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray60__ffxivclientstructs_ffxiv_client_game_instancecontent_instancecontentoceanfishing_fishdatastruct {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::game::instance_content::instance_content_ocean_fishing_members::FishDataStruct {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::instance_content::instance_content_ocean_fishing_members::FishDataStruct
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray60__ffxivclientstructs_ffxiv_client_game_network_housingportalpacket_houseinfoentry {
  pub __storage: [u8; 2400]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray60__ffxivclientstructs_ffxiv_client_game_network_housingportalpacket_houseinfoentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::game::network::housing_portal_packet_members::HouseInfoEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::network::housing_portal_packet_members::HouseInfoEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray60__ffxivclientstructs_ffxiv_client_game_plotdetail {
  pub __storage: [u8; 960]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray60__ffxivclientstructs_ffxiv_client_game_plotdetail {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::PlotDetail {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::PlotDetail) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray60__ffxivclientstructs_ffxiv_client_game_status {
  pub __storage: [u8; 960]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray60__ffxivclientstructs_ffxiv_client_game_status {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::Status {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::Status) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray60__ffxivclientstructs_ffxiv_client_layoutengine_outdoorplotexteriordata {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::layout_engine::OutdoorPlotExteriorData,
  pub __tail: [u8; 2360]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray60__ffxivclientstructs_ffxiv_client_layoutengine_outdoorplotlayoutdata {
  pub __storage: [u8; 27840]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray60__ffxivclientstructs_ffxiv_client_layoutengine_outdoorplotlayoutdata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::layout_engine::OutdoorPlotLayoutData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::layout_engine::OutdoorPlotLayoutData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray60__ffxivclientstructs_ffxiv_client_ui_addoninclusionshop_inclusionshopatkvalues_inclusionshopitem
{
  pub __storage: [u8; 17280]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray60__ffxivclientstructs_ffxiv_client_ui_addoninclusionshop_inclusionshopatkvalues_inclusionshopitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::addon_inclusion_shop_members::inclusion_shop_atk_values_members::InclusionShopItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_inclusion_shop_members::inclusion_shop_atk_values_members::InclusionShopItem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray60__ffxivclientstructs_ffxiv_client_ui_agent_agentikdresult_catchresult {
  pub __storage: [u8; 720]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray60__ffxivclientstructs_ffxiv_client_ui_agent_agentikdresult_catchresult {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_ikd_result_members::CatchResult {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_ikd_result_members::CatchResult
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray60__ffxivclientstructs_ffxiv_client_ui_agent_agentikdresult_catchresultinfo {
  pub __storage: [u8; 720]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray60__ffxivclientstructs_ffxiv_client_ui_agent_agentikdresult_catchresultinfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_ikd_result_members::CatchResultInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_ikd_result_members::CatchResultInfo
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray60__ffxivclientstructs_ffxiv_client_ui_agent_agentinclusionshop_item {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::agent::agent_inclusion_shop_members::Item,
  pub __tail: [u8; 7552]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray60__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_shaderpackageresourcehandle
{
  pub __storage: [u8; 480]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray60__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_shaderpackageresourcehandle {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_shaderpackageresourcehandle { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_shaderpackageresourcehandle) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray60__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 236]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray60__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 472]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray61`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray61 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray61__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 60]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray61__ffxivclientstructs_ffxiv_client_ui_addonfreeshop_item {
  pub __storage: [u8; 2440]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray61__ffxivclientstructs_ffxiv_client_ui_addonfreeshop_item {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_free_shop_members::Item {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::addon_free_shop_members::Item) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray61__ffxivclientstructs_ffxiv_client_ui_agent_agentfreeshop_item {
  pub __storage: [u8; 1464]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray61__ffxivclientstructs_ffxiv_client_ui_agent_agentfreeshop_item {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_free_shop_members::Item {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::agent_free_shop_members::Item) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray61__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_addonfreeshop_item {
  pub __storage: [u8; 488]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray61__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_addonfreeshop_item {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_addonfreeshop_item {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_addonfreeshop_item
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray62`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray62 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray62__ffxivclientstructs_ffxiv_client_game_outdoorterritory_housingmapmarkerinfo {
  pub __storage: [u8; 1240]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray62__ffxivclientstructs_ffxiv_client_game_outdoorterritory_housingmapmarkerinfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::outdoor_territory_members::HousingMapMarkerInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::outdoor_territory_members::HousingMapMarkerInfo
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray62__ffxivclientstructs_ffxiv_client_game_ui_markerinfo {
  pub __storage: [u8; 8928]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray62__ffxivclientstructs_ffxiv_client_game_ui_markerinfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::ui::MarkerInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::ui::MarkerInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray633`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray633 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray633__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 2528]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray64`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray64 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray64__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 63]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray64__ffxivclientstructs_ffxiv_client_game_contentsreplaymanager_ffxivreplaychapter {
  pub __storage: [u8; 768]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray64__ffxivclientstructs_ffxiv_client_game_contentsreplaymanager_ffxivreplaychapter {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYChapter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::contents_replay_manager_members::FFXIVREPLAYChapter
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray64__ffxivclientstructs_ffxiv_client_system_framework_framework_exversionstring {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::system::framework::framework_members::ExVersionString,
  pub __tail: [u8; 2016]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray64__ffxivclientstructs_ffxiv_client_ui_addonairshipexploration_destination {
  pub __storage: [u8; 2048]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray64__ffxivclientstructs_ffxiv_client_ui_addonairshipexploration_destination {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_air_ship_exploration_members::Destination {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_air_ship_exploration_members::Destination
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray64__ffxivclientstructs_ffxiv_client_ui_agent_agenttelepottowndata_aetheryteentry {
  pub __storage: [u8; 1536]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray64__ffxivclientstructs_ffxiv_client_ui_agent_agenttelepottowndata_aetheryteentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_telepot_town_data_members::AetheryteEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_telepot_town_data_members::AetheryteEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray64__ffxivclientstructs_ffxiv_client_ui_arrays_crossworldlinkshellstringarray_crossworldsyncshellmemberstringarray
{
  pub __storage: [u8; 1024]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray64__ffxivclientstructs_ffxiv_client_ui_arrays_crossworldlinkshellstringarray_crossworldsyncshellmemberstringarray {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::client::ui::arrays::cross_world_link_shell_string_array_members::CrossWorldSyncshellMemberStringArray { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::arrays::cross_world_link_shell_string_array_members::CrossWorldSyncshellMemberStringArray) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray64__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 252]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray67`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray67 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray67__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 132]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray68`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray68 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray68__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_ui3dmodule_objectinfo
{
  pub __storage: [u8; 544]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray68__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_ui3dmodule_objectinfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_ui3dmodule_objectinfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_ui3dmodule_objectinfo
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 5]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_game_control_characterlookatcontrolparam {
  pub __storage: [u8; 2880]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_game_control_characterlookatcontrolparam {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::control::CharacterLookAtControlParam {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::control::CharacterLookAtControlParam) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_game_housingguestbookdata_housingguestbookentry {
  pub __storage: [u8; 1536]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_game_housingguestbookdata_housingguestbookentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::game::housing_guest_book_data_members::HousingGuestBookEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::housing_guest_book_data_members::HousingGuestBookEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_game_inventoryitem {
  pub __storage: [u8; 432]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_game_inventoryitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_game_mji_mjibuildingplacement {
  pub __storage: [u8; 96]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_game_mji_mjibuildingplacement {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::mji::MJIBuildingPlacement {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::mji::MJIBuildingPlacement) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_game_ui_recipenote_activecraftrequiredingredient {
  pub __storage: [u8; 72]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_game_ui_recipenote_activecraftrequiredingredient {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::game::ui::recipe_note_members::ActiveCraftRequiredIngredient {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::ui::recipe_note_members::ActiveCraftRequiredIngredient
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_game_ui_recipenote_recipeingredient {
  pub __storage: [u8; 816]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_game_ui_recipenote_recipeingredient {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::ui::recipe_note_members::RecipeIngredient {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::ui::recipe_note_members::RecipeIngredient
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  pub __storage: [u8; 624]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_addonactionbarx_dimensions {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_addonactionbarx_dimensions {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_action_bar_x_members::Dimensions {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::addon_action_bar_x_members::Dimensions) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_addonbannereditor_dropdownentry {
  pub __storage: [u8; 192]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_addonbannereditor_dropdownentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_banner_editor_members::DropdownEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::addon_banner_editor_members::DropdownEntry) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_addonjobhudblm1_astralgauge_astralsoulstack {
  pub __storage: [u8; 96]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_addonjobhudblm1_astralgauge_astralsoulstack {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::addon_job_hud_blm1_members::astral_gauge_members::AstralSoulStack {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_blm1_members::astral_gauge_members::AstralSoulStack
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_addonjobhudblm1_astralgaugesimple_astralstacksimple {
  pub __storage: [u8; 144]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_addonjobhudblm1_astralgaugesimple_astralstacksimple {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::addon_job_hud_blm1_members::astral_gauge_simple_members::AstralStackSimple {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_blm1_members::astral_gauge_simple_members::AstralStackSimple
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_addonrecipenote_ingredientnodes {
  pub __storage: [u8; 864]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_addonrecipenote_ingredientnodes {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_recipe_note_members::IngredientNodes {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::addon_recipe_note_members::IngredientNodes) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_agent_agentcharacard_activity {
  pub __storage: [u8; 672]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_agent_agentcharacard_activity {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_chara_card_members::Activity {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::agent_chara_card_members::Activity) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_agent_agentdawninterface_dawnexpansionentry {
  pub __storage: [u8; 96]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_agent_agentdawninterface_dawnexpansionentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_dawn_interface_members::DawnExpansionEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_dawn_interface_members::DawnExpansionEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_agent_agentmjicraftschedule_entrydata {
  pub __storage: [u8; 72]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_agent_agentmjicraftschedule_entrydata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_mji_craft_schedule_members::EntryData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_mji_craft_schedule_members::EntryData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_agent_agentmjinekomimirequest_itemdata {
  pub __storage: [u8; 768]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_agent_agentmjinekomimirequest_itemdata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_mji_nekomimi_request_members::ItemData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_mji_nekomimi_request_members::ItemData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_agent_fateprogresszone {
  pub __storage: [u8; 2016]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_agent_fateprogresszone {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::FateProgressZone {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::FateProgressZone) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_agent_minimapgatheringmarker {
  pub __storage: [u8; 1008]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_agent_minimapgatheringmarker {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::MiniMapGatheringMarker {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::MiniMapGatheringMarker) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_ffxiv_client_ui_info_crossrealmgroup {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::info::CrossRealmGroup,
  pub __tail: [u8; 4200]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentbutton
{
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray6__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentbutton {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbutton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbutton
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray6__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton
{
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl
  FixedSizeArray6__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton
{
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray6__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 20]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray6__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 40]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray6__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 20]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray6__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 10]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray7`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray7 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray70`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray70 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray70__ffxivclientstructs_ffxiv_client_ui_agent_tofuboard {
  pub __storage: [u8; 9520]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray70__ffxivclientstructs_ffxiv_client_ui_agent_tofuboard {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::TofuBoard {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::TofuBoard) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray70__ffxivclientstructs_ffxiv_client_ui_agent_tofuboardshort {
  pub __storage: [u8; 1680]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray70__ffxivclientstructs_ffxiv_client_ui_agent_tofuboardshort {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::TofuBoardShort {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::TofuBoardShort) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:generic-instance:4721839b47df1e23ef561d7820631661062339b683bde652d3e94f57ca68aad3: generic-layout-not-observed
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct FixedSizeArray70__ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_savedhotbargroup;
pub struct FixedSizeArray70__ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_savedhotbargroupView<'a> {
  bytes: &'a [u8]
}
impl<'a> FixedSizeArray70__ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_savedhotbargroupView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _element0 at source offset 0; provenance: FFXIVClientStructs.Interop.Generated.FixedArrays.g.cs
impl<'a> FixedSizeArray70__ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_savedhotbargroupView<'a> {
  pub fn _element0(&self) -> Option<crate::native::client::ui::misc::rapture_hotbar_module_members::SavedHotbarGroup> {
    let bytes = self.bytes.get(0..0 + 1440)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray70__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentdragdrop
{
  pub __storage: [u8; 560]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray70__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentdragdrop {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentdragdrop {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentdragdrop
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray70__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 276]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray70__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 138]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray72`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray72 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray72__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 71]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray72__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 568]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray74`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray74 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray746`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray746 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray746__ffxivclientstructs_ffxiv_client_ui_misc_configmodule_option {
  pub __storage: [u8; 23872]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray746__ffxivclientstructs_ffxiv_client_ui_misc_configmodule_option {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::config_module_members::Option {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::misc::config_module_members::Option) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray746__ffxivclientstructs_ffxiv_component_gui_atkvalue {
  pub __storage: [u8; 11936]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray746__ffxivclientstructs_ffxiv_component_gui_atkvalue {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::component::gui::AtkValue {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::component::gui::AtkValue) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray746__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 2980]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray74__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 292]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray74__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 292]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray75`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray75 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray751`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray751 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray751__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 750]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray75__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 74]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray75__ffxivclientstructs_ffxiv_client_ui_misc_tofushortobject {
  pub __storage: [u8; 4200]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray75__ffxivclientstructs_ffxiv_client_ui_misc_tofushortobject {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::TofuShortObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::misc::TofuShortObject) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray75__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 592]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray77`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray77 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray77__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 152]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray78`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray78 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray78__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 308]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray7__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray7__ffxivclientstructs_ffxiv_client_game_inventoryitem {
  pub __storage: [u8; 504]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray7__ffxivclientstructs_ffxiv_client_game_inventoryitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::InventoryItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::InventoryItem) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray7__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  pub __storage: [u8; 728]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray7__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray7__ffxivclientstructs_ffxiv_client_ui_addonmaincross_categorynodecontainer {
  pub __storage: [u8; 168]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray7__ffxivclientstructs_ffxiv_client_ui_addonmaincross_categorynodecontainer {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_main_cross_members::CategoryNodeContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_main_cross_members::CategoryNodeContainer
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray7__ffxivclientstructs_ffxiv_client_ui_addonmaincross_commandcategorydata {
  pub __storage: [u8; 224]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray7__ffxivclientstructs_ffxiv_client_ui_addonmaincross_commandcategorydata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_main_cross_members::CommandCategoryData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_main_cross_members::CommandCategoryData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray7__ffxivclientstructs_ffxiv_client_ui_agent_agentcontentsfinderreward_itemwrap {
  pub __storage: [u8; 1400]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray7__ffxivclientstructs_ffxiv_client_ui_agent_agentcontentsfinderreward_itemwrap {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_contents_finder_reward_members::ItemWrap {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_contents_finder_reward_members::ItemWrap
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray7__ffxivclientstructs_ffxiv_client_ui_agent_agentdawninterface_dawnpartymember {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::agent::agent_dawn_interface_members::DawnPartyMember,
  pub __tail: [u8; 12]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray7__ffxivclientstructs_ffxiv_client_ui_agent_mycitemcategory {
  pub __storage: [u8; 2716]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray7__ffxivclientstructs_ffxiv_client_ui_agent_mycitemcategory {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::MycItemCategory {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::MycItemCategory) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray7__ffxivclientstructs_ffxiv_client_ui_arrays_partylistnumberarray_partylistmembernumberarray {
  pub __storage: [u8; 1204]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray7__ffxivclientstructs_ffxiv_client_ui_arrays_partylistnumberarray_partylistmembernumberarray {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::arrays::party_list_number_array_members::PartyListMemberNumberArray {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::arrays::party_list_number_array_members::PartyListMemberNumberArray
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray7__ffxivclientstructs_ffxiv_component_gui_atksimpletween {
  pub __storage: [u8; 560]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray7__ffxivclientstructs_ffxiv_component_gui_atksimpletween {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::component::gui::AtkSimpleTween {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::component::gui::AtkSimpleTween) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray7__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_file_filehandle {
  pub __storage: [u8; 56]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray7__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_file_filehandle {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_file_filehandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_file_filehandle
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray7__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_file_filehandlepage
{
  pub __storage: [u8; 56]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray7__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_file_filehandlepage {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_file_filehandlepage {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_file_filehandlepage
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray7__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_bonamikloadresourcehandle
{
  pub __storage: [u8; 56]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray7__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_bonamikloadresourcehandle {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_bonamikloadresourcehandle { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_bonamikloadresourcehandle) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray7__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_kinedriverloadresourcehandle
{
  pub __storage: [u8; 56]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray7__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_kinedriverloadresourcehandle {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_kinedriverloadresourcehandle { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_kinedriverloadresourcehandle) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray7__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_skeletonresourcehandle
{
  pub __storage: [u8; 56]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray7__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_skeletonresourcehandle {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_skeletonresourcehandle { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_skeletonresourcehandle) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray7__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 24]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray7__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 24]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray7__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 12]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray8`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray8 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray80`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray80 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray800`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray800 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray8000`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray8000 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:generic-instance:9cf268d158067bf6b8282c8383216a2584cf2d56eaf98b7e5e597621d91ce24e: generic-layout-not-observed
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct FixedSizeArray8000__ffxivclientstructs_ffxiv_client_ui_agent_prismboxitem;
pub struct FixedSizeArray8000__ffxivclientstructs_ffxiv_client_ui_agent_prismboxitemView<'a> {
  bytes: &'a [u8]
}
impl<'a> FixedSizeArray8000__ffxivclientstructs_ffxiv_client_ui_agent_prismboxitemView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _element0 at source offset 0; provenance: FFXIVClientStructs.Interop.Generated.FixedArrays.g.cs
impl<'a> FixedSizeArray8000__ffxivclientstructs_ffxiv_client_ui_agent_prismboxitemView<'a> {
  pub fn _element0(&self) -> Option<crate::native::client::ui::agent::PrismBoxItem> {
    let bytes = self.bytes.get(0..0 + 144)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray800__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 799]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray800__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 3196]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray800__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 1598]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray801`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray801 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray801__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 800]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray80__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 79]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray80__ffxivclientstructs_ffxiv_client_game_recastdetail {
  pub __storage: [u8; 1600]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray80__ffxivclientstructs_ffxiv_client_game_recastdetail {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::RecastDetail {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::RecastDetail) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray80__ffxivclientstructs_ffxiv_client_ui_actioninfo {
  pub __storage: [u8; 4480]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray80__ffxivclientstructs_ffxiv_client_ui_actioninfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::ActionInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::ActionInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray80__ffxivclientstructs_ffxiv_client_ui_agent_agentdawninterface_dawncontententry {
  pub __storage: [u8; 19200]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray80__ffxivclientstructs_ffxiv_client_ui_agent_agentdawninterface_dawncontententry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_dawn_interface_members::DawnContentEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray80__ffxivclientstructs_ffxiv_client_ui_misc_akatsukinotemodule_akatsukinoteentry {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::misc::akatsuki_note_module_members::AkatsukiNoteEntry,
  pub __tail: [u8; 158]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray80__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentdawninterface_dawncontententry
{
  pub __storage: [u8; 640]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray80__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentdawninterface_dawncontententry {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_agent_agentdawninterface_dawncontententry { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_agent_agentdawninterface_dawncontententry) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray819`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray819 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:generic-instance:c62fdf8635e2b2d6bae4d81cce031a7740fb554504dd047d1c6124e93d5342c3: generic-layout-not-observed
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct FixedSizeArray819__ffxivclientstructs_ffxiv_client_ui_ui3dmodule_objectinfo;
pub struct FixedSizeArray819__ffxivclientstructs_ffxiv_client_ui_ui3dmodule_objectinfoView<'a> {
  bytes: &'a [u8]
}
impl<'a> FixedSizeArray819__ffxivclientstructs_ffxiv_client_ui_ui3dmodule_objectinfoView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _element0 at source offset 0; provenance: FFXIVClientStructs.Interop.Generated.FixedArrays.g.cs
impl<'a> FixedSizeArray819__ffxivclientstructs_ffxiv_client_ui_ui3dmodule_objectinfoView<'a> {
  pub fn _element0(&self) -> Option<crate::native::client::ui::ui3d_module_members::ObjectInfo> {
    let bytes = self.bytes.get(0..0 + 96)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray819__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject
{
  pub __storage: [u8; 6552]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray819__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_object_gameobject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_object_gameobject
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray819__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_ui3dmodule_objectinfo
{
  pub __storage: [u8; 6552]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray819__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_ui3dmodule_objectinfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_ui3dmodule_objectinfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_ui3dmodule_objectinfo
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray82`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray82 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray82__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 81]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray82__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  pub __storage: [u8; 8528]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray82__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray84`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray84 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray84__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 83]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray87`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray87 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray8704`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray8704 {}
