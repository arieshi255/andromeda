// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentInspect {
  pub __storage: [u8; 2368]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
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
impl AgentInspect {
  #[doc = "source-name: CharaView"]
  pub const CHARA_VIEW_OFFSET: usize = 1576;
  #[doc = "source-name: CharaView"]
  pub unsafe fn chara_view(&self) -> crate::native::client::ui::agent::agent_inspect_members::InspectCharaView {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARA_VIEW_OFFSET).cast())
  }
  #[doc = "source-name: CharaView"]
  pub unsafe fn set_chara_view(
    &mut self,
    value: crate::native::client::ui::agent::agent_inspect_members::InspectCharaView
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHARA_VIEW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: CurrentEntityId"]
  pub const CURRENT_ENTITY_ID_OFFSET: usize = 52;
  #[doc = "source-name: CurrentEntityId"]
  pub unsafe fn current_entity_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: CurrentEntityId"]
  pub unsafe fn set_current_entity_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_ENTITY_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: FetchCharacterDataStatus"]
  pub const FETCH_CHARACTER_DATA_STATUS_OFFSET: usize = 1544;
  #[doc = "source-name: FetchCharacterDataStatus"]
  pub unsafe fn fetch_character_data_status(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FETCH_CHARACTER_DATA_STATUS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FetchCharacterDataStatus"]
  pub unsafe fn set_fetch_character_data_status(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FETCH_CHARACTER_DATA_STATUS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: FetchFreeCompanyStatus"]
  pub const FETCH_FREE_COMPANY_STATUS_OFFSET: usize = 1552;
  #[doc = "source-name: FetchFreeCompanyStatus"]
  pub unsafe fn fetch_free_company_status(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FETCH_FREE_COMPANY_STATUS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FetchFreeCompanyStatus"]
  pub unsafe fn set_fetch_free_company_status(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FETCH_FREE_COMPANY_STATUS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: FetchSearchCommentStatus"]
  pub const FETCH_SEARCH_COMMENT_STATUS_OFFSET: usize = 1548;
  #[doc = "source-name: FetchSearchCommentStatus"]
  pub unsafe fn fetch_search_comment_status(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::FETCH_SEARCH_COMMENT_STATUS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: FetchSearchCommentStatus"]
  pub unsafe fn set_fetch_search_comment_status(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FETCH_SEARCH_COMMENT_STATUS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: FreeCompany"]
  pub const FREE_COMPANY_OFFSET: usize = 1416;
  #[doc = "source-name: FreeCompany"]
  pub unsafe fn free_company(&self) -> crate::native::client::ui::agent::agent_inspect_members::FreeCompanyData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FREE_COMPANY_OFFSET).cast())
  }
  #[doc = "source-name: FreeCompany"]
  pub unsafe fn set_free_company(
    &mut self,
    value: crate::native::client::ui::agent::agent_inspect_members::FreeCompanyData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FREE_COMPANY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: InfoProxyDetail"]
  pub const INFO_PROXY_DETAIL_OFFSET: usize = 1560;
  #[doc = "source-name: InfoProxyDetail"]
  pub unsafe fn info_proxy_detail(&self) -> *mut crate::native::client::ui::info::InfoProxyDetail {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INFO_PROXY_DETAIL_OFFSET).cast())
  }
  #[doc = "source-name: InfoProxyDetail"]
  pub unsafe fn set_info_proxy_detail(&mut self, value: *mut crate::native::client::ui::info::InfoProxyDetail) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INFO_PROXY_DETAIL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: InfoProxyFreeCompany"]
  pub const INFO_PROXY_FREE_COMPANY_OFFSET: usize = 1568;
  #[doc = "source-name: InfoProxyFreeCompany"]
  pub unsafe fn info_proxy_free_company(&self) -> *mut crate::native::client::ui::info::InfoProxyFreeCompany {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INFO_PROXY_FREE_COMPANY_OFFSET).cast())
  }
  #[doc = "source-name: InfoProxyFreeCompany"]
  pub unsafe fn set_info_proxy_free_company(
    &mut self,
    value: *mut crate::native::client::ui::info::InfoProxyFreeCompany
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_FREE_COMPANY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: IsBuddyInspect"]
  pub const IS_BUDDY_INSPECT_OFFSET: usize = 1409;
  #[doc = "source-name: IsBuddyInspect"]
  pub unsafe fn is_buddy_inspect(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_BUDDY_INSPECT_OFFSET).cast())
  }
  #[doc = "source-name: IsBuddyInspect"]
  pub unsafe fn set_is_buddy_inspect(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_BUDDY_INSPECT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: OnlineId"]
  pub const ONLINE_ID_OFFSET: usize = 264;
  #[doc = "source-name: OnlineId"]
  pub unsafe fn online_id(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ONLINE_ID_OFFSET).cast())
  }
  #[doc = "source-name: OnlineId"]
  pub unsafe fn set_online_id(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ONLINE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: RequestEntityId"]
  pub const REQUEST_ENTITY_ID_OFFSET: usize = 40;
  #[doc = "source-name: RequestEntityId"]
  pub unsafe fn request_entity_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUEST_ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: RequestEntityId"]
  pub unsafe fn set_request_entity_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REQUEST_ENTITY_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: RequestFreeCompanyEntityId"]
  pub const REQUEST_FREE_COMPANY_ENTITY_ID_OFFSET: usize = 48;
  #[doc = "source-name: RequestFreeCompanyEntityId"]
  pub unsafe fn request_free_company_entity_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::REQUEST_FREE_COMPANY_ENTITY_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RequestFreeCompanyEntityId"]
  pub unsafe fn set_request_free_company_entity_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REQUEST_FREE_COMPANY_ENTITY_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: RequestSearchCommentEntityId"]
  pub const REQUEST_SEARCH_COMMENT_ENTITY_ID_OFFSET: usize = 44;
  #[doc = "source-name: RequestSearchCommentEntityId"]
  pub unsafe fn request_search_comment_entity_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::REQUEST_SEARCH_COMMENT_ENTITY_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RequestSearchCommentEntityId"]
  pub unsafe fn set_request_search_comment_entity_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REQUEST_SEARCH_COMMENT_ENTITY_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: SearchComment"]
  pub const SEARCH_COMMENT_OFFSET: usize = 56;
  #[doc = "source-name: SearchComment"]
  pub unsafe fn search_comment(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEARCH_COMMENT_OFFSET).cast())
  }
  #[doc = "source-name: SearchComment"]
  pub unsafe fn set_search_comment(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SEARCH_COMMENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: SelectedItemSlot"]
  pub const SELECTED_ITEM_SLOT_OFFSET: usize = 1412;
  #[doc = "source-name: SelectedItemSlot"]
  pub unsafe fn selected_item_slot(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_ITEM_SLOT_OFFSET).cast())
  }
  #[doc = "source-name: SelectedItemSlot"]
  pub unsafe fn set_selected_item_slot(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_ITEM_SLOT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_inspect_members::AgentInspectVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_inspect_members::AgentInspectVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: _chocoboBarding"]
  pub const _CHOCOBO_BARDING_OFFSET: usize = 368;
  #[doc = "source-name: _chocoboBarding"]
  pub unsafe fn _chocobo_barding(&self) -> [crate::native::client::system::string::Utf8String; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CHOCOBO_BARDING_OFFSET).cast())
  }
  #[doc = "source-name: _chocoboBarding"]
  pub unsafe fn set__chocobo_barding(&mut self, value: [crate::native::client::system::string::Utf8String; 3]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CHOCOBO_BARDING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: _glamourItems"]
  pub const _GLAMOUR_ITEMS_OFFSET: usize = 1044;
  #[doc = "source-name: _glamourItems"]
  pub unsafe fn _glamour_items(&self) -> [crate::native::client::ui::agent::agent_inspect_members::ItemData; 13] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_GLAMOUR_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _glamourItems"]
  pub unsafe fn set__glamour_items(
    &mut self,
    value: [crate::native::client::ui::agent::agent_inspect_members::ItemData; 13]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_GLAMOUR_ITEMS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 680;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(&self) -> [crate::native::client::ui::agent::agent_inspect_members::ItemData; 13] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(&mut self, value: [crate::native::client::ui::agent::agent_inspect_members::ItemData; 13]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentInspect {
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
impl AgentInspect {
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
impl AgentInspect {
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
impl AgentInspect {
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
impl AgentInspect {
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
impl crate::native::client::ui::agent::AgentInspect {
  /// source-name: ExamineCharacter
  /// Generated native callable for ExamineCharacter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn examine_character_cf1ecaa01c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    entity_id: u32,
    is_chocobo: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cf1ecaa01c47>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, entity_id, is_chocobo) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentInspect {
  /// source-name: ReceiveSearchComment
  /// Generated native callable for ReceiveSearchComment.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn receive_search_comment_2fdee5b383<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    entity_id: u32,
    search_comment: *mut u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2fdee5b38352>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, *mut u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, entity_id, search_comment) });
    }
  }
}