// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentQuestJournal {
  pub __storage: [u8; 624]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentQuestJournal {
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
impl AgentQuestJournal {
  #[doc = "source-name: ContextMenuSelectedItemId"]
  pub const CONTEXT_MENU_SELECTED_ITEM_ID_OFFSET: usize = 208;
  #[doc = "source-name: ContextMenuSelectedItemId"]
  pub unsafe fn context_menu_selected_item_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTEXT_MENU_SELECTED_ITEM_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContextMenuSelectedItemId"]
  pub unsafe fn set_context_menu_selected_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEXT_MENU_SELECTED_ITEM_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentQuestJournal {
  #[doc = "source-name: IsDisplayingCompletedQuests"]
  pub const IS_DISPLAYING_COMPLETED_QUESTS_OFFSET: usize = 138;
  #[doc = "source-name: IsDisplayingCompletedQuests"]
  pub unsafe fn is_displaying_completed_quests(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::IS_DISPLAYING_COMPLETED_QUESTS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: IsDisplayingCompletedQuests"]
  pub unsafe fn set_is_displaying_completed_quests(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_DISPLAYING_COMPLETED_QUESTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentQuestJournal {
  #[doc = "source-name: LeveSheet"]
  pub const LEVE_SHEET_OFFSET: usize = 584;
  #[doc = "source-name: LeveSheet"]
  pub unsafe fn leve_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVE_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: LeveSheet"]
  pub unsafe fn set_leve_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEVE_SHEET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentQuestJournal {
  #[doc = "source-name: NumSelectableGenres"]
  pub const NUM_SELECTABLE_GENRES_OFFSET: usize = 146;
  #[doc = "source-name: NumSelectableGenres"]
  pub unsafe fn num_selectable_genres(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_SELECTABLE_GENRES_OFFSET).cast())
  }
  #[doc = "source-name: NumSelectableGenres"]
  pub unsafe fn set_num_selectable_genres(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NUM_SELECTABLE_GENRES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentQuestJournal {
  #[doc = "source-name: QuestSheet"]
  pub const QUEST_SHEET_OFFSET: usize = 568;
  #[doc = "source-name: QuestSheet"]
  pub unsafe fn quest_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUEST_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: QuestSheet"]
  pub unsafe fn set_quest_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUEST_SHEET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentQuestJournal {
  #[doc = "source-name: SearchFlag"]
  pub const SEARCH_FLAG_OFFSET: usize = 244;
  #[doc = "source-name: SearchFlag"]
  pub unsafe fn search_flag(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEARCH_FLAG_OFFSET).cast())
  }
  #[doc = "source-name: SearchFlag"]
  pub unsafe fn set_search_flag(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SEARCH_FLAG_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentQuestJournal {
  #[doc = "source-name: SearchTerm"]
  pub const SEARCH_TERM_OFFSET: usize = 248;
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
impl AgentQuestJournal {
  #[doc = "source-name: SearchTerm2"]
  pub const SEARCH_TERM2_OFFSET: usize = 384;
  #[doc = "source-name: SearchTerm2"]
  pub unsafe fn search_term2(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEARCH_TERM2_OFFSET).cast())
  }
  #[doc = "source-name: SearchTerm2"]
  pub unsafe fn set_search_term2(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SEARCH_TERM2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentQuestJournal {
  #[doc = "source-name: SelectedCompletedQuestId"]
  pub const SELECTED_COMPLETED_QUEST_ID_OFFSET: usize = 168;
  #[doc = "source-name: SelectedCompletedQuestId"]
  pub unsafe fn selected_completed_quest_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_COMPLETED_QUEST_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedCompletedQuestId"]
  pub unsafe fn set_selected_completed_quest_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_COMPLETED_QUEST_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentQuestJournal {
  #[doc = "source-name: SelectedGenreIndex"]
  pub const SELECTED_GENRE_INDEX_OFFSET: usize = 145;
  #[doc = "source-name: SelectedGenreIndex"]
  pub unsafe fn selected_genre_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_GENRE_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: SelectedGenreIndex"]
  pub unsafe fn set_selected_genre_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_GENRE_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentQuestJournal {
  #[doc = "source-name: SelectedQuestId"]
  pub const SELECTED_QUEST_ID_OFFSET: usize = 160;
  #[doc = "source-name: SelectedQuestId"]
  pub unsafe fn selected_quest_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_QUEST_ID_OFFSET).cast())
  }
  #[doc = "source-name: SelectedQuestId"]
  pub unsafe fn set_selected_quest_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_QUEST_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentQuestJournal {
  #[doc = "source-name: SelectedQuestType"]
  pub const SELECTED_QUEST_TYPE_OFFSET: usize = 164;
  #[doc = "source-name: SelectedQuestType"]
  pub unsafe fn selected_quest_type(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_QUEST_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: SelectedQuestType"]
  pub unsafe fn set_selected_quest_type(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_QUEST_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentQuestJournal {
  #[doc = "source-name: SelectedSection"]
  pub const SELECTED_SECTION_OFFSET: usize = 144;
  #[doc = "source-name: SelectedSection"]
  pub unsafe fn selected_section(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_SECTION_OFFSET).cast())
  }
  #[doc = "source-name: SelectedSection"]
  pub unsafe fn set_selected_section(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_SECTION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentQuestJournal {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_quest_journal_members::AgentQuestJournalVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_quest_journal_members::AgentQuestJournalVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentQuestJournal {
  #[doc = "source-name: _journalCategoryIds"]
  pub const _JOURNAL_CATEGORY_IDS_OFFSET: usize = 86;
  #[doc = "source-name: _journalCategoryIds"]
  pub unsafe fn _journal_category_ids(&self) -> [u8; 52] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_JOURNAL_CATEGORY_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _journalCategoryIds"]
  pub unsafe fn set__journal_category_ids(&mut self, value: [u8; 52]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_JOURNAL_CATEGORY_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentQuestJournal {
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
impl AgentQuestJournal {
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
impl AgentQuestJournal {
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
impl AgentQuestJournal {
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
impl AgentQuestJournal {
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
impl crate::native::client::ui::agent::AgentQuestJournal {
  /// source-name: OpenForQuest
  /// Generated native callable for OpenForQuest.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_for_quest_881bb4e412<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    quest_id: u32,
    type_: u32,
    a4: u16,
    keep_open: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_881bb4e412f6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32, u16, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, quest_id, type_, a4, keep_open) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentQuestJournal {
  /// source-name: ShowOnMap
  /// Generated native callable for ShowOnMap.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn show_on_map_cdfdddb2a7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    a2: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cdfdddb2a726>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, a2) });
    }
  }
}