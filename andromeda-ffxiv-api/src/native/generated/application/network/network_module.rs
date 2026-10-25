// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NetworkModule {
  pub __pad_0: [u8; 40],
  #[doc = "source-name: LobbyCount"]
  pub lobby_count: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: _lobbyPorts"]
  pub _lobby_ports: [u32; 14],
  pub __pad_2: [u8; 4],
  #[doc = "source-name: _lobbyHosts"]
  pub _lobby_hosts: [crate::native::client::system::string::Utf8String; 14],
  pub __pad_3: [u8; 4],
  #[doc = "source-name: OperatingSystemTypeAndVersion"]
  pub operating_system_type_and_version: i16,
  pub __pad_4: [u8; 2],
  #[doc = "source-name: SaveDataBankPort"]
  pub save_data_bank_port: u32,
  pub __pad_5: [u8; 4],
  #[doc = "source-name: SaveDataBankHost"]
  pub save_data_bank_host: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: SaveDataBankMode"]
  pub save_data_bank_mode: u32,
  #[doc = "source-name: DktWebPort"]
  pub dkt_web_port: u32,
  #[doc = "source-name: DktWebHost"]
  pub dkt_web_host: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ActiveLobbyPort"]
  pub active_lobby_port: u32,
  pub __pad_6: [u8; 4],
  #[doc = "source-name: ActiveLobbyHost"]
  pub active_lobby_host: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: AlternateLobbyPort"]
  pub alternate_lobby_port: u32,
  pub __pad_7: [u8; 4],
  #[doc = "source-name: AlternateLobbyHost"]
  pub alternate_lobby_host: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: LobbyRetryCount"]
  pub lobby_retry_count: u32,
  #[doc = "source-name: LobbyRetryInterval"]
  pub lobby_retry_interval: u32,
  #[doc = "source-name: LobbyPing"]
  pub lobby_ping: u32,
  #[doc = "source-name: FrontPort"]
  pub front_port: u32,
  #[doc = "source-name: FrontHost"]
  pub front_host: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: FrontProtocol"]
  pub front_protocol: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: UseCfgFrontend"]
  pub use_cfg_frontend: u8,
  pub __pad_8: [u8; 7],
  #[doc = "source-name: Ticket"]
  pub ticket: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: World"]
  pub world: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ZoneName"]
  pub zone_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: UnkA00"]
  pub unk_a00: crate::native::client::system::string::Utf8String,
  pub __pad_9: [u8; 8],
  #[doc = "source-name: ZoneClient"]
  pub zone_client: *mut crate::native::application::network::ZoneClient,
  #[doc = "source-name: ChatClient"]
  pub chat_client: *mut crate::native::application::network::ChatClient,
  pub __pad_10: [u8; 33],
  #[doc = "source-name: WinSockInitialized"]
  pub win_sock_initialized: u8,
  pub __pad_11: [u8; 6],
  #[doc = "source-name: PacketReceiverCallback"]
  pub packet_receiver_callback: *mut crate::native::client::network::NetworkModulePacketReceiverCallback,
  #[doc = "source-name: ZoneLoginCallback"]
  pub zone_login_callback: *mut crate::native::application::network::ZoneLoginCallbackInterface,
  #[doc = "source-name: LogoutCallback"]
  pub logout_callback: *mut crate::native::application::network::LogoutCallbackInterface,
  pub __pad_12: [u8; 16],
  #[doc = "source-name: UnkTimeAD0"]
  pub unk_time_ad0: crate::native::common::TimePoint,
  pub __pad_13: [u8; 64],
  #[doc = "source-name: UnkTimeB28"]
  pub unk_time_b28: crate::native::common::TimePoint,
  pub __pad_14: [u8; 20],
  #[doc = "source-name: CurrentDeviceTime"]
  pub current_device_time: i32,
  #[doc = "source-name: CurrentDeviceTimeMillis"]
  pub current_device_time_millis: i32,
  pub __pad_15: [u8; 12],
  #[doc = "source-name: UnkTimeB68"]
  pub unk_time_b68: crate::native::common::TimePoint,
  pub __pad_16: [u8; 8],
  #[doc = "source-name: UnkTimeB88"]
  pub unk_time_b88: crate::native::common::TimePoint,
  pub __pad_17: [u8; 16],
  #[doc = "source-name: UnkTimeBB0"]
  pub unk_time_bb0: crate::native::common::TimePoint,
  #[doc = "source-name: UnkTimeBB0_UpdateFrequency"]
  pub unk_time_bb0_update_frequency: u32,
  pub __pad_18: [u8; 4],
  #[doc = "source-name: UnkTimeBD0"]
  pub unk_time_bd0: crate::native::common::TimePoint,
  #[doc = "source-name: UnkTimeBE8"]
  pub unk_time_be8: crate::native::common::TimePoint,
  pub __pad_19: [u8; 6],
  #[doc = "source-name: CurrentInstance"]
  pub current_instance: i16,
  pub __pad_20: [u8; 8],
  #[doc = "source-name: KeepAliveZone"]
  pub keep_alive_zone: i32,
  #[doc = "source-name: KeepAliveIntervalZone"]
  pub keep_alive_interval_zone: i32,
  #[doc = "source-name: KeepAliveChat"]
  pub keep_alive_chat: i32,
  #[doc = "source-name: KeepAliveIntervalChat"]
  pub keep_alive_interval_chat: i32,
  #[doc = "source-name: UnkTimeC20"]
  pub unk_time_c20: crate::native::common::TimePoint,
  #[doc = "source-name: IsInCrossWorldDuty"]
  pub is_in_cross_world_duty: u8,
  pub __tail: [u8; 23]
}
