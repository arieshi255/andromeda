// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentWorldTravel {
  pub __storage: [u8; 368]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWorldTravel {
  #[doc = "source-name: AgentInterface"]
  pub const AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn agent_interface(&self) -> crate::native::client::ui::agent::AgentInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn set_agent_interface(&mut self, value: crate::native::client::ui::agent::AgentInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWorldTravel {
  #[doc = "source-name: BetweenAreas"]
  pub const BETWEEN_AREAS_OFFSET: usize = 312;
  #[doc = "source-name: BetweenAreas"]
  pub unsafe fn between_areas(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BETWEEN_AREAS_OFFSET).cast())
  }
  #[doc = "source-name: BetweenAreas"]
  pub unsafe fn set_between_areas(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BETWEEN_AREAS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWorldTravel {
  #[doc = "source-name: CurrentWorldName"]
  pub const CURRENT_WORLD_NAME_OFFSET: usize = 80;
  #[doc = "source-name: CurrentWorldName"]
  pub unsafe fn current_world_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_WORLD_NAME_OFFSET).cast())
  }
  #[doc = "source-name: CurrentWorldName"]
  pub unsafe fn set_current_world_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_WORLD_NAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWorldTravel {
  #[doc = "source-name: DestinationWorldId"]
  pub const DESTINATION_WORLD_ID_OFFSET: usize = 76;
  #[doc = "source-name: DestinationWorldId"]
  pub unsafe fn destination_world_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DESTINATION_WORLD_ID_OFFSET).cast())
  }
  #[doc = "source-name: DestinationWorldId"]
  pub unsafe fn set_destination_world_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DESTINATION_WORLD_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWorldTravel {
  #[doc = "source-name: DestinationWorldName"]
  pub const DESTINATION_WORLD_NAME_OFFSET: usize = 184;
  #[doc = "source-name: DestinationWorldName"]
  pub unsafe fn destination_world_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DESTINATION_WORLD_NAME_OFFSET).cast())
  }
  #[doc = "source-name: DestinationWorldName"]
  pub unsafe fn set_destination_world_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DESTINATION_WORLD_NAME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWorldTravel {
  #[doc = "source-name: HomeWorldId"]
  pub const HOME_WORLD_ID_OFFSET: usize = 64;
  #[doc = "source-name: HomeWorldId"]
  pub unsafe fn home_world_id(&self) -> *mut u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOME_WORLD_ID_OFFSET).cast())
  }
  #[doc = "source-name: HomeWorldId"]
  pub unsafe fn set_home_world_id(&mut self, value: *mut u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HOME_WORLD_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWorldTravel {
  #[doc = "source-name: QueueTimer1"]
  pub const QUEUE_TIMER1_OFFSET: usize = 72;
  #[doc = "source-name: QueueTimer1"]
  pub unsafe fn queue_timer1(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUEUE_TIMER1_OFFSET).cast())
  }
  #[doc = "source-name: QueueTimer1"]
  pub unsafe fn set_queue_timer1(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUEUE_TIMER1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWorldTravel {
  #[doc = "source-name: QueueTimer2"]
  pub const QUEUE_TIMER2_OFFSET: usize = 292;
  #[doc = "source-name: QueueTimer2"]
  pub unsafe fn queue_timer2(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUEUE_TIMER2_OFFSET).cast())
  }
  #[doc = "source-name: QueueTimer2"]
  pub unsafe fn set_queue_timer2(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUEUE_TIMER2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWorldTravel {
  #[doc = "source-name: TransportFlag"]
  pub const TRANSPORT_FLAG_OFFSET: usize = 288;
  #[doc = "source-name: TransportFlag"]
  pub unsafe fn transport_flag(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSPORT_FLAG_OFFSET).cast())
  }
  #[doc = "source-name: TransportFlag"]
  pub unsafe fn set_transport_flag(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TRANSPORT_FLAG_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWorldTravel {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_world_travel_members::AgentWorldTravelVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWorldTravel {
  #[doc = "source-name: YesNo2Id"]
  pub const YES_NO2_ID_OFFSET: usize = 48;
  #[doc = "source-name: YesNo2Id"]
  pub unsafe fn yes_no2_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::YES_NO2_ID_OFFSET).cast())
  }
  #[doc = "source-name: YesNo2Id"]
  pub unsafe fn set_yes_no2_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::YES_NO2_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWorldTravel {
  #[doc = "source-name: AgentInterface.AddonId"]
  pub const BASE_AGENT_INTERFACE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentInterface.AddonId"]
  pub unsafe fn base_agent_interface_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWorldTravel {
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub const BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub unsafe fn base_agent_interface_atk_event_interface_ptr(
    &self
  ) -> *const crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWorldTravel {
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub const BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub unsafe fn base_agent_interface_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWorldTravel {
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub const BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub unsafe fn base_agent_interface_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentWorldTravel {
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub const BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub unsafe fn base_agent_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_interface_members::AgentInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentWorldTravel {
  /// source-name: SetupWorldTravelInfo
  /// Generated native callable for SetupWorldTravelInfo.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_world_travel_info_3af3190291<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    current_world: u16,
    target_world: u16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3af31902914e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16, u16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, current_world, target_world) });
    }
  }
}