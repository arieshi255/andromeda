// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentXBMMonsterNotebook {
  pub __storage: [u8; 296]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: ActivePetAddonId"]
  pub const ACTIVE_PET_ADDON_ID_OFFSET: usize = 100;
  #[doc = "source-name: ActivePetAddonId"]
  pub unsafe fn active_pet_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_PET_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: ActivePetAddonId"]
  pub unsafe fn set_active_pet_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTIVE_PET_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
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
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: AttackTypeFilter"]
  pub const ATTACK_TYPE_FILTER_OFFSET: usize = 284;
  #[doc = "source-name: AttackTypeFilter"]
  pub unsafe fn attack_type_filter(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTACK_TYPE_FILTER_OFFSET).cast())
  }
  #[doc = "source-name: AttackTypeFilter"]
  pub unsafe fn set_attack_type_filter(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATTACK_TYPE_FILTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: ClassificationFilter"]
  pub const CLASSIFICATION_FILTER_OFFSET: usize = 280;
  #[doc = "source-name: ClassificationFilter"]
  pub unsafe fn classification_filter(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASSIFICATION_FILTER_OFFSET).cast())
  }
  #[doc = "source-name: ClassificationFilter"]
  pub unsafe fn set_classification_filter(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CLASSIFICATION_FILTER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: ContentId"]
  pub const CONTENT_ID_OFFSET: usize = 168;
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
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: ContextPetId"]
  pub const CONTEXT_PET_ID_OFFSET: usize = 164;
  #[doc = "source-name: ContextPetId"]
  pub unsafe fn context_pet_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_PET_ID_OFFSET).cast())
  }
  #[doc = "source-name: ContextPetId"]
  pub unsafe fn set_context_pet_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_PET_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: Entries"]
  pub const ENTRIES_OFFSET: usize = 128;
  #[doc = "source-name: Entries"]
  pub unsafe fn entries(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentxbmmonsternotebook_notebookentry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: Entries"]
  pub unsafe fn set_entries(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_agentxbmmonsternotebook_notebookentry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENTRIES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: FilterAddonId"]
  pub const FILTER_ADDON_ID_OFFSET: usize = 104;
  #[doc = "source-name: FilterAddonId"]
  pub unsafe fn filter_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FILTER_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: FilterAddonId"]
  pub unsafe fn set_filter_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FILTER_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: HoveredPetId"]
  pub const HOVERED_PET_ID_OFFSET: usize = 156;
  #[doc = "source-name: HoveredPetId"]
  pub unsafe fn hovered_pet_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOVERED_PET_ID_OFFSET).cast())
  }
  #[doc = "source-name: HoveredPetId"]
  pub unsafe fn set_hovered_pet_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HOVERED_PET_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: IsNewPetListReceived"]
  pub const IS_NEW_PET_LIST_RECEIVED_OFFSET: usize = 92;
  #[doc = "source-name: IsNewPetListReceived"]
  pub unsafe fn is_new_pet_list_received(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_NEW_PET_LIST_RECEIVED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsNewPetListReceived"]
  pub unsafe fn set_is_new_pet_list_received(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_NEW_PET_LIST_RECEIVED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: PageIndex"]
  pub const PAGE_INDEX_OFFSET: usize = 152;
  #[doc = "source-name: PageIndex"]
  pub unsafe fn page_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PAGE_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: PageIndex"]
  pub unsafe fn set_page_index(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PAGE_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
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
impl AgentXBMMonsterNotebook {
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
impl AgentXBMMonsterNotebook {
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
impl AgentXBMMonsterNotebook {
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
impl AgentXBMMonsterNotebook {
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
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: RequestNotebookDetailRebuild"]
  pub const REQUEST_NOTEBOOK_DETAIL_REBUILD_OFFSET: usize = 95;
  #[doc = "source-name: RequestNotebookDetailRebuild"]
  pub unsafe fn request_notebook_detail_rebuild(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::REQUEST_NOTEBOOK_DETAIL_REBUILD_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RequestNotebookDetailRebuild"]
  pub unsafe fn set_request_notebook_detail_rebuild(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REQUEST_NOTEBOOK_DETAIL_REBUILD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: RequestNotebookRebuild"]
  pub const REQUEST_NOTEBOOK_REBUILD_OFFSET: usize = 94;
  #[doc = "source-name: RequestNotebookRebuild"]
  pub unsafe fn request_notebook_rebuild(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::REQUEST_NOTEBOOK_REBUILD_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RequestNotebookRebuild"]
  pub unsafe fn set_request_notebook_rebuild(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REQUEST_NOTEBOOK_REBUILD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: RequestPetListRebuild"]
  pub const REQUEST_PET_LIST_REBUILD_OFFSET: usize = 93;
  #[doc = "source-name: RequestPetListRebuild"]
  pub unsafe fn request_pet_list_rebuild(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::REQUEST_PET_LIST_REBUILD_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RequestPetListRebuild"]
  pub unsafe fn set_request_pet_list_rebuild(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REQUEST_PET_LIST_REBUILD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: SearchText"]
  pub const SEARCH_TEXT_OFFSET: usize = 176;
  #[doc = "source-name: SearchText"]
  pub unsafe fn search_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEARCH_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: SearchText"]
  pub unsafe fn set_search_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SEARCH_TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: SelectedPetId"]
  pub const SELECTED_PET_ID_OFFSET: usize = 160;
  #[doc = "source-name: SelectedPetId"]
  pub unsafe fn selected_pet_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_PET_ID_OFFSET).cast())
  }
  #[doc = "source-name: SelectedPetId"]
  pub unsafe fn set_selected_pet_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_PET_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: SortType"]
  pub const SORT_TYPE_OFFSET: usize = 292;
  #[doc = "source-name: SortType"]
  pub unsafe fn sort_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SORT_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: SortType"]
  pub unsafe fn set_sort_type(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SORT_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: Source"]
  pub const SOURCE_OFFSET: usize = 88;
  #[doc = "source-name: Source"]
  pub unsafe fn source(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOURCE_OFFSET).cast())
  }
  #[doc = "source-name: Source"]
  pub unsafe fn set_source(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SOURCE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: StatusFilter"]
  pub const STATUS_FILTER_OFFSET: usize = 288;
  #[doc = "source-name: StatusFilter"]
  pub unsafe fn status_filter(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATUS_FILTER_OFFSET).cast())
  }
  #[doc = "source-name: StatusFilter"]
  pub unsafe fn set_status_filter(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::STATUS_FILTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: Unk125"]
  pub const UNK125_OFFSET: usize = 293;
  #[doc = "source-name: Unk125"]
  pub unsafe fn unk125(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK125_OFFSET).cast())
  }
  #[doc = "source-name: Unk125"]
  pub unsafe fn set_unk125(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK125_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: Unk126"]
  pub const UNK126_OFFSET: usize = 294;
  #[doc = "source-name: Unk126"]
  pub unsafe fn unk126(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK126_OFFSET).cast())
  }
  #[doc = "source-name: Unk126"]
  pub unsafe fn set_unk126(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK126_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: UsesContentPetData"]
  pub const USES_CONTENT_PET_DATA_OFFSET: usize = 172;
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
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_xbm_monster_notebook_members::AgentXBMMonsterNotebookVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: _mirageUnlockedPets"]
  pub const _MIRAGE_UNLOCKED_PETS_OFFSET: usize = 119;
  #[doc = "source-name: _mirageUnlockedPets"]
  pub unsafe fn _mirage_unlocked_pets(&self) -> [u8; 7] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MIRAGE_UNLOCKED_PETS_OFFSET).cast())
  }
  #[doc = "source-name: _mirageUnlockedPets"]
  pub unsafe fn set__mirage_unlocked_pets(&mut self, value: [u8; 7]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_MIRAGE_UNLOCKED_PETS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
  #[doc = "source-name: _unlockedPets"]
  pub const _UNLOCKED_PETS_OFFSET: usize = 112;
  #[doc = "source-name: _unlockedPets"]
  pub unsafe fn _unlocked_pets(&self) -> [u8; 7] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNLOCKED_PETS_OFFSET).cast())
  }
  #[doc = "source-name: _unlockedPets"]
  pub unsafe fn set__unlocked_pets(&mut self, value: [u8; 7]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_UNLOCKED_PETS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentXBMMonsterNotebook {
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
impl AgentXBMMonsterNotebook {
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
impl AgentXBMMonsterNotebook {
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
impl AgentXBMMonsterNotebook {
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
impl AgentXBMMonsterNotebook {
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
impl crate::native::client::ui::agent::AgentXBMMonsterNotebook {
  /// source-name: HandlePetListPacket
  /// Generated native callable for HandlePetListPacket.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_pet_list_packet_9bd3e20bbb<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    packet: isize
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_9bd3e20bbb16>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, isize) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, packet) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentXBMMonsterNotebook {
  /// source-name: IsPetMirageUnlocked
  /// Generated native callable for IsPetMirageUnlocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_pet_mirage_unlocked_ac6d509ce9<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ac6d509ce981>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, pet_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentXBMMonsterNotebook {
  /// source-name: IsPetUnlocked
  /// Generated native callable for IsPetUnlocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_pet_unlocked_98f647298e<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_98f647298ee0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, pet_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentXBMMonsterNotebook {
  /// source-name: OpenAddon
  /// Generated native callable for OpenAddon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_addon_fca734921c<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fca734921cb6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, source) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentXBMMonsterNotebook {
  /// source-name: RebuildPetList
  /// Generated native callable for RebuildPetList.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn rebuild_pet_list_b55cae8ceb<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b55cae8ceb79>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentXBMMonsterNotebook {
  /// source-name: ToggleActivePetAddon
  /// Generated native callable for ToggleActivePetAddon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn toggle_active_pet_addon_4fe644dcdb<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4fe644dcdb31>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}