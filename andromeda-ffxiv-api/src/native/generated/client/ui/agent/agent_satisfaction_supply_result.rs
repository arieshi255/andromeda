// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentSatisfactionSupplyResult {
  pub __storage: [u8; 160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupplyResult {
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
impl AgentSatisfactionSupplyResult {
  #[doc = "source-name: AvailableRewardCount"]
  pub const AVAILABLE_REWARD_COUNT_OFFSET: usize = 152;
  #[doc = "source-name: AvailableRewardCount"]
  pub unsafe fn available_reward_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AVAILABLE_REWARD_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: AvailableRewardCount"]
  pub unsafe fn set_available_reward_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AVAILABLE_REWARD_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupplyResult {
  #[doc = "source-name: ContextMenuSelectedRewardIndex"]
  pub const CONTEXT_MENU_SELECTED_REWARD_INDEX_OFFSET: usize = 156;
  #[doc = "source-name: ContextMenuSelectedRewardIndex"]
  pub unsafe fn context_menu_selected_reward_index(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTEXT_MENU_SELECTED_REWARD_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContextMenuSelectedRewardIndex"]
  pub unsafe fn set_context_menu_selected_reward_index(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTEXT_MENU_SELECTED_REWARD_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupplyResult {
  #[doc = "source-name: CurrentNpcInfo"]
  pub const CURRENT_NPC_INFO_OFFSET: usize = 64;
  #[doc = "source-name: CurrentNpcInfo"]
  pub unsafe fn current_npc_info(&self) -> crate::native::client::game::satisfaction_supply_manager_members::NpcInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_NPC_INFO_OFFSET).cast())
  }
  #[doc = "source-name: CurrentNpcInfo"]
  pub unsafe fn set_current_npc_info(
    &mut self,
    value: crate::native::client::game::satisfaction_supply_manager_members::NpcInfo
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_NPC_INFO_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupplyResult {
  #[doc = "source-name: CurrentNpcResidentNpcRow"]
  pub const CURRENT_NPC_RESIDENT_NPC_ROW_OFFSET: usize = 120;
  #[doc = "source-name: CurrentNpcResidentNpcRow"]
  pub unsafe fn current_npc_resident_npc_row(&self) -> isize {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_NPC_RESIDENT_NPC_ROW_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentNpcResidentNpcRow"]
  pub unsafe fn set_current_npc_resident_npc_row(&mut self, value: isize) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_NPC_RESIDENT_NPC_ROW_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupplyResult {
  #[doc = "source-name: CurrentSatisfactionNpcRowId"]
  pub const CURRENT_SATISFACTION_NPC_ROW_ID_OFFSET: usize = 40;
  #[doc = "source-name: CurrentSatisfactionNpcRowId"]
  pub unsafe fn current_satisfaction_npc_row_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_SATISFACTION_NPC_ROW_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentSatisfactionNpcRowId"]
  pub unsafe fn set_current_satisfaction_npc_row_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_SATISFACTION_NPC_ROW_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupplyResult {
  #[doc = "source-name: IsAddonOpen"]
  pub const IS_ADDON_OPEN_OFFSET: usize = 46;
  #[doc = "source-name: IsAddonOpen"]
  pub unsafe fn is_addon_open(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_ADDON_OPEN_OFFSET).cast())
  }
  #[doc = "source-name: IsAddonOpen"]
  pub unsafe fn set_is_addon_open(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_ADDON_OPEN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupplyResult {
  #[doc = "source-name: IsRewardInitialized"]
  pub const IS_REWARD_INITIALIZED_OFFSET: usize = 45;
  #[doc = "source-name: IsRewardInitialized"]
  pub unsafe fn is_reward_initialized(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_REWARD_INITIALIZED_OFFSET).cast())
  }
  #[doc = "source-name: IsRewardInitialized"]
  pub unsafe fn set_is_reward_initialized(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_REWARD_INITIALIZED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupplyResult {
  #[doc = "source-name: RewardClaimed"]
  pub const REWARD_CLAIMED_OFFSET: usize = 47;
  #[doc = "source-name: RewardClaimed"]
  pub unsafe fn reward_claimed(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REWARD_CLAIMED_OFFSET).cast())
  }
  #[doc = "source-name: RewardClaimed"]
  pub unsafe fn set_reward_claimed(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REWARD_CLAIMED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupplyResult {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_satisfaction_supply_result_members::AgentSatisfactionSupplyResultVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_satisfaction_supply_result_members::AgentSatisfactionSupplyResultVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupplyResult {
  #[doc = "source-name: _rewardItemRows"]
  pub const _REWARD_ITEM_ROWS_OFFSET: usize = 128;
  #[doc = "source-name: _rewardItemRows"]
  pub unsafe fn _reward_item_rows(&self) -> [isize; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_REWARD_ITEM_ROWS_OFFSET).cast())
  }
  #[doc = "source-name: _rewardItemRows"]
  pub unsafe fn set__reward_item_rows(&mut self, value: [isize; 3]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_REWARD_ITEM_ROWS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupplyResult {
  #[doc = "source-name: _rewards"]
  pub const _REWARDS_OFFSET: usize = 92;
  #[doc = "source-name: _rewards"]
  pub unsafe fn _rewards(
    &self
  ) -> [crate::native::client::ui::agent::agent_satisfaction_supply_result_members::RewardDetail; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_REWARDS_OFFSET).cast())
  }
  #[doc = "source-name: _rewards"]
  pub unsafe fn set__rewards(
    &mut self,
    value: [crate::native::client::ui::agent::agent_satisfaction_supply_result_members::RewardDetail; 3]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_REWARDS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupplyResult {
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
impl AgentSatisfactionSupplyResult {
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
impl AgentSatisfactionSupplyResult {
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
impl AgentSatisfactionSupplyResult {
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
impl AgentSatisfactionSupplyResult {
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
