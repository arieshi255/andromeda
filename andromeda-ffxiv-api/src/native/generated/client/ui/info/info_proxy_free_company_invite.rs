// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InfoProxyFreeCompanyInvite {
  pub __storage: [u8; 280]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompanyInvite {
  #[doc = "source-name: InfoProxyInvitedInterface"]
  pub const INFO_PROXY_INVITED_INTERFACE_OFFSET: usize = 40;
  #[doc = "source-name: InfoProxyInvitedInterface"]
  pub unsafe fn info_proxy_invited_interface(&self) -> crate::native::client::ui::info::InfoProxyInvitedInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INFO_PROXY_INVITED_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InfoProxyInvitedInterface"]
  pub unsafe fn set_info_proxy_invited_interface(
    &mut self,
    value: crate::native::client::ui::info::InfoProxyInvitedInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_INVITED_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompanyInvite {
  #[doc = "source-name: InfoProxyInvitedList"]
  pub const INFO_PROXY_INVITED_LIST_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyInvitedList"]
  pub unsafe fn info_proxy_invited_list(&self) -> crate::native::client::ui::info::InfoProxyInvitedList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INFO_PROXY_INVITED_LIST_OFFSET).cast())
  }
  #[doc = "source-name: InfoProxyInvitedList"]
  pub unsafe fn set_info_proxy_invited_list(&mut self, value: crate::native::client::ui::info::InfoProxyInvitedList) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INFO_PROXY_INVITED_LIST_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompanyInvite {
  #[doc = "source-name: UnkString0"]
  pub const UNK_STRING0_OFFSET: usize = 72;
  #[doc = "source-name: UnkString0"]
  pub unsafe fn unk_string0(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_STRING0_OFFSET).cast())
  }
  #[doc = "source-name: UnkString0"]
  pub unsafe fn set_unk_string0(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_STRING0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompanyInvite {
  #[doc = "source-name: UnkString1"]
  pub const UNK_STRING1_OFFSET: usize = 176;
  #[doc = "source-name: UnkString1"]
  pub unsafe fn unk_string1(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_STRING1_OFFSET).cast())
  }
  #[doc = "source-name: UnkString1"]
  pub unsafe fn set_unk_string1(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_STRING1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompanyInvite {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::info::info_proxy_free_company_invite_members::InfoProxyFreeCompanyInviteVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::info::info_proxy_free_company_invite_members::InfoProxyFreeCompanyInviteVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompanyInvite {
  #[doc = "source-name: InfoProxyInvitedList.EntryCount"]
  pub const BASE_INFO_PROXY_INVITED_LIST_ENTRY_COUNT_OFFSET: usize = 16;
  #[doc = "source-name: InfoProxyInvitedList.EntryCount"]
  pub unsafe fn base_info_proxy_invited_list_entry_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INVITED_LIST_ENTRY_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompanyInvite {
  #[doc = "source-name: InfoProxyInvitedList.InfoProxyInterface"]
  pub const BASE_INFO_PROXY_INVITED_LIST_INFO_PROXY_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyInvitedList.InfoProxyInterface"]
  pub unsafe fn base_info_proxy_invited_list_info_proxy_interface_ptr(
    &self
  ) -> *const crate::native::client::ui::info::InfoProxyInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INVITED_LIST_INFO_PROXY_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompanyInvite {
  #[doc = "source-name: InfoProxyInvitedList.UIModule"]
  pub const BASE_INFO_PROXY_INVITED_LIST_UI_MODULE_OFFSET: usize = 8;
  #[doc = "source-name: InfoProxyInvitedList.UIModule"]
  pub unsafe fn base_info_proxy_invited_list_ui_module_ptr(&self) -> *const *mut crate::native::client::ui::UIModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INVITED_LIST_UI_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyFreeCompanyInvite {
  #[doc = "source-name: InfoProxyInvitedList.VirtualTable"]
  pub const BASE_INFO_PROXY_INVITED_LIST_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: InfoProxyInvitedList.VirtualTable"]
  pub unsafe fn base_info_proxy_invited_list_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::info::info_proxy_invited_list_members::InfoProxyInvitedListVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_INFO_PROXY_INVITED_LIST_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
