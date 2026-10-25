// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentPvpProfile {
  pub __storage: [u8; 1064]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPvpProfile {
  #[doc = "source-name: ActionComboRouteId"]
  pub const ACTION_COMBO_ROUTE_ID_OFFSET: usize = 172;
  #[doc = "source-name: ActionComboRouteId"]
  pub unsafe fn action_combo_route_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTION_COMBO_ROUTE_ID_OFFSET).cast())
  }
  #[doc = "source-name: ActionComboRouteId"]
  pub unsafe fn set_action_combo_route_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ACTION_COMBO_ROUTE_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPvpProfile {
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
impl AgentPvpProfile {
  #[doc = "source-name: HasActionCombo"]
  pub const HAS_ACTION_COMBO_OFFSET: usize = 301;
  #[doc = "source-name: HasActionCombo"]
  pub unsafe fn has_action_combo(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAS_ACTION_COMBO_OFFSET).cast())
  }
  #[doc = "source-name: HasActionCombo"]
  pub unsafe fn set_has_action_combo(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HAS_ACTION_COMBO_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPvpProfile {
  #[doc = "source-name: JobActionIdCount"]
  pub const JOB_ACTION_ID_COUNT_OFFSET: usize = 300;
  #[doc = "source-name: JobActionIdCount"]
  pub unsafe fn job_action_id_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_ACTION_ID_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: JobActionIdCount"]
  pub unsafe fn set_job_action_id_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::JOB_ACTION_ID_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPvpProfile {
  #[doc = "source-name: JobName"]
  pub const JOB_NAME_OFFSET: usize = 512;
  #[doc = "source-name: JobName"]
  pub unsafe fn job_name(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_NAME_OFFSET).cast())
  }
  #[doc = "source-name: JobName"]
  pub unsafe fn set_job_name(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPvpProfile {
  #[doc = "source-name: PvpRewardAddonId"]
  pub const PVP_REWARD_ADDON_ID_OFFSET: usize = 744;
  #[doc = "source-name: PvpRewardAddonId"]
  pub unsafe fn pvp_reward_addon_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PVP_REWARD_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: PvpRewardAddonId"]
  pub unsafe fn set_pvp_reward_addon_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PVP_REWARD_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPvpProfile {
  #[doc = "source-name: SelectedRoleActionIndex"]
  pub const SELECTED_ROLE_ACTION_INDEX_OFFSET: usize = 344;
  #[doc = "source-name: SelectedRoleActionIndex"]
  pub unsafe fn selected_role_action_index(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_ROLE_ACTION_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedRoleActionIndex"]
  pub unsafe fn set_selected_role_action_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_ROLE_ACTION_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPvpProfile {
  #[doc = "source-name: SelectedTab"]
  pub const SELECTED_TAB_OFFSET: usize = 720;
  #[doc = "source-name: SelectedTab"]
  pub unsafe fn selected_tab(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_TAB_OFFSET).cast())
  }
  #[doc = "source-name: SelectedTab"]
  pub unsafe fn set_selected_tab(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SELECTED_TAB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPvpProfile {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_pvp_profile_members::AgentPvpProfileVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_pvp_profile_members::AgentPvpProfileVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPvpProfile {
  #[doc = "source-name: _jobActionIds"]
  pub const _JOB_ACTION_IDS_OFFSET: usize = 44;
  #[doc = "source-name: _jobActionIds"]
  pub unsafe fn _job_action_ids(&self) -> [u32; 32] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_JOB_ACTION_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _jobActionIds"]
  pub unsafe fn set__job_action_ids(&mut self, value: [u32; 32]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_JOB_ACTION_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentPvpProfile {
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
impl AgentPvpProfile {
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
impl AgentPvpProfile {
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
impl AgentPvpProfile {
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
impl AgentPvpProfile {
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
