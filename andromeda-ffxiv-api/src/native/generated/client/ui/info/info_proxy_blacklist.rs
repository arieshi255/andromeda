// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InfoProxyBlacklist {
  pub __storage: [u8; 6680]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyBlacklist {
  #[doc = "source-name: AccountIdMap"]
  pub const ACCOUNT_ID_MAP_OFFSET: usize = 6648;
  #[doc = "source-name: AccountIdMap"]
  pub unsafe fn account_id_map(&self) -> crate::native::std::StdMap__ulong__int {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACCOUNT_ID_MAP_OFFSET).cast())
  }
  #[doc = "source-name: AccountIdMap"]
  pub unsafe fn set_account_id_map(&mut self, value: crate::native::std::StdMap__ulong__int) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACCOUNT_ID_MAP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyBlacklist {
  #[doc = "source-name: BlockedCharactersCount"]
  pub const BLOCKED_CHARACTERS_COUNT_OFFSET: usize = 6640;
  #[doc = "source-name: BlockedCharactersCount"]
  pub unsafe fn blocked_characters_count(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::BLOCKED_CHARACTERS_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: BlockedCharactersCount"]
  pub unsafe fn set_blocked_characters_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BLOCKED_CHARACTERS_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyBlacklist {
  #[doc = "source-name: ContentIdMap"]
  pub const CONTENT_ID_MAP_OFFSET: usize = 6664;
  #[doc = "source-name: ContentIdMap"]
  pub unsafe fn content_id_map(&self) -> crate::native::std::StdMap__ulong__int {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_ID_MAP_OFFSET).cast())
  }
  #[doc = "source-name: ContentIdMap"]
  pub unsafe fn set_content_id_map(&mut self, value: crate::native::std::StdMap__ulong__int) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTENT_ID_MAP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyBlacklist {
  #[doc = "source-name: InfoProxyPageInterface"]
  pub const INFO_PROXY_PAGE_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyPageInterface"]
  pub unsafe fn info_proxy_page_interface(&self) -> crate::native::client::ui::info::InfoProxyPageInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INFO_PROXY_PAGE_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InfoProxyPageInterface"]
  pub unsafe fn set_info_proxy_page_interface(
    &mut self,
    value: crate::native::client::ui::info::InfoProxyPageInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_PAGE_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyBlacklist {
  #[doc = "source-name: LastBlockedNameChat"]
  pub const LAST_BLOCKED_NAME_CHAT_OFFSET: usize = 136;
  #[doc = "source-name: LastBlockedNameChat"]
  pub unsafe fn last_blocked_name_chat(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAST_BLOCKED_NAME_CHAT_OFFSET).cast())
  }
  #[doc = "source-name: LastBlockedNameChat"]
  pub unsafe fn set_last_blocked_name_chat(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LAST_BLOCKED_NAME_CHAT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyBlacklist {
  #[doc = "source-name: LastBlockedNameContacts"]
  pub const LAST_BLOCKED_NAME_CONTACTS_OFFSET: usize = 32;
  #[doc = "source-name: LastBlockedNameContacts"]
  pub unsafe fn last_blocked_name_contacts(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LAST_BLOCKED_NAME_CONTACTS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LastBlockedNameContacts"]
  pub unsafe fn set_last_blocked_name_contacts(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LAST_BLOCKED_NAME_CONTACTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyBlacklist {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::info::info_proxy_blacklist_members::InfoProxyBlacklistVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::info::info_proxy_blacklist_members::InfoProxyBlacklistVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyBlacklist {
  #[doc = "source-name: _blockedCharacters"]
  pub const _BLOCKED_CHARACTERS_OFFSET: usize = 240;
  #[doc = "source-name: _blockedCharacters"]
  pub unsafe fn _blocked_characters(
    &self
  ) -> [crate::native::client::ui::info::info_proxy_blacklist_members::BlockedCharacter; 200] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_BLOCKED_CHARACTERS_OFFSET).cast())
  }
  #[doc = "source-name: _blockedCharacters"]
  pub unsafe fn set__blocked_characters(
    &mut self,
    value: [crate::native::client::ui::info::info_proxy_blacklist_members::BlockedCharacter; 200]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_BLOCKED_CHARACTERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyBlacklist {
  #[doc = "source-name: InfoProxyPageInterface.CurrentRequestId"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_CURRENT_REQUEST_ID_OFFSET: usize = 25;
  #[doc = "source-name: InfoProxyPageInterface.CurrentRequestId"]
  pub unsafe fn base_info_proxy_page_interface_current_request_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_CURRENT_REQUEST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyBlacklist {
  #[doc = "source-name: InfoProxyPageInterface.EntryCount"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_ENTRY_COUNT_OFFSET: usize = 16;
  #[doc = "source-name: InfoProxyPageInterface.EntryCount"]
  pub unsafe fn base_info_proxy_page_interface_entry_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_ENTRY_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyBlacklist {
  #[doc = "source-name: InfoProxyPageInterface.InfoProxyInterface"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_INFO_PROXY_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyPageInterface.InfoProxyInterface"]
  pub unsafe fn base_info_proxy_page_interface_info_proxy_interface_ptr(
    &self
  ) -> *const crate::native::client::ui::info::InfoProxyInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_INFO_PROXY_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyBlacklist {
  #[doc = "source-name: InfoProxyPageInterface.NextRequestId"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_NEXT_REQUEST_ID_OFFSET: usize = 24;
  #[doc = "source-name: InfoProxyPageInterface.NextRequestId"]
  pub unsafe fn base_info_proxy_page_interface_next_request_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_NEXT_REQUEST_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyBlacklist {
  #[doc = "source-name: InfoProxyPageInterface.UIModule"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_UI_MODULE_OFFSET: usize = 8;
  #[doc = "source-name: InfoProxyPageInterface.UIModule"]
  pub unsafe fn base_info_proxy_page_interface_ui_module_ptr(&self) -> *const *mut crate::native::client::ui::UIModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_UI_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyBlacklist {
  #[doc = "source-name: InfoProxyPageInterface.VirtualTable"]
  pub const BASE_INFO_PROXY_PAGE_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyPageInterface.VirtualTable"]
  pub unsafe fn base_info_proxy_page_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::info::info_proxy_page_interface_members::InfoProxyPageInterfaceVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_PAGE_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::info::InfoProxyBlacklist {
  /// source-name: GetBlockResult
  /// Generated native callable for GetBlockResult.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_block_result_35f7f84f3b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_block_result: *mut crate::native::client::ui::info::info_proxy_blacklist_members::BlockResult,
    account_id: u64,
    content_id: u64
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_35f7f84f3b03>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::info::info_proxy_blacklist_members::BlockResult,
        u64,
        u64
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, out_block_result, account_id, content_id) });
    }
  }
}