// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:generic-instance:ae6786be8a3034e0d076e407fb4760a25ce6e646e47fd8d649b6f19b97042a28: generic-layout-not-observed
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct FixedSizeArray8704__ffxivclientstructs_ffxiv_client_system_file_filehandle;
pub struct FixedSizeArray8704__ffxivclientstructs_ffxiv_client_system_file_filehandleView<'a> {
  bytes: &'a [u8]
}
impl<'a> FixedSizeArray8704__ffxivclientstructs_ffxiv_client_system_file_filehandleView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _element0 at source offset 0; provenance: FFXIVClientStructs.Interop.Generated.FixedArrays.g.cs
impl<'a> FixedSizeArray8704__ffxivclientstructs_ffxiv_client_system_file_filehandleView<'a> {
  pub fn _element0(&self) -> Option<crate::native::client::system::file::FileHandle> {
    let bytes = self.bytes.get(0..0 + 32)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray87__ffxivclientstructs_ffxiv_client_graphics_render_view {
  pub __storage: [u8; 34800]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray87__ffxivclientstructs_ffxiv_client_graphics_render_view {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::graphics::render::View {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::graphics::render::View) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__bool {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_character_actioneffecthandler_effect {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_character_actioneffecthandler_effect {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::character::action_effect_handler_members::Effect {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::character::action_effect_handler_members::Effect
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_control_spectatorsystem_spectatorspot {
  pub __storage: [u8; 160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_control_spectatorsystem_spectatorspot {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::control::spectator_system_members::SpectatorSpot {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::control::spectator_system_members::SpectatorSpot
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_event_battlelevedirector_levedatastruct {
  pub __storage: [u8; 384]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_event_battlelevedirector_levedatastruct {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::event::battle_leve_director_members::LeveDataStruct {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::event::battle_leve_director_members::LeveDataStruct
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_gamemain_festival {
  pub __storage: [u8; 32]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_gamemain_festival {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::game_main_members::Festival {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::game_main_members::Festival) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_gcarmymember {
  pub __storage: [u8; 704]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_gcarmymember {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::GcArmyMember {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::GcArmyMember) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_group_partymember {
  pub __storage: [u8; 9344]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_group_partymember {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::group::PartyMember {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::group::PartyMember) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_housingobjectmanager_housingobjectdata_housingobjectdatavalueset
{
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl
  FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_housingobjectmanager_housingobjectdata_housingobjectdatavalueset
{
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::game::housing_object_manager_members::housing_object_data_members::HousingObjectDataValueSet
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::housing_object_manager_members::housing_object_data_members::HousingObjectDataValueSet
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_ui_fieldmarker {
  pub __storage: [u8; 256]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_ui_fieldmarker {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::ui::FieldMarker {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::ui::FieldMarker) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_ui_questtodolist_trackedquest_levelentry {
  pub __storage: [u8; 224]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_ui_questtodolist_trackedquest_levelentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::game::ui::quest_todo_list_members::tracked_quest_members::LevelEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::game::ui::quest_todo_list_members::tracked_quest_members::LevelEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_game_ui_recipenote_notebookdivisionidsarray {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::game::ui::recipe_note_members::NoteBookDivisionIdsArray,
  pub __tail: [u8; 938]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_graphics_scene_envspace {
  pub __storage: [u8; 1920]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_graphics_scene_envspace {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::graphics::scene::EnvSpace {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::graphics::scene::EnvSpace) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_layoutengine_outdoorplotfixturedata {
  pub __storage: [u8; 320]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_layoutengine_outdoorplotfixturedata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::layout_engine::OutdoorPlotFixtureData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::layout_engine::OutdoorPlotFixtureData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  pub __storage: [u8; 832]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_system_string_utf8string {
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
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_addonactioncross_helpmessage {
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_addonactioncross_helpmessage {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_action_cross_members::HelpMessage {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::addon_action_cross_members::HelpMessage) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_addonalliance48_alliance48memberstruct {
  pub __storage: [u8; 320]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_addonalliance48_alliance48memberstruct {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_alliance48_members::Alliance48MemberStruct {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_alliance48_members::Alliance48MemberStruct
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_addonalliancelistx_alliancememberstruct {
  pub __storage: [u8; 512]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_addonalliancelistx_alliancememberstruct {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_alliance_list_x_members::AllianceMemberStruct {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_alliance_list_x_members::AllianceMemberStruct
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_addonfieldmarkerinfo {
  pub __storage: [u8; 192]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_addonfieldmarkerinfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::AddonFieldMarkerInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::AddonFieldMarkerInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_addonpartylist_partylistmemberstruct {
  pub __storage: [u8; 2048]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_addonpartylist_partylistmemberstruct {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_party_list_members::PartyListMemberStruct {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_party_list_members::PartyListMemberStruct
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_agent_agentbannerinterface_storage_characterdata {
  pub __storage: [u8; 16000]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_agent_agentbannerinterface_storage_characterdata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::agent::agent_banner_interface_members::storage_members::CharacterData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_banner_interface_members::storage_members::CharacterData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_agent_agentraidfinder_tabdata_tabentrydata {
  pub __storage: [u8; 160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_agent_agentraidfinder_tabdata_tabentrydata {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::agent::agent_raid_finder_members::tab_data_members::TabEntryData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_raid_finder_members::tab_data_members::TabEntryData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_agent_supplyprovisioningitem {
  pub __storage: [u8; 1344]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_agent_supplyprovisioningitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::agent::SupplyProvisioningItem {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::agent::SupplyProvisioningItem) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_arrays_alliancelistnumberarray_alliancelistmembernumberarray
{
  pub __storage: [u8; 224]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_arrays_alliancelistnumberarray_alliancelistmembernumberarray {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::arrays::alliance_list_number_array_members::AllianceListMemberNumberArray {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::arrays::alliance_list_number_array_members::AllianceListMemberNumberArray
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_arrays_enemylistnumberarray_enemylistenemynumberarray {
  pub __storage: [u8; 192]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_arrays_enemylistnumberarray_enemylistenemynumberarray {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::arrays::enemy_list_number_array_members::EnemyListEnemyNumberArray {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::arrays::enemy_list_number_array_members::EnemyListEnemyNumberArray
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_arrays_enemyliststringarray_enemylistenemystringarray {
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_arrays_enemyliststringarray_enemylistenemystringarray {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::arrays::enemy_list_string_array_members::EnemyListEnemyStringArray {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::arrays::enemy_list_string_array_members::EnemyListEnemyStringArray
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_arrays_partylistnumberarray_partylistmembernumberarray {
  pub __storage: [u8; 1376]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_arrays_partylistnumberarray_partylistmembernumberarray {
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
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_info_crossrealmmember {
  pub __storage: [u8; 832]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_info_crossrealmmember {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::info::CrossRealmMember {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::info::CrossRealmMember) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_info_infoproxycrossworldlinkshell_crossworldlinkshellentry
{
  pub __storage: [u8; 1088]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_info_infoproxycrossworldlinkshell_crossworldlinkshellentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::info::info_proxy_cross_world_linkshell_members::CrossWorldLinkshellEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::info::info_proxy_cross_world_linkshell_members::CrossWorldLinkshellEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_info_infoproxylinkshell_entry {
  pub __storage: [u8; 192]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_info_infoproxylinkshell_entry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::info::info_proxy_linkshell_members::Entry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::info::info_proxy_linkshell_members::Entry) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_misc_aoznotemodule_aozcrosshotbar {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::misc::aoz_note_module_members::AozCrossHotBar,
  pub __tail: [u8; 112]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_misc_aoznotemodule_aozcrosshotbarmacroflag {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::misc::aoz_note_module_members::AozCrossHotBarMacroFlag,
  pub __tail: [u8; 112]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_misc_gamepresetpoint {
  pub __storage: [u8; 96]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_misc_gamepresetpoint {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::misc::GamePresetPoint {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::misc::GamePresetPoint) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_misc_recipefavoritemodule_craftingtypeentry {
  #[doc = "source-name: _element0"]
  pub _element0: crate::native::client::ui::misc::recipe_favorite_module_members::CraftingTypeEntry,
  pub __tail: [u8; 280]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_raidfinderdutyentry {
  pub __storage: [u8; 2560]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_client_ui_raidfinderdutyentry {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::RaidFinderDutyEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::RaidFinderDutyEntry) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_common_math_vector4 {
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_common_math_vector4 {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::common::math::Vector4 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::common::math::Vector4) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_component_gui_atktimelinekeygroup {
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_component_gui_atktimelinekeygroup {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::component::gui::AtkTimelineKeyGroup {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::component::gui::AtkTimelineKeyGroup) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_component_gui_atktimer {
  pub __storage: [u8; 384]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_component_gui_atktimer {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::component::gui::AtkTimer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::component::gui::AtkTimer) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_ffxiv_component_gui_atkvalue {
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_ffxiv_component_gui_atkvalue {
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
pub struct FixedSizeArray8__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_texture {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_kernel_texture {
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
pub struct FixedSizeArray8__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_render_camera {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_graphics_render_camera {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_render_camera {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_graphics_render_camera
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentbutton
{
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentbutton {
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
pub struct FixedSizeArray8__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentcheckbox
{
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentcheckbox {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentcheckbox {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentcheckbox
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentnode {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentnode {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentnode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkcomponentnode
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkmanagedinterface
{
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray8__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkmanagedinterface {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkmanagedinterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkmanagedinterface
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray8__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 28]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray8__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 56]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray8__sbyte {
  #[doc = "source-name: _element0"]
  pub _element0: i8,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray8__short {
  #[doc = "source-name: _element0"]
  pub _element0: i16,
  pub __tail: [u8; 14]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray8__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 28]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray8__ulong {
  #[doc = "source-name: _element0"]
  pub _element0: u64,
  pub __tail: [u8; 56]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray8__ushort {
  #[doc = "source-name: _element0"]
  pub _element0: u16,
  pub __tail: [u8; 14]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray9`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray9 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray91`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray91 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray91__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 90]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray92`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray92 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray92__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 91]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray94`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray94 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray94__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 93]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray94__float {
  #[doc = "source-name: _element0"]
  pub _element0: f32,
  pub __tail: [u8; 372]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray960`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray960 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:generic-instance:1a3add9e90c477741850d1e63099b7dec62763d89dd3cde3f28c28ea79ad00af: generic-layout-not-observed
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct FixedSizeArray960__ffxivclientstructs_ffxiv_client_ui_agent_agentdawninterface_dawnmemberentry;
pub struct FixedSizeArray960__ffxivclientstructs_ffxiv_client_ui_agent_agentdawninterface_dawnmemberentryView<'a> {
  bytes: &'a [u8]
}
impl<'a> FixedSizeArray960__ffxivclientstructs_ffxiv_client_ui_agent_agentdawninterface_dawnmemberentryView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _element0 at source offset 0; provenance: FFXIVClientStructs.Interop.Generated.FixedArrays.g.cs
impl<'a> FixedSizeArray960__ffxivclientstructs_ffxiv_client_ui_agent_agentdawninterface_dawnmemberentryView<'a> {
  pub fn _element0(&self) -> Option<crate::native::client::ui::agent::agent_dawn_interface_members::DawnMemberEntry> {
    let bytes = self.bytes.get(0..0 + 408)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray98`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray98 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray98__ffxivclientstructs_ffxiv_component_gui_atkvalue {
  pub __storage: [u8; 1568]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray98__ffxivclientstructs_ffxiv_component_gui_atkvalue {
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
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray99`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray99 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.Interop.Generated.FixedSizeArray991`1: generic-layout-not-observed
#[doc = "Opaque pointer target; object layout is intentionally unavailable"]
pub enum FixedSizeArray991 {}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray991__ffxivclientstructs_ffxiv_client_ui_raptureatkmodule_addonfactoryinfo {
  pub __storage: [u8; 39640]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray991__ffxivclientstructs_ffxiv_client_ui_raptureatkmodule_addonfactoryinfo {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::rapture_atk_module_members::AddonFactoryInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::rapture_atk_module_members::AddonFactoryInfo
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray99__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  pub __storage: [u8; 10296]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray99__ffxivclientstructs_ffxiv_client_system_string_utf8string {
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
pub struct FixedSizeArray9__byte {
  #[doc = "source-name: _element0"]
  pub _element0: u8,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray9__ffxivclientstructs_ffxiv_client_game_ui_buddy_buddymember {
  pub __storage: [u8; 9072]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray9__ffxivclientstructs_ffxiv_client_game_ui_buddy_buddymember {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::game::ui::buddy_members::BuddyMember {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(&mut self, value: crate::native::client::game::ui::buddy_members::BuddyMember) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray9__ffxivclientstructs_ffxiv_client_system_string_utf8string {
  pub __storage: [u8; 936]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray9__ffxivclientstructs_ffxiv_client_system_string_utf8string {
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
pub struct FixedSizeArray9__ffxivclientstructs_ffxiv_client_ui_addonmirageprismprismsetconvert_mirageprismprismsetconvertatkvalues_itemslot
{
  pub __storage: [u8; 1008]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray9__ffxivclientstructs_ffxiv_client_ui_addonmirageprismprismsetconvert_mirageprismprismsetconvertatkvalues_itemslot {
    #[doc = "source-name: _element0"]
    pub const _ELEMENT0_OFFSET: usize = 0;
    #[doc = "source-name: _element0"]
    pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_mirage_prism_prism_set_convert_members::mirage_prism_prism_set_convert_atk_values_members::ItemSlot { core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast()) }
    #[doc = "source-name: _element0"]
    pub unsafe fn set__element0(&mut self, value: crate::native::client::ui::addon_mirage_prism_prism_set_convert_members::mirage_prism_prism_set_convert_atk_values_members::ItemSlot) { core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value); }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray9__ffxivclientstructs_ffxiv_client_ui_addontripletriad_tripletriadcard {
  pub __storage: [u8; 1512]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray9__ffxivclientstructs_ffxiv_client_ui_addontripletriad_tripletriadcard {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::client::ui::addon_triple_triad_members::TripleTriadCard {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::addon_triple_triad_members::TripleTriadCard
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray9__ffxivclientstructs_ffxiv_client_ui_agent_agentmirageprismprismsetconvert_agentdata_itemsetitem
{
  pub __storage: [u8; 324]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray9__ffxivclientstructs_ffxiv_client_ui_agent_agentmirageprismprismsetconvert_agentdata_itemsetitem {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::client::ui::agent::agent_mirage_prism_prism_set_convert_members::agent_data_members::ItemSetItem
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::client::ui::agent::agent_mirage_prism_prism_set_convert_members::agent_data_members::ItemSetItem
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray9__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_common_lua_table {
  pub __storage: [u8; 72]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray9__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_common_lua_table {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(&self) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_common_lua_table {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_common_lua_table
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray9__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentbutton
{
  pub __storage: [u8; 72]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray9__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentbutton {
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
pub struct FixedSizeArray9__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton
{
  pub __storage: [u8; 72]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl
  FixedSizeArray9__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkcomponentradiobutton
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
pub struct FixedSizeArray9__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkimagenode {
  pub __storage: [u8; 72]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray9__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkimagenode {
  #[doc = "source-name: _element0"]
  pub const _ELEMENT0_OFFSET: usize = 0;
  #[doc = "source-name: _element0"]
  pub unsafe fn _element0(
    &self
  ) -> crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkimagenode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ELEMENT0_OFFSET).cast())
  }
  #[doc = "source-name: _element0"]
  pub unsafe fn set__element0(
    &mut self,
    value: crate::native::interop::Pointer__ffxivclientstructs_ffxiv_component_gui_atkimagenode
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ELEMENT0_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct FixedSizeArray9__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkresnode {
  pub __storage: [u8; 72]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FixedSizeArray9__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_gui_atkresnode {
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
#[repr(C, packed(1))]
pub struct FixedSizeArray9__int {
  #[doc = "source-name: _element0"]
  pub _element0: i32,
  pub __tail: [u8; 32]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray9__interopgenerator_runtime_cstringpointer {
  #[doc = "source-name: _element0"]
  pub _element0: *const core::ffi::c_char,
  pub __tail: [u8; 64]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct FixedSizeArray9__uint {
  #[doc = "source-name: _element0"]
  pub _element0: u32,
  pub __tail: [u8; 32]
}
