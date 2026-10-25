// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentGoldSaucer {
  pub __storage: [u8; 528]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGoldSaucer {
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
impl AgentGoldSaucer {
  #[doc = "source-name: CardListFilterMode"]
  pub const CARD_LIST_FILTER_MODE_OFFSET: usize = 268;
  #[doc = "source-name: CardListFilterMode"]
  pub unsafe fn card_list_filter_mode(&self) -> crate::native::client::ui::agent::CardListFilterMode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CARD_LIST_FILTER_MODE_OFFSET).cast())
  }
  #[doc = "source-name: CardListFilterMode"]
  pub unsafe fn set_card_list_filter_mode(&mut self, value: crate::native::client::ui::agent::CardListFilterMode) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CARD_LIST_FILTER_MODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGoldSaucer {
  #[doc = "source-name: ChocoboSeletedTab"]
  pub const CHOCOBO_SELETED_TAB_OFFSET: usize = 92;
  #[doc = "source-name: ChocoboSeletedTab"]
  pub unsafe fn chocobo_seleted_tab(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHOCOBO_SELETED_TAB_OFFSET).cast())
  }
  #[doc = "source-name: ChocoboSeletedTab"]
  pub unsafe fn set_chocobo_seleted_tab(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHOCOBO_SELETED_TAB_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGoldSaucer {
  #[doc = "source-name: EditDeckIndex"]
  pub const EDIT_DECK_INDEX_OFFSET: usize = 252;
  #[doc = "source-name: EditDeckIndex"]
  pub unsafe fn edit_deck_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EDIT_DECK_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: EditDeckIndex"]
  pub unsafe fn set_edit_deck_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EDIT_DECK_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGoldSaucer {
  #[doc = "source-name: EditDeckSelectedCardIndex"]
  pub const EDIT_DECK_SELECTED_CARD_INDEX_OFFSET: usize = 264;
  #[doc = "source-name: EditDeckSelectedCardIndex"]
  pub unsafe fn edit_deck_selected_card_index(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::EDIT_DECK_SELECTED_CARD_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: EditDeckSelectedCardIndex"]
  pub unsafe fn set_edit_deck_selected_card_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EDIT_DECK_SELECTED_CARD_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGoldSaucer {
  #[doc = "source-name: EditDeckSelectedPage"]
  pub const EDIT_DECK_SELECTED_PAGE_OFFSET: usize = 256;
  #[doc = "source-name: EditDeckSelectedPage"]
  pub unsafe fn edit_deck_selected_page(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EDIT_DECK_SELECTED_PAGE_OFFSET).cast())
  }
  #[doc = "source-name: EditDeckSelectedPage"]
  pub unsafe fn set_edit_deck_selected_page(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EDIT_DECK_SELECTED_PAGE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGoldSaucer {
  #[doc = "source-name: FilterDeckCardRarity"]
  pub const FILTER_DECK_CARD_RARITY_OFFSET: usize = 288;
  #[doc = "source-name: FilterDeckCardRarity"]
  pub unsafe fn filter_deck_card_rarity(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FILTER_DECK_CARD_RARITY_OFFSET).cast())
  }
  #[doc = "source-name: FilterDeckCardRarity"]
  pub unsafe fn set_filter_deck_card_rarity(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FILTER_DECK_CARD_RARITY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGoldSaucer {
  #[doc = "source-name: FilterDeckCardType"]
  pub const FILTER_DECK_CARD_TYPE_OFFSET: usize = 289;
  #[doc = "source-name: FilterDeckCardType"]
  pub unsafe fn filter_deck_card_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FILTER_DECK_CARD_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: FilterDeckCardType"]
  pub unsafe fn set_filter_deck_card_type(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FILTER_DECK_CARD_TYPE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGoldSaucer {
  #[doc = "source-name: FilterDeckSides"]
  pub const FILTER_DECK_SIDES_OFFSET: usize = 290;
  #[doc = "source-name: FilterDeckSides"]
  pub unsafe fn filter_deck_sides(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FILTER_DECK_SIDES_OFFSET).cast())
  }
  #[doc = "source-name: FilterDeckSides"]
  pub unsafe fn set_filter_deck_sides(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FILTER_DECK_SIDES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGoldSaucer {
  #[doc = "source-name: FilterDeckSorting"]
  pub const FILTER_DECK_SORTING_OFFSET: usize = 292;
  #[doc = "source-name: FilterDeckSorting"]
  pub unsafe fn filter_deck_sorting(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FILTER_DECK_SORTING_OFFSET).cast())
  }
  #[doc = "source-name: FilterDeckSorting"]
  pub unsafe fn set_filter_deck_sorting(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FILTER_DECK_SORTING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGoldSaucer {
  #[doc = "source-name: GoldSaucerSelectedTab"]
  pub const GOLD_SAUCER_SELECTED_TAB_OFFSET: usize = 90;
  #[doc = "source-name: GoldSaucerSelectedTab"]
  pub unsafe fn gold_saucer_selected_tab(&self) -> i16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::GOLD_SAUCER_SELECTED_TAB_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: GoldSaucerSelectedTab"]
  pub unsafe fn set_gold_saucer_selected_tab(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GOLD_SAUCER_SELECTED_TAB_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGoldSaucer {
  #[doc = "source-name: RacingChocoboNameResolver"]
  pub const RACING_CHOCOBO_NAME_RESOLVER_OFFSET: usize = 320;
  #[doc = "source-name: RacingChocoboNameResolver"]
  pub unsafe fn racing_chocobo_name_resolver(&self) -> crate::native::client::game::event::RacingChocoboNameResolver {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RACING_CHOCOBO_NAME_RESOLVER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RacingChocoboNameResolver"]
  pub unsafe fn set_racing_chocobo_name_resolver(
    &mut self,
    value: crate::native::client::game::event::RacingChocoboNameResolver
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RACING_CHOCOBO_NAME_RESOLVER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGoldSaucer {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_gold_saucer_members::AgentGoldSaucerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_gold_saucer_members::AgentGoldSaucerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentGoldSaucer {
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
impl AgentGoldSaucer {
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
impl AgentGoldSaucer {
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
impl AgentGoldSaucer {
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
impl AgentGoldSaucer {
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
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CardListFilterMode(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CardListFilterMode {
  #[doc = "source-name: All"]
  pub const ALL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CardListFilterMode {
  #[doc = "source-name: MissingOnly"]
  pub const MISSING_ONLY: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CardListFilterMode {
  #[doc = "source-name: OwnedOnly"]
  pub const OWNED_ONLY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CardListFilterMode {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentGoldSaucer {
  /// source-name: RefreshDeckEdit
  /// Generated native callable for RefreshDeckEdit.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn refresh_deck_edit_1c1d0be053<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1c1d0be0532c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}