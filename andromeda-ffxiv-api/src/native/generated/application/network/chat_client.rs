// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ChatClient {
  #[doc = "source-name: ClientBase"]
  pub client_base: crate::native::application::network::ClientBase,
  pub __tail: [u8; 8]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatClient {
  #[doc = "source-name: ClientBase.Host"]
  pub const BASE_CLIENT_BASE_HOST_OFFSET: usize = 0;
  #[doc = "source-name: ClientBase.Host"]
  pub unsafe fn base_client_base_host_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_CLIENT_BASE_HOST_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatClient {
  #[doc = "source-name: ClientBase.HostFullDetails"]
  pub const BASE_CLIENT_BASE_HOST_FULL_DETAILS_OFFSET: usize = 120;
  #[doc = "source-name: ClientBase.HostFullDetails"]
  pub unsafe fn base_client_base_host_full_details_ptr(&self) -> *const crate::native::std::StdVector__byte {
    (self as *const Self as *const u8)
      .add(Self::BASE_CLIENT_BASE_HOST_FULL_DETAILS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatClient {
  #[doc = "source-name: ClientBase.KeepAliveInvervalZone"]
  pub const BASE_CLIENT_BASE_KEEP_ALIVE_INVERVAL_ZONE_OFFSET: usize = 148;
  #[doc = "source-name: ClientBase.KeepAliveInvervalZone"]
  pub unsafe fn base_client_base_keep_alive_inverval_zone_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CLIENT_BASE_KEEP_ALIVE_INVERVAL_ZONE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatClient {
  #[doc = "source-name: ClientBase.KeepAliveZone"]
  pub const BASE_CLIENT_BASE_KEEP_ALIVE_ZONE_OFFSET: usize = 144;
  #[doc = "source-name: ClientBase.KeepAliveZone"]
  pub unsafe fn base_client_base_keep_alive_zone_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CLIENT_BASE_KEEP_ALIVE_ZONE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatClient {
  #[doc = "source-name: ClientBase.Port"]
  pub const BASE_CLIENT_BASE_PORT_OFFSET: usize = 104;
  #[doc = "source-name: ClientBase.Port"]
  pub unsafe fn base_client_base_port_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CLIENT_BASE_PORT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatClient {
  #[doc = "source-name: ClientBase.TransportLayer"]
  pub const BASE_CLIENT_BASE_TRANSPORT_LAYER_OFFSET: usize = 108;
  #[doc = "source-name: ClientBase.TransportLayer"]
  pub unsafe fn base_client_base_transport_layer_ptr(
    &self
  ) -> *const crate::native::application::network::TransportLayers {
    (self as *const Self as *const u8)
      .add(Self::BASE_CLIENT_BASE_TRANSPORT_LAYER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChatClient {
  #[doc = "source-name: ClientBase.Unk72"]
  pub const BASE_CLIENT_BASE_UNK72_OFFSET: usize = 114;
  #[doc = "source-name: ClientBase.Unk72"]
  pub unsafe fn base_client_base_unk72_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CLIENT_BASE_UNK72_OFFSET)
      .cast()
  }
}
