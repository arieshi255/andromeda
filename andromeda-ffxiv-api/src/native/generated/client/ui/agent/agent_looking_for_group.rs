// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentLookingForGroup {
  pub __storage: [u8; 14040]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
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
impl AgentLookingForGroup {
  #[doc = "source-name: AvgItemLv"]
  pub const AVG_ITEM_LV_OFFSET: usize = 5348;
  #[doc = "source-name: AvgItemLv"]
  pub unsafe fn avg_item_lv(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AVG_ITEM_LV_OFFSET).cast())
  }
  #[doc = "source-name: AvgItemLv"]
  pub unsafe fn set_avg_item_lv(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::AVG_ITEM_LV_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: AvgItemLvEnabled"]
  pub const AVG_ITEM_LV_ENABLED_OFFSET: usize = 5350;
  #[doc = "source-name: AvgItemLvEnabled"]
  pub unsafe fn avg_item_lv_enabled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AVG_ITEM_LV_ENABLED_OFFSET).cast())
  }
  #[doc = "source-name: AvgItemLvEnabled"]
  pub unsafe fn set_avg_item_lv_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AVG_ITEM_LV_ENABLED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: CategoryTab"]
  pub const CATEGORY_TAB_OFFSET: usize = 14011;
  #[doc = "source-name: CategoryTab"]
  pub unsafe fn category_tab(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CATEGORY_TAB_OFFSET).cast())
  }
  #[doc = "source-name: CategoryTab"]
  pub unsafe fn set_category_tab(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CATEGORY_TAB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: ContentRoulette"]
  pub const CONTENT_ROULETTE_OFFSET: usize = 56;
  #[doc = "source-name: ContentRoulette"]
  pub unsafe fn content_roulette(&self) -> crate::native::client::game::ui::ContentRoulette {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_ROULETTE_OFFSET).cast())
  }
  #[doc = "source-name: ContentRoulette"]
  pub unsafe fn set_content_roulette(&mut self, value: crate::native::client::game::ui::ContentRoulette) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTENT_ROULETTE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: ContentUI"]
  pub const CONTENT_UI_OFFSET: usize = 96;
  #[doc = "source-name: ContentUI"]
  pub unsafe fn content_ui(&self) -> crate::native::client::game::ui::instance_content_members::ContentUI {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_UI_OFFSET).cast())
  }
  #[doc = "source-name: ContentUI"]
  pub unsafe fn set_content_ui(&mut self, value: crate::native::client::game::ui::instance_content_members::ContentUI) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONTENT_UI_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: ExecNonMacroFunc"]
  pub const EXEC_NON_MACRO_FUNC_OFFSET: usize = 40;
  #[doc = "source-name: ExecNonMacroFunc"]
  pub unsafe fn exec_non_macro_func(&self) -> crate::native::component::text::text_checker_members::ExecNonMacroFunc {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXEC_NON_MACRO_FUNC_OFFSET).cast())
  }
  #[doc = "source-name: ExecNonMacroFunc"]
  pub unsafe fn set_exec_non_macro_func(
    &mut self,
    value: crate::native::component::text::text_checker_members::ExecNonMacroFunc
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXEC_NON_MACRO_FUNC_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: GroupTypeTab"]
  pub const GROUP_TYPE_TAB_OFFSET: usize = 14012;
  #[doc = "source-name: GroupTypeTab"]
  pub unsafe fn group_type_tab(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GROUP_TYPE_TAB_OFFSET).cast())
  }
  #[doc = "source-name: GroupTypeTab"]
  pub unsafe fn set_group_type_tab(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GROUP_TYPE_TAB_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: Groups"]
  pub const GROUPS_OFFSET: usize = 5048;
  #[doc = "source-name: Groups"]
  pub unsafe fn groups(&self) -> crate::native::client::ui::agent::agent_looking_for_group_members::GroupsSub {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GROUPS_OFFSET).cast())
  }
  #[doc = "source-name: Groups"]
  pub unsafe fn set_groups(
    &mut self,
    value: crate::native::client::ui::agent::agent_looking_for_group_members::GroupsSub
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GROUPS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: InfoProxyCrossRealm"]
  pub const INFO_PROXY_CROSS_REALM_OFFSET: usize = 224;
  #[doc = "source-name: InfoProxyCrossRealm"]
  pub unsafe fn info_proxy_cross_realm(&self) -> *mut crate::native::client::ui::info::InfoProxyCrossRealm {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INFO_PROXY_CROSS_REALM_OFFSET).cast())
  }
  #[doc = "source-name: InfoProxyCrossRealm"]
  pub unsafe fn set_info_proxy_cross_realm(
    &mut self,
    value: *mut crate::native::client::ui::info::InfoProxyCrossRealm
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_CROSS_REALM_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: JoinConfirmAddonId"]
  pub const JOIN_CONFIRM_ADDON_ID_OFFSET: usize = 13880;
  #[doc = "source-name: JoinConfirmAddonId"]
  pub unsafe fn join_confirm_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOIN_CONFIRM_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: JoinConfirmAddonId"]
  pub unsafe fn set_join_confirm_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::JOIN_CONFIRM_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: LastComment"]
  pub const LAST_COMMENT_OFFSET: usize = 12672;
  #[doc = "source-name: LastComment"]
  pub unsafe fn last_comment(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAST_COMMENT_OFFSET).cast())
  }
  #[doc = "source-name: LastComment"]
  pub unsafe fn set_last_comment(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LAST_COMMENT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: LastLeader"]
  pub const LAST_LEADER_OFFSET: usize = 12568;
  #[doc = "source-name: LastLeader"]
  pub unsafe fn last_leader(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAST_LEADER_OFFSET).cast())
  }
  #[doc = "source-name: LastLeader"]
  pub unsafe fn set_last_leader(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LAST_LEADER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: LastViewedListing"]
  pub const LAST_VIEWED_LISTING_OFFSET: usize = 11424;
  #[doc = "source-name: LastViewedListing"]
  pub unsafe fn last_viewed_listing(
    &self
  ) -> crate::native::client::ui::agent::agent_looking_for_group_members::Detailed {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAST_VIEWED_LISTING_OFFSET).cast())
  }
  #[doc = "source-name: LastViewedListing"]
  pub unsafe fn set_last_viewed_listing(
    &mut self,
    value: crate::native::client::ui::agent::agent_looking_for_group_members::Detailed
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LAST_VIEWED_LISTING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: ListingAccountId"]
  pub const LISTING_ACCOUNT_ID_OFFSET: usize = 13864;
  #[doc = "source-name: ListingAccountId"]
  pub unsafe fn listing_account_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LISTING_ACCOUNT_ID_OFFSET).cast())
  }
  #[doc = "source-name: ListingAccountId"]
  pub unsafe fn set_listing_account_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LISTING_ACCOUNT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: ListingAccountIdUInt64"]
  pub const LISTING_ACCOUNT_ID_U_INT64_OFFSET: usize = 13864;
  #[doc = "source-name: ListingAccountIdUInt64"]
  pub unsafe fn listing_account_id_u_int64(&self) -> u64 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LISTING_ACCOUNT_ID_U_INT64_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ListingAccountIdUInt64"]
  pub unsafe fn set_listing_account_id_u_int64(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LISTING_ACCOUNT_ID_U_INT64_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: ListingContentId"]
  pub const LISTING_CONTENT_ID_OFFSET: usize = 13856;
  #[doc = "source-name: ListingContentId"]
  pub unsafe fn listing_content_id(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LISTING_CONTENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: ListingContentId"]
  pub unsafe fn set_listing_content_id(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LISTING_CONTENT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: Listings"]
  pub const LISTINGS_OFFSET: usize = 4248;
  #[doc = "source-name: Listings"]
  pub unsafe fn listings(&self) -> crate::native::client::ui::agent::agent_looking_for_group_members::ListingsSub {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LISTINGS_OFFSET).cast())
  }
  #[doc = "source-name: Listings"]
  pub unsafe fn set_listings(
    &mut self,
    value: crate::native::client::ui::agent::agent_looking_for_group_members::ListingsSub
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LISTINGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: NumberOfListingsDisplayed"]
  pub const NUMBER_OF_LISTINGS_DISPLAYED_OFFSET: usize = 14002;
  #[doc = "source-name: NumberOfListingsDisplayed"]
  pub unsafe fn number_of_listings_displayed(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::NUMBER_OF_LISTINGS_DISPLAYED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: NumberOfListingsDisplayed"]
  pub unsafe fn set_number_of_listings_displayed(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NUMBER_OF_LISTINGS_DISPLAYED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: OwnListingId"]
  pub const OWN_LISTING_ID_OFFSET: usize = 13808;
  #[doc = "source-name: OwnListingId"]
  pub unsafe fn own_listing_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWN_LISTING_ID_OFFSET).cast())
  }
  #[doc = "source-name: OwnListingId"]
  pub unsafe fn set_own_listing_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::OWN_LISTING_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: PartyContent"]
  pub const PARTY_CONTENT_OFFSET: usize = 72;
  #[doc = "source-name: PartyContent"]
  pub unsafe fn party_content(&self) -> crate::native::client::game::ui::PartyContent {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARTY_CONTENT_OFFSET).cast())
  }
  #[doc = "source-name: PartyContent"]
  pub unsafe fn set_party_content(&mut self, value: crate::native::client::game::ui::PartyContent) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PARTY_CONTENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: SearchAreaTab"]
  pub const SEARCH_AREA_TAB_OFFSET: usize = 14009;
  #[doc = "source-name: SearchAreaTab"]
  pub unsafe fn search_area_tab(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEARCH_AREA_TAB_OFFSET).cast())
  }
  #[doc = "source-name: SearchAreaTab"]
  pub unsafe fn set_search_area_tab(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SEARCH_AREA_TAB_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: StoredRecruitmentInfo"]
  pub const STORED_RECRUITMENT_INFO_OFFSET: usize = 10280;
  #[doc = "source-name: StoredRecruitmentInfo"]
  pub unsafe fn stored_recruitment_info(
    &self
  ) -> crate::native::client::ui::agent::agent_looking_for_group_members::RecruitmentSub {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STORED_RECRUITMENT_INFO_OFFSET).cast())
  }
  #[doc = "source-name: StoredRecruitmentInfo"]
  pub unsafe fn set_stored_recruitment_info(
    &mut self,
    value: crate::native::client::ui::agent::agent_looking_for_group_members::RecruitmentSub
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::STORED_RECRUITMENT_INFO_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: UnkString"]
  pub const UNK_STRING_OFFSET: usize = 12792;
  #[doc = "source-name: UnkString"]
  pub unsafe fn unk_string(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_STRING_OFFSET).cast())
  }
  #[doc = "source-name: UnkString"]
  pub unsafe fn set_unk_string(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_STRING_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_looking_for_group_members::AgentLookingForGroupVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_looking_for_group_members::AgentLookingForGroupVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
  #[doc = "source-name: _treasureMaps"]
  pub const _TREASURE_MAPS_OFFSET: usize = 5360;
  #[doc = "source-name: _treasureMaps"]
  pub unsafe fn _treasure_maps(
    &self
  ) -> [crate::native::client::ui::agent::agent_looking_for_group_members::TreasureMapDetail; 32] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TREASURE_MAPS_OFFSET).cast())
  }
  #[doc = "source-name: _treasureMaps"]
  pub unsafe fn set__treasure_maps(
    &mut self,
    value: [crate::native::client::ui::agent::agent_looking_for_group_members::TreasureMapDetail; 32]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TREASURE_MAPS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLookingForGroup {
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
impl AgentLookingForGroup {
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
impl AgentLookingForGroup {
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
impl AgentLookingForGroup {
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
impl AgentLookingForGroup {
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
impl AgentLookingForGroup {
  #[doc = "source-name: ExecNonMacroFunc.VirtualTable"]
  pub const BASE_EXEC_NON_MACRO_FUNC_VIRTUAL_TABLE_OFFSET: usize = 40;
  #[doc = "source-name: ExecNonMacroFunc.VirtualTable"]  pub unsafe fn base_exec_non_macro_func_virtual_table_ptr(&self) -> *const *mut crate::native::component::text::text_checker_members::exec_non_macro_func_members::ExecNonMacroFuncVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_EXEC_NON_MACRO_FUNC_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentLookingForGroup {
  /// source-name: OpenListing
  /// Generated native callable for OpenListing.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_listing_d8414450a4<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    listing_id: u64
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d8414450a43d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, listing_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentLookingForGroup {
  /// source-name: OpenListingByContentId
  /// Generated native callable for OpenListingByContentId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_listing_by_content_id_c93ef4d9bb<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    content_id: u64
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c93ef4d9bbef>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u64) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, content_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentLookingForGroup {
  /// source-name: PopulateListingData
  /// Generated native callable for PopulateListingData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn populate_listing_data_7f92bce7e3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    listing_data: *mut crate::native::client::ui::agent::agent_looking_for_group_members::Detailed
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7f92bce7e33a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::agent::agent_looking_for_group_members::Detailed
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, listing_data) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentLookingForGroup {
  /// source-name: PopulateRecruitmentCriteriaPopup
  /// Generated native callable for PopulateRecruitmentCriteriaPopup.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn populate_recruitment_criteria_popup_dfe3281d4b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    a2: u8,
    a3: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_dfe3281d4bcf>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, a2, a3) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentLookingForGroup {
  /// source-name: RequestCategoryListings
  /// Generated native callable for RequestCategoryListings.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn request_category_listings_ff52f5782d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    category: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ff52f5782d80>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, category) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentLookingForGroup {
  /// source-name: RequestListingsUpdate
  /// Generated native callable for RequestListingsUpdate.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn request_listings_update_dedfe4da3d<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_dedfe4da3d8b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}