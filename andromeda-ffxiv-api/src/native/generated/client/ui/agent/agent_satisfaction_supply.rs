// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentSatisfactionSupply {
  pub __storage: [u8; 1272]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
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
impl AgentSatisfactionSupply {
  #[doc = "source-name: ClassJobId"]
  pub const CLASS_JOB_ID_OFFSET: usize = 94;
  #[doc = "source-name: ClassJobId"]
  pub unsafe fn class_job_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_JOB_ID_OFFSET).cast())
  }
  #[doc = "source-name: ClassJobId"]
  pub unsafe fn set_class_job_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CLASS_JOB_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: ClassJobLevel"]
  pub const CLASS_JOB_LEVEL_OFFSET: usize = 96;
  #[doc = "source-name: ClassJobLevel"]
  pub unsafe fn class_job_level(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_JOB_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: ClassJobLevel"]
  pub unsafe fn set_class_job_level(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CLASS_JOB_LEVEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: CrafterScripRows"]
  pub const CRAFTER_SCRIP_ROWS_OFFSET: usize = 1192;
  #[doc = "source-name: CrafterScripRows"]
  pub unsafe fn crafter_scrip_rows(&self) -> [isize; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CRAFTER_SCRIP_ROWS_OFFSET).cast())
  }
  #[doc = "source-name: CrafterScripRows"]
  pub unsafe fn set_crafter_scrip_rows(&mut self, value: [isize; 2]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CRAFTER_SCRIP_ROWS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: ENpcResidentRow"]
  pub const E_NPC_RESIDENT_ROW_OFFSET: usize = 312;
  #[doc = "source-name: ENpcResidentRow"]
  pub unsafe fn e_npc_resident_row(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::E_NPC_RESIDENT_ROW_OFFSET).cast())
  }
  #[doc = "source-name: ENpcResidentRow"]
  pub unsafe fn set_e_npc_resident_row(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::E_NPC_RESIDENT_ROW_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: FishingSpotRow"]
  pub const FISHING_SPOT_ROW_OFFSET: usize = 1224;
  #[doc = "source-name: FishingSpotRow"]
  pub unsafe fn fishing_spot_row(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FISHING_SPOT_ROW_OFFSET).cast())
  }
  #[doc = "source-name: FishingSpotRow"]
  pub unsafe fn set_fishing_spot_row(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FISHING_SPOT_ROW_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: GathererScripRows"]
  pub const GATHERER_SCRIP_ROWS_OFFSET: usize = 1208;
  #[doc = "source-name: GathererScripRows"]
  pub unsafe fn gatherer_scrip_rows(&self) -> [isize; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GATHERER_SCRIP_ROWS_OFFSET).cast())
  }
  #[doc = "source-name: GathererScripRows"]
  pub unsafe fn set_gatherer_scrip_rows(&mut self, value: [isize; 2]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GATHERER_SCRIP_ROWS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: GilRow"]
  pub const GIL_ROW_OFFSET: usize = 1184;
  #[doc = "source-name: GilRow"]
  pub unsafe fn gil_row(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GIL_ROW_OFFSET).cast())
  }
  #[doc = "source-name: GilRow"]
  pub unsafe fn set_gil_row(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GIL_ROW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: HaveExpRewards"]
  pub const HAVE_EXP_REWARDS_OFFSET: usize = 92;
  #[doc = "source-name: HaveExpRewards"]
  pub unsafe fn have_exp_rewards(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAVE_EXP_REWARDS_OFFSET).cast())
  }
  #[doc = "source-name: HaveExpRewards"]
  pub unsafe fn set_have_exp_rewards(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HAVE_EXP_REWARDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: ItemRewardRows1"]
  pub const ITEM_REWARD_ROWS1_OFFSET: usize = 1136;
  #[doc = "source-name: ItemRewardRows1"]
  pub unsafe fn item_reward_rows1(&self) -> [isize; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_REWARD_ROWS1_OFFSET).cast())
  }
  #[doc = "source-name: ItemRewardRows1"]
  pub unsafe fn set_item_reward_rows1(&mut self, value: [isize; 3]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ITEM_REWARD_ROWS1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: ItemRewardRows2"]
  pub const ITEM_REWARD_ROWS2_OFFSET: usize = 1160;
  #[doc = "source-name: ItemRewardRows2"]
  pub unsafe fn item_reward_rows2(&self) -> [isize; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_REWARD_ROWS2_OFFSET).cast())
  }
  #[doc = "source-name: ItemRewardRows2"]
  pub unsafe fn set_item_reward_rows2(&mut self, value: [isize; 3]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ITEM_REWARD_ROWS2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: NpcData"]
  pub const NPC_DATA_OFFSET: usize = 100;
  #[doc = "source-name: NpcData"]
  pub unsafe fn npc_data(&self) -> crate::native::client::game::satisfaction_supply_manager_members::NpcInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NPC_DATA_OFFSET).cast())
  }
  #[doc = "source-name: NpcData"]
  pub unsafe fn set_npc_data(
    &mut self,
    value: crate::native::client::game::satisfaction_supply_manager_members::NpcInfo
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NPC_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: NpcInfo"]
  pub const NPC_INFO_OFFSET: usize = 64;
  #[doc = "source-name: NpcInfo"]
  pub unsafe fn npc_info(
    &self
  ) -> crate::native::client::ui::agent::agent_satisfaction_supply_members::SatisfactionSupplyNpcInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NPC_INFO_OFFSET).cast())
  }
  #[doc = "source-name: NpcInfo"]
  pub unsafe fn set_npc_info(
    &mut self,
    value: crate::native::client::ui::agent::agent_satisfaction_supply_members::SatisfactionSupplyNpcInfo
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NPC_INFO_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: SpearfishingNotebookRow"]
  pub const SPEARFISHING_NOTEBOOK_ROW_OFFSET: usize = 1232;
  #[doc = "source-name: SpearfishingNotebookRow"]
  pub unsafe fn spearfishing_notebook_row(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SPEARFISHING_NOTEBOOK_ROW_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SpearfishingNotebookRow"]
  pub unsafe fn set_spearfishing_notebook_row(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SPEARFISHING_NOTEBOOK_ROW_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: TimeRemainingHours"]
  pub const TIME_REMAINING_HOURS_OFFSET: usize = 1256;
  #[doc = "source-name: TimeRemainingHours"]
  pub unsafe fn time_remaining_hours(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIME_REMAINING_HOURS_OFFSET).cast())
  }
  #[doc = "source-name: TimeRemainingHours"]
  pub unsafe fn set_time_remaining_hours(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TIME_REMAINING_HOURS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: TimeRemainingMinutes"]
  pub const TIME_REMAINING_MINUTES_OFFSET: usize = 1260;
  #[doc = "source-name: TimeRemainingMinutes"]
  pub unsafe fn time_remaining_minutes(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIME_REMAINING_MINUTES_OFFSET).cast())
  }
  #[doc = "source-name: TimeRemainingMinutes"]
  pub unsafe fn set_time_remaining_minutes(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TIME_REMAINING_MINUTES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_satisfaction_supply_members::AgentSatisfactionSupplyVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_satisfaction_supply_members::AgentSatisfactionSupplyVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: _crafterScripIds"]
  pub const _CRAFTER_SCRIP_IDS_OFFSET: usize = 1240;
  #[doc = "source-name: _crafterScripIds"]
  pub unsafe fn _crafter_scrip_ids(&self) -> [u32; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CRAFTER_SCRIP_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _crafterScripIds"]
  pub unsafe fn set__crafter_scrip_ids(&mut self, value: [u32; 2]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CRAFTER_SCRIP_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: _deliveryInfo"]
  pub const _DELIVERY_INFO_OFFSET: usize = 344;
  #[doc = "source-name: _deliveryInfo"]
  pub unsafe fn _delivery_info(
    &self
  ) -> [crate::native::client::ui::agent::agent_satisfaction_supply_members::DeliveryItemInfo; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DELIVERY_INFO_OFFSET).cast())
  }
  #[doc = "source-name: _deliveryInfo"]
  pub unsafe fn set__delivery_info(
    &mut self,
    value: [crate::native::client::ui::agent::agent_satisfaction_supply_members::DeliveryItemInfo; 3]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_DELIVERY_INFO_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: _gathererScripIds"]
  pub const _GATHERER_SCRIP_IDS_OFFSET: usize = 1248;
  #[doc = "source-name: _gathererScripIds"]
  pub unsafe fn _gatherer_scrip_ids(&self) -> [u32; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_GATHERER_SCRIP_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _gathererScripIds"]
  pub unsafe fn set__gatherer_scrip_ids(&mut self, value: [u32; 2]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_GATHERER_SCRIP_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: _itemRows"]
  pub const _ITEM_ROWS_OFFSET: usize = 320;
  #[doc = "source-name: _itemRows"]
  pub unsafe fn _item_rows(&self) -> [isize; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEM_ROWS_OFFSET).cast())
  }
  #[doc = "source-name: _itemRows"]
  pub unsafe fn set__item_rows(&mut self, value: [isize; 3]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEM_ROWS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 128;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(&self) -> [crate::native::client::ui::agent::agent_satisfaction_supply_members::ItemInfo; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(
    &mut self,
    value: [crate::native::client::ui::agent::agent_satisfaction_supply_members::ItemInfo; 3]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentSatisfactionSupply {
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
impl AgentSatisfactionSupply {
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
impl AgentSatisfactionSupply {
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
impl AgentSatisfactionSupply {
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
impl AgentSatisfactionSupply {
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
