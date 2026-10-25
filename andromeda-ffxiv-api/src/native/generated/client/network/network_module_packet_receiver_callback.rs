// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NetworkModulePacketReceiverCallback {
  #[doc = "source-name: PacketReceiverCallbackInterface"]
  pub packet_receiver_callback_interface: crate::native::application::network::PacketReceiverCallbackInterface,
  #[doc = "source-name: PacketDispatcher"]
  pub packet_dispatcher: crate::native::client::network::PacketDispatcher
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NetworkModulePacketReceiverCallback {
  #[doc = "source-name: PacketDispatcher.GameSessionRandom"]
  pub const BASE_PACKET_DISPATCHER_GAME_SESSION_RANDOM_OFFSET: usize = 32;
  #[doc = "source-name: PacketDispatcher.GameSessionRandom"]
  pub unsafe fn base_packet_dispatcher_game_session_random_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PACKET_DISPATCHER_GAME_SESSION_RANDOM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NetworkModulePacketReceiverCallback {
  #[doc = "source-name: PacketDispatcher.Key0"]
  pub const BASE_PACKET_DISPATCHER_KEY0_OFFSET: usize = 40;
  #[doc = "source-name: PacketDispatcher.Key0"]
  pub unsafe fn base_packet_dispatcher_key0_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PACKET_DISPATCHER_KEY0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NetworkModulePacketReceiverCallback {
  #[doc = "source-name: PacketDispatcher.Key1"]
  pub const BASE_PACKET_DISPATCHER_KEY1_OFFSET: usize = 44;
  #[doc = "source-name: PacketDispatcher.Key1"]
  pub unsafe fn base_packet_dispatcher_key1_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PACKET_DISPATCHER_KEY1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NetworkModulePacketReceiverCallback {
  #[doc = "source-name: PacketDispatcher.Key2"]
  pub const BASE_PACKET_DISPATCHER_KEY2_OFFSET: usize = 48;
  #[doc = "source-name: PacketDispatcher.Key2"]
  pub unsafe fn base_packet_dispatcher_key2_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PACKET_DISPATCHER_KEY2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NetworkModulePacketReceiverCallback {
  #[doc = "source-name: PacketDispatcher.LastPacketRandom"]
  pub const BASE_PACKET_DISPATCHER_LAST_PACKET_RANDOM_OFFSET: usize = 36;
  #[doc = "source-name: PacketDispatcher.LastPacketRandom"]
  pub unsafe fn base_packet_dispatcher_last_packet_random_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PACKET_DISPATCHER_LAST_PACKET_RANDOM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NetworkModulePacketReceiverCallback {
  #[doc = "source-name: PacketDispatcher.NetworkModuleProxy"]
  pub const BASE_PACKET_DISPATCHER_NETWORK_MODULE_PROXY_OFFSET: usize = 24;
  #[doc = "source-name: PacketDispatcher.NetworkModuleProxy"]
  pub unsafe fn base_packet_dispatcher_network_module_proxy_ptr(
    &self
  ) -> *const *mut crate::native::client::network::NetworkModuleProxy {
    (self as *const Self as *const u8)
      .add(Self::BASE_PACKET_DISPATCHER_NETWORK_MODULE_PROXY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NetworkModulePacketReceiverCallback {
  #[doc = "source-name: PacketDispatcher.VirtualTable"]
  pub const BASE_PACKET_DISPATCHER_VIRTUAL_TABLE_OFFSET: usize = 8;
  #[doc = "source-name: PacketDispatcher.VirtualTable"]
  pub unsafe fn base_packet_dispatcher_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::network::packet_dispatcher_members::PacketDispatcherVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_PACKET_DISPATCHER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
