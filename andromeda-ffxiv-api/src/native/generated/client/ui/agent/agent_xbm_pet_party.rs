// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentXBMPetParty {
  pub __storage: [u8; 344]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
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
impl AgentXBMPetParty {
  #[doc = "source-name: BuyFeedSoundEffect"]
  pub const BUY_FEED_SOUND_EFFECT_OFFSET: usize = 328;
  #[doc = "source-name: BuyFeedSoundEffect"]
  pub unsafe fn buy_feed_sound_effect(
    &self
  ) -> *mut crate::native::client::system::resource::handle::SoundResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BUY_FEED_SOUND_EFFECT_OFFSET).cast())
  }
  #[doc = "source-name: BuyFeedSoundEffect"]
  pub unsafe fn set_buy_feed_sound_effect(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::SoundResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BUY_FEED_SOUND_EFFECT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: CandidatePets"]
  pub const CANDIDATE_PETS_OFFSET: usize = 168;
  #[doc = "source-name: CandidatePets"]
  pub unsafe fn candidate_pets(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentxbmpetparty_partyentry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CANDIDATE_PETS_OFFSET).cast())
  }
  #[doc = "source-name: CandidatePets"]
  pub unsafe fn set_candidate_pets(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentxbmpetparty_partyentry
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CANDIDATE_PETS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: ContentId"]
  pub const CONTENT_ID_OFFSET: usize = 112;
  #[doc = "source-name: ContentId"]
  pub unsafe fn content_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: ContentId"]
  pub unsafe fn set_content_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONTENT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: Mode"]
  pub const MODE_OFFSET: usize = 100;
  #[doc = "source-name: Mode"]
  pub unsafe fn mode(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODE_OFFSET).cast())
  }
  #[doc = "source-name: Mode"]
  pub unsafe fn set_mode(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: PetListAddonId"]
  pub const PET_LIST_ADDON_ID_OFFSET: usize = 96;
  #[doc = "source-name: PetListAddonId"]
  pub unsafe fn pet_list_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PET_LIST_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: PetListAddonId"]
  pub unsafe fn set_pet_list_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PET_LIST_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: PetListSource"]
  pub const PET_LIST_SOURCE_OFFSET: usize = 340;
  #[doc = "source-name: PetListSource"]
  pub unsafe fn pet_list_source(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PET_LIST_SOURCE_OFFSET).cast())
  }
  #[doc = "source-name: PetListSource"]
  pub unsafe fn set_pet_list_source(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PET_LIST_SOURCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: PetParamGrowLoadState"]
  pub const PET_PARAM_GROW_LOAD_STATE_OFFSET: usize = 56;
  #[doc = "source-name: PetParamGrowLoadState"]
  pub unsafe fn pet_param_grow_load_state(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::PET_PARAM_GROW_LOAD_STATE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: PetParamGrowLoadState"]
  pub unsafe fn set_pet_param_grow_load_state(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PET_PARAM_GROW_LOAD_STATE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: PetParamGrowRowId"]
  pub const PET_PARAM_GROW_ROW_ID_OFFSET: usize = 60;
  #[doc = "source-name: PetParamGrowRowId"]
  pub unsafe fn pet_param_grow_row_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PET_PARAM_GROW_ROW_ID_OFFSET).cast())
  }
  #[doc = "source-name: PetParamGrowRowId"]
  pub unsafe fn set_pet_param_grow_row_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PET_PARAM_GROW_ROW_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: PetParamGrowSheet"]
  pub const PET_PARAM_GROW_SHEET_OFFSET: usize = 40;
  #[doc = "source-name: PetParamGrowSheet"]
  pub unsafe fn pet_param_grow_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PET_PARAM_GROW_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: PetParamGrowSheet"]
  pub unsafe fn set_pet_param_grow_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PET_PARAM_GROW_SHEET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: PetParamGrowSheetWaiter"]
  pub const PET_PARAM_GROW_SHEET_WAITER_OFFSET: usize = 48;
  #[doc = "source-name: PetParamGrowSheetWaiter"]
  pub unsafe fn pet_param_grow_sheet_waiter(&self) -> *mut crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::PET_PARAM_GROW_SHEET_WAITER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: PetParamGrowSheetWaiter"]
  pub unsafe fn set_pet_param_grow_sheet_waiter(
    &mut self,
    value: *mut crate::native::common::component::excel::ExcelSheetWaiter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PET_PARAM_GROW_SHEET_WAITER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: PetParamGrowValues"]
  pub const PET_PARAM_GROW_VALUES_OFFSET: usize = 64;
  #[doc = "source-name: PetParamGrowValues"]
  pub unsafe fn pet_param_grow_values(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentxbmpetparty_paramgrowvalues {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PET_PARAM_GROW_VALUES_OFFSET).cast())
  }
  #[doc = "source-name: PetParamGrowValues"]
  pub unsafe fn set_pet_param_grow_values(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentxbmpetparty_paramgrowvalues
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PET_PARAM_GROW_VALUES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: RequestPetListRefresh"]
  pub const REQUEST_PET_LIST_REFRESH_OFFSET: usize = 90;
  #[doc = "source-name: RequestPetListRefresh"]
  pub unsafe fn request_pet_list_refresh(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::REQUEST_PET_LIST_REFRESH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RequestPetListRefresh"]
  pub unsafe fn set_request_pet_list_refresh(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REQUEST_PET_LIST_REFRESH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: RequestRefresh"]
  pub const REQUEST_REFRESH_OFFSET: usize = 88;
  #[doc = "source-name: RequestRefresh"]
  pub unsafe fn request_refresh(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUEST_REFRESH_OFFSET).cast())
  }
  #[doc = "source-name: RequestRefresh"]
  pub unsafe fn set_request_refresh(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REQUEST_REFRESH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: RequestSecondaryRefresh"]
  pub const REQUEST_SECONDARY_REFRESH_OFFSET: usize = 89;
  #[doc = "source-name: RequestSecondaryRefresh"]
  pub unsafe fn request_secondary_refresh(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::REQUEST_SECONDARY_REFRESH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RequestSecondaryRefresh"]
  pub unsafe fn set_request_secondary_refresh(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REQUEST_SECONDARY_REFRESH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: SelectedPetIds"]
  pub const SELECTED_PET_IDS_OFFSET: usize = 144;
  #[doc = "source-name: SelectedPetIds"]
  pub unsafe fn selected_pet_ids(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentxbmpetparty_partyentry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_PET_IDS_OFFSET).cast())
  }
  #[doc = "source-name: SelectedPetIds"]
  pub unsafe fn set_selected_pet_ids(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentxbmpetparty_partyentry
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_PET_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: SelectedPetIndex"]
  pub const SELECTED_PET_INDEX_OFFSET: usize = 320;
  #[doc = "source-name: SelectedPetIndex"]
  pub unsafe fn selected_pet_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_PET_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedPetIndex"]
  pub unsafe fn set_selected_pet_index(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_PET_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: SelectedPets"]
  pub const SELECTED_PETS_OFFSET: usize = 120;
  #[doc = "source-name: SelectedPets"]
  pub unsafe fn selected_pets(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentxbmpetparty_partyentry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_PETS_OFFSET).cast())
  }
  #[doc = "source-name: SelectedPets"]
  pub unsafe fn set_selected_pets(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentxbmpetparty_partyentry
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_PETS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: StatIndex"]
  pub const STAT_INDEX_OFFSET: usize = 110;
  #[doc = "source-name: StatIndex"]
  pub unsafe fn stat_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STAT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: StatIndex"]
  pub unsafe fn set_stat_index(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STAT_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: SubMode"]
  pub const SUB_MODE_OFFSET: usize = 104;
  #[doc = "source-name: SubMode"]
  pub unsafe fn sub_mode(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUB_MODE_OFFSET).cast())
  }
  #[doc = "source-name: SubMode"]
  pub unsafe fn set_sub_mode(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SUB_MODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: Unk138"]
  pub const UNK138_OFFSET: usize = 312;
  #[doc = "source-name: Unk138"]
  pub unsafe fn unk138(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK138_OFFSET).cast())
  }
  #[doc = "source-name: Unk138"]
  pub unsafe fn set_unk138(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK138_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: Unk13C"]
  pub const UNK13C_OFFSET: usize = 316;
  #[doc = "source-name: Unk13C"]
  pub unsafe fn unk13c(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK13C_OFFSET).cast())
  }
  #[doc = "source-name: Unk13C"]
  pub unsafe fn set_unk13c(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK13C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: Unk150"]
  pub const UNK150_OFFSET: usize = 336;
  #[doc = "source-name: Unk150"]
  pub unsafe fn unk150(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK150_OFFSET).cast())
  }
  #[doc = "source-name: Unk150"]
  pub unsafe fn set_unk150(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK150_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: Unk5C"]
  pub const UNK5C_OFFSET: usize = 92;
  #[doc = "source-name: Unk5C"]
  pub unsafe fn unk5c(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK5C_OFFSET).cast())
  }
  #[doc = "source-name: Unk5C"]
  pub unsafe fn set_unk5c(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK5C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: Unk6D"]
  pub const UNK6D_OFFSET: usize = 109;
  #[doc = "source-name: Unk6D"]
  pub unsafe fn unk6d(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK6D_OFFSET).cast())
  }
  #[doc = "source-name: Unk6D"]
  pub unsafe fn set_unk6d(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK6D_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: Unk74"]
  pub const UNK74_OFFSET: usize = 116;
  #[doc = "source-name: Unk74"]
  pub unsafe fn unk74(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK74_OFFSET).cast())
  }
  #[doc = "source-name: Unk74"]
  pub unsafe fn set_unk74(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK74_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: UsesContentPetData"]
  pub const USES_CONTENT_PET_DATA_OFFSET: usize = 108;
  #[doc = "source-name: UsesContentPetData"]
  pub unsafe fn uses_content_pet_data(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::USES_CONTENT_PET_DATA_OFFSET).cast())
  }
  #[doc = "source-name: UsesContentPetData"]
  pub unsafe fn set_uses_content_pet_data(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::USES_CONTENT_PET_DATA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_xbm_pet_party_members::AgentXBMPetPartyVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: _petCurrentHealth"]
  pub const _PET_CURRENT_HEALTH_OFFSET: usize = 192;
  #[doc = "source-name: _petCurrentHealth"]
  pub unsafe fn _pet_current_health(&self) -> [u32; 15] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PET_CURRENT_HEALTH_OFFSET).cast())
  }
  #[doc = "source-name: _petCurrentHealth"]
  pub unsafe fn set__pet_current_health(&mut self, value: [u32; 15]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PET_CURRENT_HEALTH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
  #[doc = "source-name: _petMaxHealth"]
  pub const _PET_MAX_HEALTH_OFFSET: usize = 252;
  #[doc = "source-name: _petMaxHealth"]
  pub unsafe fn _pet_max_health(&self) -> [u32; 15] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PET_MAX_HEALTH_OFFSET).cast())
  }
  #[doc = "source-name: _petMaxHealth"]
  pub unsafe fn set__pet_max_health(&mut self, value: [u32; 15]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PET_MAX_HEALTH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMPetParty {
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
impl AgentXBMPetParty {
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
impl AgentXBMPetParty {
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
impl AgentXBMPetParty {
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
impl AgentXBMPetParty {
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
impl crate::native::client::ui::agent::AgentXBMPetParty {
  /// source-name: ApplyPetSelection
  /// Generated native callable for ApplyPetSelection.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn apply_pet_selection_d9bacb44e9<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d9bacb44e94e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentXBMPetParty {
  /// source-name: ClosePetListAddon
  /// Generated native callable for ClosePetListAddon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn close_pet_list_addon_62961fc071<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_62961fc0715f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentXBMPetParty {
  /// source-name: ConfirmSelection
  /// Generated native callable for ConfirmSelection.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn confirm_selection_0a6045a9a3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    value: *mut crate::native::component::gui::AtkValue
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0a6045a9a362>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkValue
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, value) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentXBMPetParty {
  /// source-name: GetPetHealth
  /// Generated native callable for GetPetHealth.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_pet_health_84e3790be9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    pet_id: u32,
    index: u8
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_84e3790be9c4>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u8) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, pet_id, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentXBMPetParty {
  /// source-name: GetSyncedRank
  /// Generated native callable for GetSyncedRank.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_synced_rank_e8fcb5192c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    pet_id: u32
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e8fcb5192ce2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, pet_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentXBMPetParty {
  /// source-name: GetTeamSize
  /// Generated native callable for GetTeamSize.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_team_size_fd90ca8afd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fd90ca8afd9c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentXBMPetParty {
  /// source-name: HasUnlockedPets
  /// Generated native callable for HasUnlockedPets.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn has_unlocked_pets_70cf4f6db1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_70cf4f6db166>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentXBMPetParty {
  /// source-name: IsPetAvailable
  /// Generated native callable for IsPetAvailable.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_pet_available_d66bbd7360<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    pet_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d66bbd736075>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, pet_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentXBMPetParty {
  /// source-name: IsPetOverSyncedRank
  /// Generated native callable for IsPetOverSyncedRank.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_pet_over_synced_rank_996ae0c628<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    pet_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_996ae0c62867>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, pet_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentXBMPetParty {
  /// source-name: OpenPetListAddon
  /// Generated native callable for OpenPetListAddon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_pet_list_addon_d9d868dc12<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    source: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d9d868dc1291>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, source) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentXBMPetParty {
  /// source-name: TogglePet
  /// Generated native callable for TogglePet.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn toggle_pet_d106031fd8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    pet_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d106031fd8a7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, pet_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentXBMPetParty {
  /// source-name: UpdatePetsHealth
  /// Generated native callable for UpdatePetsHealth.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_pets_health_5d9b710017<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5d9b71001704>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}