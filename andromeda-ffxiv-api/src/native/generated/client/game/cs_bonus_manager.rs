// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct CSBonusEventInfo {
  #[doc = "source-name: Season"]
  pub season: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: BaseTime"]
  pub base_time: u32,
  #[doc = "source-name: SeasonTarget"]
  pub season_target: u32,
  #[doc = "source-name: IsOpenShop"]
  pub is_open_shop: u8,
  #[doc = "source-name: IsOpenMission"]
  pub is_open_mission: u8,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CSBonusManager {
  pub __storage: [u8; 376]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CSBonusManager {
  #[doc = "source-name: EventInfo"]
  pub const EVENT_INFO_OFFSET: usize = 8;
  #[doc = "source-name: EventInfo"]
  pub unsafe fn event_info(&self) -> crate::native::client::game::CSBonusEventInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_INFO_OFFSET).cast())
  }
  #[doc = "source-name: EventInfo"]
  pub unsafe fn set_event_info(&mut self, value: crate::native::client::game::CSBonusEventInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EVENT_INFO_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CSBonusManager {
  #[doc = "source-name: MissionInfo"]
  pub const MISSION_INFO_OFFSET: usize = 24;
  #[doc = "source-name: MissionInfo"]
  pub unsafe fn mission_info(&self) -> crate::native::client::game::CSBonusMissionInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MISSION_INFO_OFFSET).cast())
  }
  #[doc = "source-name: MissionInfo"]
  pub unsafe fn set_mission_info(&mut self, value: crate::native::client::game::CSBonusMissionInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MISSION_INFO_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CSBonusManager {
  #[doc = "source-name: ServerRequestCallbackInterface"]
  pub const SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: ServerRequestCallbackInterface"]
  pub unsafe fn server_request_callback_interface(
    &self
  ) -> crate::native::client::game::ServerRequestCallbackInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ServerRequestCallbackInterface"]
  pub unsafe fn set_server_request_callback_interface(
    &mut self,
    value: crate::native::client::game::ServerRequestCallbackInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CSBonusManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::cs_bonus_manager_members::CSBonusManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::cs_bonus_manager_members::CSBonusManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CSBonusManager {
  #[doc = "source-name: ServerRequestCallbackInterface.VirtualTable"]
  pub const BASE_SERVER_REQUEST_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ServerRequestCallbackInterface.VirtualTable"]  pub unsafe fn base_server_request_callback_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::server_request_callback_interface_members::ServerRequestCallbackInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_SERVER_REQUEST_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct CSBonusMissionInfo {
  #[doc = "source-name: SeedBase"]
  pub seed_base: u32,
  #[doc = "source-name: _UnkAchieveFlag"]
  pub _unk_achieve_flag: [u8; 20],
  #[doc = "source-name: _WBAchieveFlag"]
  pub _wb_achieve_flag: [u8; 20],
  #[doc = "source-name: _PMAchieveFlag"]
  pub _pm_achieve_flag: [u8; 20],
  #[doc = "source-name: _MMAchieveFlag"]
  pub _mm_achieve_flag: [u8; 20],
  #[doc = "source-name: _UnkReceiveFlag"]
  pub _unk_receive_flag: [u8; 20],
  #[doc = "source-name: _WBReceiveFlag"]
  pub _wb_receive_flag: [u8; 20],
  #[doc = "source-name: _PMReceiveFlag"]
  pub _pm_receive_flag: [u8; 20],
  #[doc = "source-name: _MMReceiveFlag"]
  pub _mm_receive_flag: [u8; 20],
  #[doc = "source-name: _UnkCount"]
  pub _unk_count: [u8; 2],
  #[doc = "source-name: _WBCount"]
  pub _wb_count: [u8; 2],
  #[doc = "source-name: _PMCount"]
  pub _pm_count: [u8; 2],
  #[doc = "source-name: _MMCount"]
  pub _mm_count: [u8; 2],
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::CSBonusManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_1fa4a3b55d<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_1fa4a3b55dcf>()?;
    __andromeda_prepared.revalidate(context)
  }
}