// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HttpConnectionImpl {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpConnectionImpl {
  #[doc = "source-name: HttpConnection"]
  pub const HTTP_CONNECTION_OFFSET: usize = 0;
  #[doc = "source-name: HttpConnection"]
  pub unsafe fn http_connection(&self) -> crate::native::client::support_desk::HttpConnection {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HTTP_CONNECTION_OFFSET).cast())
  }
  #[doc = "source-name: HttpConnection"]
  pub unsafe fn set_http_connection(&mut self, value: crate::native::client::support_desk::HttpConnection) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HTTP_CONNECTION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpConnectionImpl {
  #[doc = "source-name: SessionHandle"]
  pub const SESSION_HANDLE_OFFSET: usize = 8;
  #[doc = "source-name: SessionHandle"]
  pub unsafe fn session_handle(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SESSION_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: SessionHandle"]
  pub unsafe fn set_session_handle(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SESSION_HANDLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpConnectionImpl {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::support_desk::http_connection_impl_members::HttpConnectionImplVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::support_desk::http_connection_impl_members::HttpConnectionImplVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HttpConnectionImpl {
  #[doc = "source-name: HttpConnection.VirtualTable"]
  pub const BASE_HTTP_CONNECTION_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: HttpConnection.VirtualTable"]
  pub unsafe fn base_http_connection_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::support_desk::http_connection_members::HttpConnectionVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_HTTP_CONNECTION_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
