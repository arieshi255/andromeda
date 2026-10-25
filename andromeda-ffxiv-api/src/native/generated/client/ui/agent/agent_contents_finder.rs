// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentContentsFinder {
  pub __storage: [u8; 9304]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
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
impl AgentContentsFinder {
  #[doc = "source-name: ContentList"]
  pub const CONTENT_LIST_OFFSET: usize = 7832;
  #[doc = "source-name: ContentList"]
  pub unsafe fn content_list(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_contents
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_LIST_OFFSET).cast())
  }
  #[doc = "source-name: ContentList"]
  pub unsafe fn set_content_list(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_contents
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONTENT_LIST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: CurrentTimestamp"]
  pub const CURRENT_TIMESTAMP_OFFSET: usize = 9176;
  #[doc = "source-name: CurrentTimestamp"]
  pub unsafe fn current_timestamp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_TIMESTAMP_OFFSET).cast())
  }
  #[doc = "source-name: CurrentTimestamp"]
  pub unsafe fn set_current_timestamp(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_TIMESTAMP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: DetailsChanged"]
  pub const DETAILS_CHANGED_OFFSET: usize = 9199;
  #[doc = "source-name: DetailsChanged"]
  pub unsafe fn details_changed(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DETAILS_CHANGED_OFFSET).cast())
  }
  #[doc = "source-name: DetailsChanged"]
  pub unsafe fn set_details_changed(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DETAILS_CHANGED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: DutyPenaltyMinutes"]
  pub const DUTY_PENALTY_MINUTES_OFFSET: usize = 9116;
  #[doc = "source-name: DutyPenaltyMinutes"]
  pub unsafe fn duty_penalty_minutes(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DUTY_PENALTY_MINUTES_OFFSET).cast())
  }
  #[doc = "source-name: DutyPenaltyMinutes"]
  pub unsafe fn set_duty_penalty_minutes(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DUTY_PENALTY_MINUTES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: HasRouletteSelected"]
  pub const HAS_ROULETTE_SELECTED_OFFSET: usize = 7897;
  #[doc = "source-name: HasRouletteSelected"]
  pub unsafe fn has_roulette_selected(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAS_ROULETTE_SELECTED_OFFSET).cast())
  }
  #[doc = "source-name: HasRouletteSelected"]
  pub unsafe fn set_has_roulette_selected(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HAS_ROULETTE_SELECTED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: InterfaceSub"]
  pub const INTERFACE_SUB_OFFSET: usize = 40;
  #[doc = "source-name: InterfaceSub"]
  pub unsafe fn interface_sub(&self) -> crate::native::client::ui::agent::AgentContentsFinderInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INTERFACE_SUB_OFFSET).cast())
  }
  #[doc = "source-name: InterfaceSub"]
  pub unsafe fn set_interface_sub(&mut self, value: crate::native::client::ui::agent::AgentContentsFinderInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INTERFACE_SUB_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: ListChanged"]
  pub const LIST_CHANGED_OFFSET: usize = 9198;
  #[doc = "source-name: ListChanged"]
  pub unsafe fn list_changed(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIST_CHANGED_OFFSET).cast())
  }
  #[doc = "source-name: ListChanged"]
  pub unsafe fn set_list_changed(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LIST_CHANGED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: NumCollectedRewards"]
  pub const NUM_COLLECTED_REWARDS_OFFSET: usize = 7896;
  #[doc = "source-name: NumCollectedRewards"]
  pub unsafe fn num_collected_rewards(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUM_COLLECTED_REWARDS_OFFSET).cast())
  }
  #[doc = "source-name: NumCollectedRewards"]
  pub unsafe fn set_num_collected_rewards(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NUM_COLLECTED_REWARDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: RecruitingParties"]
  pub const RECRUITING_PARTIES_OFFSET: usize = 9184;
  #[doc = "source-name: RecruitingParties"]
  pub unsafe fn recruiting_parties(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECRUITING_PARTIES_OFFSET).cast())
  }
  #[doc = "source-name: RecruitingParties"]
  pub unsafe fn set_recruiting_parties(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RECRUITING_PARTIES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: RewardContextMenuHandler"]
  pub const REWARD_CONTEXT_MENU_HANDLER_OFFSET: usize = 7792;
  #[doc = "source-name: RewardContextMenuHandler"]
  pub unsafe fn reward_context_menu_handler(
    &self
  ) -> crate::native::client::ui::agent::agent_contents_finder_members::RewardContextMenuEventHandler {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::REWARD_CONTEXT_MENU_HANDLER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RewardContextMenuHandler"]
  pub unsafe fn set_reward_context_menu_handler(
    &mut self,
    value: crate::native::client::ui::agent::agent_contents_finder_members::RewardContextMenuEventHandler
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REWARD_CONTEXT_MENU_HANDLER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: RewardSub"]
  pub const REWARD_SUB_OFFSET: usize = 2216;
  #[doc = "source-name: RewardSub"]
  pub unsafe fn reward_sub(&self) -> crate::native::client::ui::agent::AgentContentsFinderReward {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REWARD_SUB_OFFSET).cast())
  }
  #[doc = "source-name: RewardSub"]
  pub unsafe fn set_reward_sub(&mut self, value: crate::native::client::ui::agent::AgentContentsFinderReward) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::REWARD_SUB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: SelectedContent"]
  pub const SELECTED_CONTENT_OFFSET: usize = 7856;
  #[doc = "source-name: SelectedContent"]
  pub unsafe fn selected_content(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_contentsid {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_CONTENT_OFFSET).cast())
  }
  #[doc = "source-name: SelectedContent"]
  pub unsafe fn set_selected_content(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_contentsid
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_CONTENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: SelectedDuty"]
  pub const SELECTED_DUTY_OFFSET: usize = 7880;
  #[doc = "source-name: SelectedDuty"]
  pub unsafe fn selected_duty(&self) -> crate::native::client::ui::agent::ContentsId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_DUTY_OFFSET).cast())
  }
  #[doc = "source-name: SelectedDuty"]
  pub unsafe fn set_selected_duty(&mut self, value: crate::native::client::ui::agent::ContentsId) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SELECTED_DUTY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: SelectedTab"]
  pub const SELECTED_TAB_OFFSET: usize = 9188;
  #[doc = "source-name: SelectedTab"]
  pub unsafe fn selected_tab(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SELECTED_TAB_OFFSET).cast())
  }
  #[doc = "source-name: SelectedTab"]
  pub unsafe fn set_selected_tab(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SELECTED_TAB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: TabChanged"]
  pub const TAB_CHANGED_OFFSET: usize = 9197;
  #[doc = "source-name: TabChanged"]
  pub unsafe fn tab_changed(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TAB_CHANGED_OFFSET).cast())
  }
  #[doc = "source-name: TabChanged"]
  pub unsafe fn set_tab_changed(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TAB_CHANGED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: TimeCountSoundData"]
  pub const TIME_COUNT_SOUND_DATA_OFFSET: usize = 9136;
  #[doc = "source-name: TimeCountSoundData"]
  pub unsafe fn time_count_sound_data(&self) -> *mut crate::native::client::sound::SoundData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIME_COUNT_SOUND_DATA_OFFSET).cast())
  }
  #[doc = "source-name: TimeCountSoundData"]
  pub unsafe fn set_time_count_sound_data(&mut self, value: *mut crate::native::client::sound::SoundData) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TIME_COUNT_SOUND_DATA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: TimeCountSoundDataPad"]
  pub const TIME_COUNT_SOUND_DATA_PAD_OFFSET: usize = 9128;
  #[doc = "source-name: TimeCountSoundDataPad"]
  pub unsafe fn time_count_sound_data_pad(&self) -> *mut crate::native::client::sound::SoundData {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TIME_COUNT_SOUND_DATA_PAD_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TimeCountSoundDataPad"]
  pub unsafe fn set_time_count_sound_data_pad(&mut self, value: *mut crate::native::client::sound::SoundData) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TIME_COUNT_SOUND_DATA_PAD_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: UIModule"]
  pub const UI_MODULE_OFFSET: usize = 7960;
  #[doc = "source-name: UIModule"]
  pub unsafe fn ui_module(&self) -> *mut crate::native::client::ui::UIModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UI_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: UIModule"]
  pub unsafe fn set_ui_module(&mut self, value: *mut crate::native::client::ui::UIModule) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UI_MODULE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: UnkPenaltyMinutes"]
  pub const UNK_PENALTY_MINUTES_OFFSET: usize = 9120;
  #[doc = "source-name: UnkPenaltyMinutes"]
  pub unsafe fn unk_penalty_minutes(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_PENALTY_MINUTES_OFFSET).cast())
  }
  #[doc = "source-name: UnkPenaltyMinutes"]
  pub unsafe fn set_unk_penalty_minutes(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_PENALTY_MINUTES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_contents_finder_members::AgentContentsFinderVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_contents_finder_members::AgentContentsFinderVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: _contentRouletteRoleBonuses"]
  pub const _CONTENT_ROULETTE_ROLE_BONUSES_OFFSET: usize = 9105;
  #[doc = "source-name: _contentRouletteRoleBonuses"]
  pub unsafe fn _content_roulette_role_bonuses(&self) -> [crate::native::client::ui::agent::ContentsRouletteRole; 11] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_CONTENT_ROULETTE_ROLE_BONUSES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _contentRouletteRoleBonuses"]
  pub unsafe fn set__content_roulette_role_bonuses(
    &mut self,
    value: [crate::native::client::ui::agent::ContentsRouletteRole; 11]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_CONTENT_ROULETTE_ROLE_BONUSES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
  #[doc = "source-name: _strings"]
  pub const _STRINGS_OFFSET: usize = 7976;
  #[doc = "source-name: _strings"]
  pub unsafe fn _strings(&self) -> [crate::native::client::system::string::Utf8String; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_STRINGS_OFFSET).cast())
  }
  #[doc = "source-name: _strings"]
  pub unsafe fn set__strings(&mut self, value: [crate::native::client::system::string::Utf8String; 10]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_STRINGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentContentsFinder {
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
impl AgentContentsFinder {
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
impl AgentContentsFinder {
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
impl AgentContentsFinder {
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
impl AgentContentsFinder {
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
#[repr(C, align(8))]
pub struct AgentContentsFinderReward {
  #[doc = "source-name: NormalItems"]
  pub normal_items: crate::native::client::ui::agent::agent_contents_finder_reward_members::RewardWrap,
  #[doc = "source-name: _unkItems"]
  pub _unk_items: [crate::native::client::game::InventoryItem; 5],
  #[doc = "source-name: BonusItems"]
  pub bonus_items: crate::native::client::ui::agent::agent_contents_finder_reward_members::RewardWrap,
  #[doc = "source-name: UnkItemsWrap"]
  pub unk_items_wrap: crate::native::client::ui::agent::agent_contents_finder_reward_members::RewardWrap,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: ItemSheet"]
  pub item_sheet: *mut crate::native::common::component::excel::ExcelSheet,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: AgentInterface"]
  pub agent_interface: *mut crate::native::client::ui::agent::AgentInterface,
  #[doc = "source-name: EventKind"]
  pub event_kind: u64,
  #[doc = "source-name: _normalRewards"]
  pub _normal_rewards: [crate::native::client::ui::agent::agent_contents_finder_reward_members::ItemWrap; 7],
  #[doc = "source-name: _unkRewards"]
  pub _unk_rewards: [crate::native::client::ui::agent::agent_contents_finder_reward_members::ItemWrap; 5],
  #[doc = "source-name: _bonusRewards"]
  pub _bonus_rewards: [crate::native::client::ui::agent::agent_contents_finder_reward_members::ItemWrap; 5],
  #[doc = "source-name: _itemRewards"]
  pub _item_rewards: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_inventoryitem; 16],
  pub __pad_2: [u8; 8],
  #[doc = "source-name: ItemRewardCount"]
  pub item_reward_count: u32,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Contents {
  #[doc = "source-name: RequiredLevel"]
  pub required_level: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Id"]
  pub id: crate::native::client::ui::agent::ContentsId,
  pub __tail: [u8; 24]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ContentsId {
  #[doc = "source-name: ContentType"]
  pub content_type: crate::native::client::ui::agent::ContentsType,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: Id"]
  pub id: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ContentsRouletteRole(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsRouletteRole {
  #[doc = "source-name: Dps"]
  pub const DPS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsRouletteRole {
  #[doc = "source-name: Healer"]
  pub const HEALER: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsRouletteRole {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsRouletteRole {
  #[doc = "source-name: Tank"]
  pub const TANK: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsRouletteRole {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ContentsType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsType {
  #[doc = "source-name: Regular"]
  pub const REGULAR: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsType {
  #[doc = "source-name: Roulette"]
  pub const ROULETTE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentsType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentContentsFinder {
  /// source-name: OpenRegularDuty
  /// Generated native callable for OpenRegularDuty.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_regular_duty_7c2a98b847<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    contents_finder_condition: u32,
    hide_if_shown: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7c2a98b847e0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, contents_finder_condition, hide_if_shown) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentContentsFinder {
  /// source-name: OpenRouletteDuty
  /// Generated native callable for OpenRouletteDuty.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_roulette_duty_dcb4a7d822<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    roulette: u8,
    hide_if_shown: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_dcb4a7d8220d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, roulette, hide_if_shown) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentContentsFinder {
  /// source-name: Refresh
  /// Generated native callable for Refresh.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn refresh_dee50e72f7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_dee50e72f715>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentContentsFinder {
  /// source-name: UpdateAddon
  /// Generated native callable for UpdateAddon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_addon_6070050b67<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6070050b67c8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}