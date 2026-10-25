// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InfoProxyFreeCompany {
  pub __storage: [u8; 1768]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: ActiveListItemNum"]
  pub const ACTIVE_LIST_ITEM_NUM_OFFSET: usize = 312;
  #[doc = "source-name: ActiveListItemNum"]
  pub unsafe fn active_list_item_num(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_LIST_ITEM_NUM_OFFSET).cast())
  }
  #[doc = "source-name: ActiveListItemNum"]
  pub unsafe fn set_active_list_item_num(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ACTIVE_LIST_ITEM_NUM_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: Crest"]
  pub const CREST_OFFSET: usize = 112;
  #[doc = "source-name: Crest"]
  pub unsafe fn crest(&self) -> crate::native::client::ui::agent::CrestData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CREST_OFFSET).cast())
  }
  #[doc = "source-name: Crest"]
  pub unsafe fn set_crest(&mut self, value: crate::native::client::ui::agent::CrestData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CREST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: GrandCompany"]
  pub const GRAND_COMPANY_OFFSET: usize = 105;
  #[doc = "source-name: GrandCompany"]
  pub unsafe fn grand_company(&self) -> crate::native::client::ui::agent::GrandCompany {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRAND_COMPANY_OFFSET).cast())
  }
  #[doc = "source-name: GrandCompany"]
  pub unsafe fn set_grand_company(&mut self, value: crate::native::client::ui::agent::GrandCompany) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GRAND_COMPANY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: HomeWorldId"]
  pub const HOME_WORLD_ID_OFFSET: usize = 70;
  #[doc = "source-name: HomeWorldId"]
  pub unsafe fn home_world_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOME_WORLD_ID_OFFSET).cast())
  }
  #[doc = "source-name: HomeWorldId"]
  pub unsafe fn set_home_world_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HOME_WORLD_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: Id"]
  pub const ID_OFFSET: usize = 48;
  #[doc = "source-name: Id"]
  pub unsafe fn id(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ID_OFFSET).cast())
  }
  #[doc = "source-name: Id"]
  pub unsafe fn set_id(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: InfoProxyInterface"]
  pub const INFO_PROXY_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyInterface"]
  pub unsafe fn info_proxy_interface(&self) -> crate::native::client::ui::info::InfoProxyInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INFO_PROXY_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: InfoProxyInterface"]
  pub unsafe fn set_info_proxy_interface(&mut self, value: crate::native::client::ui::info::InfoProxyInterface) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: InfoTabIndex"]
  pub const INFO_TAB_INDEX_OFFSET: usize = 318;
  #[doc = "source-name: InfoTabIndex"]
  pub unsafe fn info_tab_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INFO_TAB_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: InfoTabIndex"]
  pub unsafe fn set_info_tab_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INFO_TAB_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: MemberTabIndex"]
  pub const MEMBER_TAB_INDEX_OFFSET: usize = 313;
  #[doc = "source-name: MemberTabIndex"]
  pub unsafe fn member_tab_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MEMBER_TAB_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: MemberTabIndex"]
  pub unsafe fn set_member_tab_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MEMBER_TAB_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: OnlineMembers"]
  pub const ONLINE_MEMBERS_OFFSET: usize = 120;
  #[doc = "source-name: OnlineMembers"]
  pub unsafe fn online_members(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ONLINE_MEMBERS_OFFSET).cast())
  }
  #[doc = "source-name: OnlineMembers"]
  pub unsafe fn set_online_members(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ONLINE_MEMBERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: Rank"]
  pub const RANK_OFFSET: usize = 107;
  #[doc = "source-name: Rank"]
  pub unsafe fn rank(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RANK_OFFSET).cast())
  }
  #[doc = "source-name: Rank"]
  pub unsafe fn set_rank(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RANK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: TotalMembers"]
  pub const TOTAL_MEMBERS_OFFSET: usize = 122;
  #[doc = "source-name: TotalMembers"]
  pub unsafe fn total_members(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOTAL_MEMBERS_OFFSET).cast())
  }
  #[doc = "source-name: TotalMembers"]
  pub unsafe fn set_total_members(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TOTAL_MEMBERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: Unk20"]
  pub const UNK20_OFFSET: usize = 32;
  #[doc = "source-name: Unk20"]
  pub unsafe fn unk20(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK20_OFFSET).cast())
  }
  #[doc = "source-name: Unk20"]
  pub unsafe fn set_unk20(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK20_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: UnkD0"]
  pub const UNK_D0_OFFSET: usize = 208;
  #[doc = "source-name: UnkD0"]
  pub unsafe fn unk_d0(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_D0_OFFSET).cast())
  }
  #[doc = "source-name: UnkD0"]
  pub unsafe fn set_unk_d0(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_D0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::info::info_proxy_free_company_members::InfoProxyFreeCompanyVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::info::info_proxy_free_company_members::InfoProxyFreeCompanyVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: _master"]
  pub const _MASTER_OFFSET: usize = 147;
  #[doc = "source-name: _master"]
  pub unsafe fn _master(&self) -> [u8; 60] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MASTER_OFFSET).cast())
  }
  #[doc = "source-name: _master"]
  pub unsafe fn set__master(&mut self, value: [u8; 60]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MASTER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: _name"]
  pub const _NAME_OFFSET: usize = 124;
  #[doc = "source-name: _name"]
  pub unsafe fn _name(&self) -> [u8; 22] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_NAME_OFFSET).cast())
  }
  #[doc = "source-name: _name"]
  pub unsafe fn set__name(&mut self, value: [u8; 22]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: _ranks"]
  pub const _RANKS_OFFSET: usize = 376;
  #[doc = "source-name: _ranks"]
  pub unsafe fn _ranks(&self) -> [crate::native::client::ui::info::info_proxy_free_company_members::RankData; 14] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_RANKS_OFFSET).cast())
  }
  #[doc = "source-name: _ranks"]
  pub unsafe fn set__ranks(
    &mut self,
    value: [crate::native::client::ui::info::info_proxy_free_company_members::RankData; 14]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_RANKS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: InfoProxyInterface.EntryCount"]
  pub const BASE_INFO_PROXY_INTERFACE_ENTRY_COUNT_OFFSET: usize = 16;
  #[doc = "source-name: InfoProxyInterface.EntryCount"]
  pub unsafe fn base_info_proxy_interface_entry_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INTERFACE_ENTRY_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: InfoProxyInterface.UIModule"]
  pub const BASE_INFO_PROXY_INTERFACE_UI_MODULE_OFFSET: usize = 8;
  #[doc = "source-name: InfoProxyInterface.UIModule"]
  pub unsafe fn base_info_proxy_interface_ui_module_ptr(&self) -> *const *mut crate::native::client::ui::UIModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INTERFACE_UI_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompany {
  #[doc = "source-name: InfoProxyInterface.VirtualTable"]
  pub const BASE_INFO_PROXY_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyInterface.VirtualTable"]
  pub unsafe fn base_info_proxy_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::info::info_proxy_interface_members::InfoProxyInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyFreeCompany {
  /// source-name: RequestDataForCharacter
  /// Generated native callable for RequestDataForCharacter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn request_data_for_character_4e8d681ad9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    entity_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4e8d681ad991>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, entity_id) });
    }
  }
}