// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray28__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 27]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray28__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_equipmentdeformerparameterreso_e795763e
{
  pub __storage: [u8; 224]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray28__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_system_resource_handle_equipmentdeformerparameterreso_e795763e {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_equipmentdeformerparameterresourcehandle { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_resource_handle_equipmentdeformerparameterresourcehandle) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray296`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray296 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray296__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 1180]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__bool {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_apartmentbuildingstate {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::game::ApartmentBuildingState,
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_character_equipmentmodelid {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_character_equipmentmodelid {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::character::EquipmentModelId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::character::EquipmentModelId) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_character_vfxcontainer_tether {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_character_vfxcontainer_tether {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::character::vfx_container_members::Tether {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::character::vfx_container_members::Tether) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_character_weaponmodelid {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_character_weaponmodelid {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::character::WeaponModelId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::character::WeaponModelId) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_inventorytype {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_inventorytype {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::InventoryType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::InventoryType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_mji_mjigranarystate {
  pub __storage: [u8; 144]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_mji_mjigranarystate {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::mji::MJIGranaryState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::mji::MJIGranaryState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_ui_achievement_achievementbitmap {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::game::ui::achievement_members::AchievementBitmap,
  pub __tail: [u8; 510]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_ui_achievement_achievementstate {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_ui_achievement_achievementstate {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::ui::achievement_members::AchievementState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::ui::achievement_members::AchievementState
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_ui_fishingnoteloadstate {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_ui_fishingnoteloadstate {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::ui::FishingNoteLoadState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::ui::FishingNoteLoadState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_ui_recipenote_recipecrystal {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::game::ui::recipe_note_members::RecipeCrystal,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:generic-instance:82bf033ef2540c4f9ac5606483b0794d39dbf37669e2d5bd8bc1c942497523a5: generic-layout-not-observed
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_wks_wksmechaevent;
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_wks_wksmechaeventView<'a> {
  bytes: &'a [u8]
}
impl<'a> FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_wks_wksmechaeventView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _element0 at source offset 0; provenance: FFXIVClientStructs.Interop.Generated.FixedArrays.g.cs
impl<'a> FixedSizeArray2__ffxivclientstructs_ffxiv_client_game_wks_wksmechaeventView<'a> {
  pub fn _element0(&self) -> Option<crate::native::client::game::wks::WKSMechaEvent> {
    let bytes = self.bytes.get(0..0 + 33472)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_graphics_bytecolor {
  pub __storage: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_graphics_bytecolor {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::graphics::ByteColor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::graphics::ByteColor) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_system_input_keysetting {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::system::input::KeySetting,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  pub __storage: [u8; 208]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_system_string_utf8string {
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
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_addonjobhudxbm0_tpgauge_gauge {
  pub __storage: [u8; 208]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_addonjobhudxbm0_tpgauge_gauge {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_job_hud_xbm0_members::tp_gauge_members::Gauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_xbm0_members::tp_gauge_members::Gauge
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_addonjobhudxbm0_tpgaugesimple_gauge {
  pub __storage: [u8; 176]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_addonjobhudxbm0_tpgaugesimple_gauge {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::addon_job_hud_xbm0_members::tp_gauge_simple_members::Gauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_job_hud_xbm0_members::tp_gauge_simple_members::Gauge
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_addonrecipenote_crystalnodes {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_addonrecipenote_crystalnodes {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_recipe_note_members::CrystalNodes {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::addon_recipe_note_members::CrystalNodes) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_agent_agentdawnstory_dawnrewarditementry {
  pub __storage: [u8; 240]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_agent_agentdawnstory_dawnrewarditementry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_dawn_story_members::DawnRewardItemEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_dawn_story_members::DawnRewardItemEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_agent_agentfishguide_tabselection {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::agent::agent_fish_guide_members::TabSelection,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_agent_agenthousingplant_selecteditem {
  pub __storage: [u8; 32]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_agent_agenthousingplant_selecteditem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_housing_plant_members::SelectedItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_housing_plant_members::SelectedItem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_agent_contextmenu {
  pub __storage: [u8; 3408]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_agent_contextmenu {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::ContextMenu {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::ContextMenu) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_arrays_partylistnumberarray_partylistmembernumberarray {
  pub __storage: [u8; 344]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_arrays_partylistnumberarray_partylistmembernumberarray {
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
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_dutyactionslot {
  pub __storage: [u8; 480]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_client_ui_misc_rapturehotbarmodule_dutyactionslot {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::rapture_hotbar_module_members::DutyActionSlot {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::misc::rapture_hotbar_module_members::DutyActionSlot
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_component_gui_atkcomponentgaugebar_gaugevalue {
  pub __storage: [u8; 32]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_component_gui_atkcomponentgaugebar_gaugevalue {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::component::gui::atk_component_gauge_bar_members::GaugeValue {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::component::gui::atk_component_gauge_bar_members::GaugeValue
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_component_gui_atkcomponentgaugebar_gaugevaluetransitiondata {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_component_gui_atkcomponentgaugebar_gaugevaluetransitiondata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::component::gui::atk_component_gauge_bar_members::GaugeValueTransitionData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::component::gui::atk_component_gauge_bar_members::GaugeValueTransitionData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_component_gui_atkcomponenticon_indicatornodesentry {
  pub __storage: [u8; 32]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_component_gui_atkcomponenticon_indicatornodesentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::component::gui::atk_component_icon_members::IndicatorNodesEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::component::gui::atk_component_icon_members::IndicatorNodesEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_ffxiv_component_gui_atkinputmanager_savedmouseclick {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_ffxiv_component_gui_atkinputmanager_savedmouseclick {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::component::gui::atk_input_manager_members::SavedMouseClick {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::component::gui::atk_input_manager_members::SavedMouseClick
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_havok_animation_playback_sampleandblend_hkasampleblendjob {
  pub __storage: [u8; 224]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_havok_animation_playback_sampleandblend_hkasampleblendjob {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::havok::animation::playback::sample_and_blend::hkaSampleBlendJob
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_texture {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_texture {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_kernel_texture
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_primitive_server
{
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_primitive_server {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_primitive_server {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_primitive_server
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcollisionnode {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcollisionnode {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcollisionnode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcollisionnode
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton
{
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl
  FixedSizeArray2__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton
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
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponenttextninegrid
{
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl
  FixedSizeArray2__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponenttextninegrid
{
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponenttextninegrid {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponenttextninegrid
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkresnode {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkresnode {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkresnode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkresnode
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_interop_pointer_nint {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_interop_pointer_nint {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__nint {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::interop::Pointer__nint) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray2__ffxivclientstructs_std_stdvector_ffxivclientstructs_ffxiv_client_game_event_massivepccontenttodo
{
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray2__ffxivclientstructs_std_stdvector_ffxivclientstructs_ffxiv_client_game_event_massivepccontenttodo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_massivepccontenttodo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_massivepccontenttodo
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray2__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray2__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray2__nint {
  #[doc = "source-name: _element0"]
  pub _element0: isize,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray2__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray2__ulong {
  #[doc = "source-name: _element0"]
  pub _element0: u64,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray2__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray3`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray3 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray30`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray30 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray300`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray300 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray300__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 2392]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray30__bool {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 29]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray30__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 29]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray30__ffxivclientstructs_ffxiv_application_network_workdefinitions_questwork {
  pub __storage: [u8; 720]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray30__ffxivclientstructs_ffxiv_application_network_workdefinitions_questwork {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::application::network::work_definitions::QuestWork {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::application::network::work_definitions::QuestWork) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray30__ffxivclientstructs_ffxiv_client_game_network_commonspawndata_statuseffect {
  pub __storage: [u8; 360]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray30__ffxivclientstructs_ffxiv_client_game_network_commonspawndata_statuseffect {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::network::common_spawn_data_members::StatusEffect {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::network::common_spawn_data_members::StatusEffect
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray30__ffxivclientstructs_ffxiv_client_game_ui_markerinfo {
  pub __storage: [u8; 4320]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray30__ffxivclientstructs_ffxiv_client_game_ui_markerinfo {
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
#[repr(C)]
pub struct FixedSizeArray30__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  pub __storage: [u8; 3120]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray30__ffxivclientstructs_ffxiv_client_system_string_utf8string {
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
pub struct FixedSizeArray30__ffxivclientstructs_ffxiv_client_ui_addonairshipexplorationresult_rewarditemdata {
  pub __storage: [u8; 360]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray30__ffxivclientstructs_ffxiv_client_ui_addonairshipexplorationresult_rewarditemdata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::addon_air_ship_exploration_result_members::RewardItemData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_air_ship_exploration_result_members::RewardItemData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray30__ffxivclientstructs_ffxiv_client_ui_addonglassselect_glassesstyleentry {
  pub __storage: [u8; 6720]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray30__ffxivclientstructs_ffxiv_client_ui_addonglassselect_glassesstyleentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_glass_select_members::GlassesStyleEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_glass_select_members::GlassesStyleEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray30__ffxivclientstructs_ffxiv_client_ui_agent_agentalarm_alarm {
  pub __storage: [u8; 3840]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray30__ffxivclientstructs_ffxiv_client_ui_agent_agentalarm_alarm {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_alarm_members::Alarm {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::agent_alarm_members::Alarm) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray30__ffxivclientstructs_ffxiv_client_ui_agent_agentinclusionshop_category {
  pub __storage: [u8; 4080]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray30__ffxivclientstructs_ffxiv_client_ui_agent_agentinclusionshop_category {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::agent_inclusion_shop_members::Category {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_inclusion_shop_members::Category
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray30__ffxivclientstructs_ffxiv_client_ui_agent_hudstatus_displaystatus {
  pub __storage: [u8; 360]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray30__ffxivclientstructs_ffxiv_client_ui_agent_hudstatus_displaystatus {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::hud_status_members::DisplayStatus {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::hud_status_members::DisplayStatus) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray30__ffxivclientstructs_ffxiv_client_ui_agent_hudtargetinfobufftimeremainingcacheentry {
  pub __storage: [u8; 360]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray30__ffxivclientstructs_ffxiv_client_ui_agent_hudtargetinfobufftimeremainingcacheentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::HudTargetInfoBuffTimeRemainingCacheEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::HudTargetInfoBuffTimeRemainingCacheEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray30__ffxivclientstructs_ffxiv_client_ui_misc_fieldmarkerpreset {
  pub __storage: [u8; 3120]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray30__ffxivclientstructs_ffxiv_client_ui_misc_fieldmarkerpreset {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::FieldMarkerPreset {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::misc::FieldMarkerPreset) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray30__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentbase
{
  pub __storage: [u8; 240]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray30__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentbase {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray30__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentbutton
{
  pub __storage: [u8; 240]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray30__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentbutton {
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
pub struct FixedSizeArray30__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponenticon
{
  pub __storage: [u8; 240]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray30__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponenticon {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponenticon {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponenticon
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray30__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 232]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray30__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 116]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray30__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 58]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray31`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray31 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray31__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 30]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray31__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 120]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray32`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray32 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray32__bool {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 31]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray32__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 31]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray32__ffxivclientstructs_ffxiv_client_game_character_actioneffecthandler_effectentry {
  pub __storage: [u8; 3840]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray32__ffxivclientstructs_ffxiv_client_game_character_actioneffecthandler_effectentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::character::action_effect_handler_members::EffectEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::character::action_effect_handler_members::EffectEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray32__ffxivclientstructs_ffxiv_client_game_event_eventhandlerselector_option {
  pub __storage: [u8; 1024]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray32__ffxivclientstructs_ffxiv_client_game_event_eventhandlerselector_option {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::event::event_handler_selector_members::Option {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::event::event_handler_selector_members::Option
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray32__ffxivclientstructs_ffxiv_client_game_fate_fatecontext_fateobjective {
  pub __storage: [u8; 1024]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray32__ffxivclientstructs_ffxiv_client_game_fate_fatecontext_fateobjective {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::fate::fate_context_members::FateObjective {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::fate::fate_context_members::FateObjective
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray32__ffxivclientstructs_ffxiv_client_game_object_gameobjectid {
  pub __storage: [u8; 256]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray32__ffxivclientstructs_ffxiv_client_game_object_gameobjectid {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::object::GameObjectId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::object::GameObjectId) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray32__ffxivclientstructs_ffxiv_client_game_ui_hateinfo {
  pub __storage: [u8; 256]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray32__ffxivclientstructs_ffxiv_client_game_ui_hateinfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::ui::HateInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::ui::HateInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray32__ffxivclientstructs_ffxiv_client_game_ui_haterinfo {
  pub __storage: [u8; 2304]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray32__ffxivclientstructs_ffxiv_client_game_ui_haterinfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::ui::HaterInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::ui::HaterInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray32__ffxivclientstructs_ffxiv_client_game_ui_npcyell_npcyellinfo {
  pub __storage: [u8; 8960]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray32__ffxivclientstructs_ffxiv_client_game_ui_npcyell_npcyellinfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::ui::npc_yell_members::NpcYellInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::ui::npc_yell_members::NpcYellInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray32__ffxivclientstructs_ffxiv_client_game_ui_npcyell_npcyellslot {
  pub __storage: [u8; 1280]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray32__ffxivclientstructs_ffxiv_client_game_ui_npcyell_npcyellslot {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::ui::npc_yell_members::NpcYellSlot {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::ui::npc_yell_members::NpcYellSlot) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray32__ffxivclientstructs_ffxiv_client_ui_agent_agentlookingforgroup_treasuremapdetail {
  pub __storage: [u8; 3840]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray32__ffxivclientstructs_ffxiv_client_ui_agent_agentlookingforgroup_treasuremapdetail {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::agent::agent_looking_for_group_members::TreasureMapDetail {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_looking_for_group_members::TreasureMapDetail
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray32__ffxivclientstructs_ffxiv_client_ui_misc_flagstatusmodule_patchmarkidentry {
  pub __storage: [u8; 256]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray32__ffxivclientstructs_ffxiv_client_ui_misc_flagstatusmodule_patchmarkidentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::flag_status_module_members::PatchMarkIdEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::misc::flag_status_module_members::PatchMarkIdEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray32__ffxivclientstructs_ffxiv_component_gui_atkeventdispatcher {
  pub __storage: [u8; 1280]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray32__ffxivclientstructs_ffxiv_component_gui_atkeventdispatcher {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::component::gui::AtkEventDispatcher {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::component::gui::AtkEventDispatcher) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray32__ffxivclientstructs_std_stdvector_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjicra_4278d465
{
  pub __storage: [u8; 768]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray32__ffxivclientstructs_std_stdvector_ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjicra_4278d465 {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjicraftschedule_craftdata { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_agentmjicraftschedule_craftdata) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray32__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 124]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray32__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 62]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray33`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray33 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray33__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 32]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray34`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray34 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray34__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 33]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray34__ffxivclientstructs_ffxiv_client_ui_addoncharacterclass_classentry {
  pub __storage: [u8; 1360]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray34__ffxivclientstructs_ffxiv_client_ui_addoncharacterclass_classentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_character_class_members::ClassEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::addon_character_class_members::ClassEntry) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray34__ffxivclientstructs_ffxiv_component_gui_atkvalue {
  pub __storage: [u8; 544]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray34__ffxivclientstructs_ffxiv_component_gui_atkvalue {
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
#[repr(C)]
pub struct FixedSizeArray34__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentbase
{
  pub __storage: [u8; 272]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray34__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentbase {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentbase
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray34__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkmoduleinterface_atkeventinterface
{
  pub __storage: [u8; 272]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray34__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkmoduleinterface_atkeventinterface {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkmoduleinterface_atkeventinterface { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkmoduleinterface_atkeventinterface) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray34__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 132]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray34__long {
  #[doc = "source-name: _element0"]
  pub _element0: i64,
  pub __tail: [u8; 264]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray35`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray35 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray35__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 34]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray35__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_info_infoproxyinterface
{
  pub __storage: [u8; 280]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray35__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_info_infoproxyinterface {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_info_infoproxyinterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_info_infoproxyinterface
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray35__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentdragdrop
{
  pub __storage: [u8; 280]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray35__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentdragdrop {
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
pub struct FixedSizeArray35__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 136]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray35__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 272]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray35__short {
  #[doc = "source-name: _element0"]
  pub _element0: i16,
  pub __tail: [u8; 68]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray35__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 136]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray37`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray37 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray37__ffxivclientstructs_ffxiv_client_game_fate_fatecontext_fatemapmarker {
  pub __storage: [u8; 7696]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray37__ffxivclientstructs_ffxiv_client_game_fate_fatecontext_fatemapmarker {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::fate::fate_context_members::FateMapMarker {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::fate::fate_context_members::FateMapMarker
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray38`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray38 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray384`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray384 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray384__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 383]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray38__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 37]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray393`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray393 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray393__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 3136]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray397`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray397 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray397__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 3168]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray3__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray3__ffxivclientstructs_ffxiv_client_game_character_drawobjectdata {
  pub __storage: [u8; 336]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray3__ffxivclientstructs_ffxiv_client_game_character_drawobjectdata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::character::DrawObjectData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::character::DrawObjectData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray3__ffxivclientstructs_ffxiv_client_game_character_weaponmodelid {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray3__ffxivclientstructs_ffxiv_client_game_character_weaponmodelid {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::character::WeaponModelId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::character::WeaponModelId) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray3__ffxivclientstructs_ffxiv_client_game_mji_mjifarmpastureplacement {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::game::mji::MJIFarmPasturePlacement,
  pub __tail: [u8; 24]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray3__ffxivclientstructs_ffxiv_client_game_weathermanager_serverweather {
  pub __storage: [u8; 72]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray3__ffxivclientstructs_ffxiv_client_game_weathermanager_serverweather {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::weather_manager_members::ServerWeather {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::weather_manager_members::ServerWeather) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray3__ffxivclientstructs_ffxiv_client_game_wks_wksmanager_wksmastermissionstate {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray3__ffxivclientstructs_ffxiv_client_game_wks_wksmanager_wksmastermissionstate {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::wks::wks_manager_members::WKSMasterMissionState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::wks::wks_manager_members::WKSMasterMissionState
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray3__ffxivclientstructs_ffxiv_client_game_wks_wksmanager_wksmissionstate {
  pub __storage: [u8; 36]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray3__ffxivclientstructs_ffxiv_client_game_wks_wksmanager_wksmissionstate {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::wks::wks_manager_members::WKSMissionState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::wks::wks_manager_members::WKSMissionState
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray3__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  pub __storage: [u8; 312]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray3__ffxivclientstructs_ffxiv_client_system_string_utf8string {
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
