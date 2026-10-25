// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct LobbyDataCenterWorldEntry {
  #[doc = "source-name: Id"]
  pub id: u16,
  #[doc = "source-name: Index"]
  pub index: u16,
  pub __pad_0: [u8; 16],
  #[doc = "source-name: _name"]
  pub _name: [u8; 32],
  pub __tail: [u8; 32]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct LobbySubscriptionInfo {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Flags"]
  pub flags: u32,
  pub __pad_1: [u8; 33],
  #[doc = "source-name: VeteranRewardRank"]
  pub veteran_reward_rank: u8,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: TotalDaysSubscribed"]
  pub total_days_subscribed: u32,
  #[doc = "source-name: DaysRemaining"]
  pub days_remaining: u32,
  #[doc = "source-name: DaysUntilNextVeteranRank"]
  pub days_until_next_veteran_rank: u32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LobbyUIClient {
  pub __storage: [u8; 2248]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyUIClient {
  #[doc = "source-name: CurrentDataCenterCharacters"]
  pub const CURRENT_DATA_CENTER_CHARACTERS_OFFSET: usize = 248;
  #[doc = "source-name: CurrentDataCenterCharacters"]
  pub unsafe fn current_data_center_characters(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_lobbyuiclientcharacterentry {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_DATA_CENTER_CHARACTERS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentDataCenterCharacters"]
  pub unsafe fn set_current_data_center_characters(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_lobbyuiclientcharacterentry
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_DATA_CENTER_CHARACTERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyUIClient {
  #[doc = "source-name: CurrentDataCenterWorlds"]
  pub const CURRENT_DATA_CENTER_WORLDS_OFFSET: usize = 48;
  #[doc = "source-name: CurrentDataCenterWorlds"]
  pub unsafe fn current_data_center_worlds(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_lobbydatacenterworldentry {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_DATA_CENTER_WORLDS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentDataCenterWorlds"]
  pub unsafe fn set_current_data_center_worlds(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_lobbydatacenterworldentry
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_DATA_CENTER_WORLDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyUIClient {
  #[doc = "source-name: LobbyData"]
  pub const LOBBY_DATA_OFFSET: usize = 8;
  #[doc = "source-name: LobbyData"]
  pub unsafe fn lobby_data(&self) -> *mut crate::native::client::ui::agent::LobbyData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOBBY_DATA_OFFSET).cast())
  }
  #[doc = "source-name: LobbyData"]
  pub unsafe fn set_lobby_data(&mut self, value: *mut crate::native::client::ui::agent::LobbyData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOBBY_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyUIClient {
  #[doc = "source-name: LobbyRequestCallback"]
  pub const LOBBY_REQUEST_CALLBACK_OFFSET: usize = 0;
  #[doc = "source-name: LobbyRequestCallback"]
  pub unsafe fn lobby_request_callback(
    &self
  ) -> crate::native::application::network::lobby_client::LobbyRequestCallback {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOBBY_REQUEST_CALLBACK_OFFSET).cast())
  }
  #[doc = "source-name: LobbyRequestCallback"]
  pub unsafe fn set_lobby_request_callback(
    &mut self,
    value: crate::native::application::network::lobby_client::LobbyRequestCallback
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LOBBY_REQUEST_CALLBACK_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyUIClient {
  #[doc = "source-name: NetworkModuleProxy"]
  pub const NETWORK_MODULE_PROXY_OFFSET: usize = 16;
  #[doc = "source-name: NetworkModuleProxy"]
  pub unsafe fn network_module_proxy(&self) -> *mut crate::native::client::network::NetworkModuleProxy {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NETWORK_MODULE_PROXY_OFFSET).cast())
  }
  #[doc = "source-name: NetworkModuleProxy"]
  pub unsafe fn set_network_module_proxy(&mut self, value: *mut crate::native::client::network::NetworkModuleProxy) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NETWORK_MODULE_PROXY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyUIClient {
  #[doc = "source-name: SubscriptionInfo"]
  pub const SUBSCRIPTION_INFO_OFFSET: usize = 72;
  #[doc = "source-name: SubscriptionInfo"]
  pub unsafe fn subscription_info(&self) -> *mut crate::native::client::ui::agent::LobbySubscriptionInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUBSCRIPTION_INFO_OFFSET).cast())
  }
  #[doc = "source-name: SubscriptionInfo"]
  pub unsafe fn set_subscription_info(&mut self, value: *mut crate::native::client::ui::agent::LobbySubscriptionInfo) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SUBSCRIPTION_INFO_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyUIClient {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::lobby_ui_client_members::LobbyUIClientVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::lobby_ui_client_members::LobbyUIClientVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LobbyUIClient {
  #[doc = "source-name: LobbyRequestCallback.VirtualTable"]
  pub const BASE_LOBBY_REQUEST_CALLBACK_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: LobbyRequestCallback.VirtualTable"]  pub unsafe fn base_lobby_request_callback_virtual_table_ptr(&self) -> *const *mut crate::native::application::network::lobby_client::lobby_request_callback_members::LobbyRequestCallbackVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_LOBBY_REQUEST_CALLBACK_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LobbyUIClientCharacterEntry {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: ContentId"]
  pub content_id: u64,
  #[doc = "source-name: Index"]
  pub index: u8,
  #[doc = "source-name: LoginFlags"]
  pub login_flags: crate::native::client::ui::agent::CharaSelectCharacterEntryLoginFlags,
  pub __pad_1: [u8; 6],
  #[doc = "source-name: CurrentWorldId"]
  pub current_world_id: u16,
  #[doc = "source-name: HomeWorldId"]
  pub home_world_id: u16,
  pub __pad_2: [u8; 16],
  #[doc = "source-name: _name"]
  pub _name: [u8; 32],
  #[doc = "source-name: _currentWorldName"]
  pub _current_world_name: [u8; 32],
  #[doc = "source-name: _homeWorldName"]
  pub _home_world_name: [u8; 32],
  #[doc = "source-name: _rawJson"]
  pub _raw_json: [u8; 1024],
  pub __pad_3: [u8; 52],
  #[doc = "source-name: ClientSelectData"]
  pub client_select_data: crate::native::application::network::work_definitions::ClientSelectData,
  #[doc = "source-name: ClientSelectData2"]
  pub client_select_data2: crate::native::application::network::work_definitions::ClientSelectData,
  #[doc = "source-name: ContentIdMirror"]
  pub content_id_mirror: u64,
  #[doc = "source-name: Flag"]
  pub flag: u8,
  pub __pad_4: [u8; 3],
  #[doc = "source-name: Unk74C"]
  pub unk74c: i32,
  #[doc = "source-name: DeletedFlag"]
  pub deleted_flag: u8,
  pub __tail: [u8; 7]
}
