// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentRevive {
  pub __storage: [u8; 184]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRevive {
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
impl AgentRevive {
  #[doc = "source-name: ResurrectingPlayerId"]
  pub const RESURRECTING_PLAYER_ID_OFFSET: usize = 68;
  #[doc = "source-name: ResurrectingPlayerId"]
  pub unsafe fn resurrecting_player_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESURRECTING_PLAYER_ID_OFFSET).cast())
  }
  #[doc = "source-name: ResurrectingPlayerId"]
  pub unsafe fn set_resurrecting_player_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RESURRECTING_PLAYER_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRevive {
  #[doc = "source-name: ResurrectingPlayerName"]
  pub const RESURRECTING_PLAYER_NAME_OFFSET: usize = 72;
  #[doc = "source-name: ResurrectingPlayerName"]
  pub unsafe fn resurrecting_player_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RESURRECTING_PLAYER_NAME_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ResurrectingPlayerName"]
  pub unsafe fn set_resurrecting_player_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RESURRECTING_PLAYER_NAME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRevive {
  #[doc = "source-name: ResurrectionTimeLeft"]
  pub const RESURRECTION_TIME_LEFT_OFFSET: usize = 64;
  #[doc = "source-name: ResurrectionTimeLeft"]
  pub unsafe fn resurrection_time_left(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESURRECTION_TIME_LEFT_OFFSET).cast())
  }
  #[doc = "source-name: ResurrectionTimeLeft"]
  pub unsafe fn set_resurrection_time_left(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RESURRECTION_TIME_LEFT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRevive {
  #[doc = "source-name: Revive"]
  pub const REVIVE_OFFSET: usize = 40;
  #[doc = "source-name: Revive"]
  pub unsafe fn revive(&self) -> *mut crate::native::client::game::ui::Revive {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REVIVE_OFFSET).cast())
  }
  #[doc = "source-name: Revive"]
  pub unsafe fn set_revive(&mut self, value: *mut crate::native::client::game::ui::Revive) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::REVIVE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRevive {
  #[doc = "source-name: ReviveState"]
  pub const REVIVE_STATE_OFFSET: usize = 56;
  #[doc = "source-name: ReviveState"]
  pub unsafe fn revive_state(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REVIVE_STATE_OFFSET).cast())
  }
  #[doc = "source-name: ReviveState"]
  pub unsafe fn set_revive_state(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::REVIVE_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRevive {
  #[doc = "source-name: State"]
  pub const STATE_OFFSET: usize = 56;
  #[doc = "source-name: State"]
  pub unsafe fn state(&self) -> crate::native::client::game::ui::ReviveState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_OFFSET).cast())
  }
  #[doc = "source-name: State"]
  pub unsafe fn set_state(&mut self, value: crate::native::client::game::ui::ReviveState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRevive {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_revive_members::AgentReviveVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_revive_members::AgentReviveVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentRevive {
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
impl AgentRevive {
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
impl AgentRevive {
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
impl AgentRevive {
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
impl AgentRevive {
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
