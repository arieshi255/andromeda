// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InfoProxyCatalogSearch {
  pub __storage: [u8; 968]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCatalogSearch {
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
impl InfoProxyCatalogSearch {
  #[doc = "source-name: Query"]
  pub const QUERY_OFFSET: usize = 40;
  #[doc = "source-name: Query"]
  pub unsafe fn query(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUERY_OFFSET).cast())
  }
  #[doc = "source-name: Query"]
  pub unsafe fn set_query(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUERY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCatalogSearch {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::info::info_proxy_catalog_search_members::InfoProxyCatalogSearchVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::info::info_proxy_catalog_search_members::InfoProxyCatalogSearchVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCatalogSearch {
  #[doc = "source-name: _entries"]
  pub const _ENTRIES_OFFSET: usize = 144;
  #[doc = "source-name: _entries"]
  pub unsafe fn _entries(&self) -> [crate::native::client::ui::info::info_proxy_catalog_search_members::Entry; 20] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: _entries"]
  pub unsafe fn set__entries(
    &mut self,
    value: [crate::native::client::ui::info::info_proxy_catalog_search_members::Entry; 20]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ENTRIES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InfoProxyCatalogSearch {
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
impl InfoProxyCatalogSearch {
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
impl InfoProxyCatalogSearch {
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
impl InfoProxyCatalogSearch {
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
impl InfoProxyCatalogSearch {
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
impl InfoProxyCatalogSearch {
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
