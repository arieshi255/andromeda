// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentHUD {
  pub __storage: [u8; 20168]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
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
impl AgentHUD {
  #[doc = "source-name: CastBarAddonId"]
  pub const CAST_BAR_ADDON_ID_OFFSET: usize = 3056;
  #[doc = "source-name: CastBarAddonId"]
  pub unsafe fn cast_bar_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAST_BAR_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: CastBarAddonId"]
  pub unsafe fn set_cast_bar_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAST_BAR_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: ChangeEventInterface"]
  pub const CHANGE_EVENT_INTERFACE_OFFSET: usize = 40;
  #[doc = "source-name: ChangeEventInterface"]
  pub unsafe fn change_event_interface(
    &self
  ) -> crate::native::common::configuration::config_base_members::ChangeEventInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHANGE_EVENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: ChangeEventInterface"]
  pub unsafe fn set_change_event_interface(
    &mut self,
    value: crate::native::common::configuration::config_base_members::ChangeEventInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHANGE_EVENT_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: CharacterClassJobId"]
  pub const CHARACTER_CLASS_JOB_ID_OFFSET: usize = 13868;
  #[doc = "source-name: CharacterClassJobId"]
  pub unsafe fn character_class_job_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARACTER_CLASS_JOB_ID_OFFSET).cast())
  }
  #[doc = "source-name: CharacterClassJobId"]
  pub unsafe fn set_character_class_job_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARACTER_CLASS_JOB_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: CompanionSummonTimer"]
  pub const COMPANION_SUMMON_TIMER_OFFSET: usize = 3588;
  #[doc = "source-name: CompanionSummonTimer"]
  pub unsafe fn companion_summon_timer(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPANION_SUMMON_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: CompanionSummonTimer"]
  pub unsafe fn set_companion_summon_timer(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COMPANION_SUMMON_TIMER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: CurrentBattleCharaTargetLevel"]
  pub const CURRENT_BATTLE_CHARA_TARGET_LEVEL_OFFSET: usize = 3116;
  #[doc = "source-name: CurrentBattleCharaTargetLevel"]
  pub unsafe fn current_battle_chara_target_level(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_BATTLE_CHARA_TARGET_LEVEL_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentBattleCharaTargetLevel"]
  pub unsafe fn set_current_battle_chara_target_level(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_BATTLE_CHARA_TARGET_LEVEL_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: CurrentTargetId"]
  pub const CURRENT_TARGET_ID_OFFSET: usize = 3088;
  #[doc = "source-name: CurrentTargetId"]
  pub unsafe fn current_target_id(&self) -> crate::native::client::game::object::GameObjectId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_TARGET_ID_OFFSET).cast())
  }
  #[doc = "source-name: CurrentTargetId"]
  pub unsafe fn set_current_target_id(&mut self, value: crate::native::client::game::object::GameObjectId) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_TARGET_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: ExpClassJobId"]
  pub const EXP_CLASS_JOB_ID_OFFSET: usize = 13884;
  #[doc = "source-name: ExpClassJobId"]
  pub unsafe fn exp_class_job_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXP_CLASS_JOB_ID_OFFSET).cast())
  }
  #[doc = "source-name: ExpClassJobId"]
  pub unsafe fn set_exp_class_job_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXP_CLASS_JOB_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: ExpContentLevel"]
  pub const EXP_CONTENT_LEVEL_OFFSET: usize = 13890;
  #[doc = "source-name: ExpContentLevel"]
  pub unsafe fn exp_content_level(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXP_CONTENT_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: ExpContentLevel"]
  pub unsafe fn set_exp_content_level(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXP_CONTENT_LEVEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: ExpCurrentExperience"]
  pub const EXP_CURRENT_EXPERIENCE_OFFSET: usize = 13856;
  #[doc = "source-name: ExpCurrentExperience"]
  pub unsafe fn exp_current_experience(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXP_CURRENT_EXPERIENCE_OFFSET).cast())
  }
  #[doc = "source-name: ExpCurrentExperience"]
  pub unsafe fn set_exp_current_experience(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXP_CURRENT_EXPERIENCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: ExpFlags"]
  pub const EXP_FLAGS_OFFSET: usize = 13892;
  #[doc = "source-name: ExpFlags"]
  pub unsafe fn exp_flags(&self) -> crate::native::client::ui::agent::AgentHudExpFlag {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXP_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: ExpFlags"]
  pub unsafe fn set_exp_flags(&mut self, value: crate::native::client::ui::agent::AgentHudExpFlag) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EXP_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: ExpLevel"]
  pub const EXP_LEVEL_OFFSET: usize = 13888;
  #[doc = "source-name: ExpLevel"]
  pub unsafe fn exp_level(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXP_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: ExpLevel"]
  pub unsafe fn set_exp_level(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EXP_LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: ExpNeededExperience"]
  pub const EXP_NEEDED_EXPERIENCE_OFFSET: usize = 13860;
  #[doc = "source-name: ExpNeededExperience"]
  pub unsafe fn exp_needed_experience(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXP_NEEDED_EXPERIENCE_OFFSET).cast())
  }
  #[doc = "source-name: ExpNeededExperience"]
  pub unsafe fn set_exp_needed_experience(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXP_NEEDED_EXPERIENCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: ExpRestedExperience"]
  pub const EXP_RESTED_EXPERIENCE_OFFSET: usize = 13864;
  #[doc = "source-name: ExpRestedExperience"]
  pub unsafe fn exp_rested_experience(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXP_RESTED_EXPERIENCE_OFFSET).cast())
  }
  #[doc = "source-name: ExpRestedExperience"]
  pub unsafe fn set_exp_rested_experience(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXP_RESTED_EXPERIENCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: MapMarkerPtrs"]
  pub const MAP_MARKER_PTRS_OFFSET: usize = 19272;
  #[doc = "source-name: MapMarkerPtrs"]
  pub unsafe fn map_marker_ptrs(&self) -> crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_ui_mapmarkerdata{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_MARKER_PTRS_OFFSET).cast())
  }
  #[doc = "source-name: MapMarkerPtrs"]
  pub unsafe fn set_map_marker_ptrs(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_ui_mapmarkerdata
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAP_MARKER_PTRS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: MapMarkers"]
  pub const MAP_MARKERS_OFFSET: usize = 19248;
  #[doc = "source-name: MapMarkers"]
  pub unsafe fn map_markers(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_mapmarkerdata {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_MARKERS_OFFSET).cast())
  }
  #[doc = "source-name: MapMarkers"]
  pub unsafe fn set_map_markers(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_mapmarkerdata
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAP_MARKERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: PartyMemberCount"]
  pub const PARTY_MEMBER_COUNT_OFFSET: usize = 5212;
  #[doc = "source-name: PartyMemberCount"]
  pub unsafe fn party_member_count(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARTY_MEMBER_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: PartyMemberCount"]
  pub unsafe fn set_party_member_count(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PARTY_MEMBER_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: PartyTitleAddonId"]
  pub const PARTY_TITLE_ADDON_ID_OFFSET: usize = 5220;
  #[doc = "source-name: PartyTitleAddonId"]
  pub unsafe fn party_title_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PARTY_TITLE_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: PartyTitleAddonId"]
  pub unsafe fn set_party_title_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PARTY_TITLE_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: RaidGroupSize"]
  pub const RAID_GROUP_SIZE_OFFSET: usize = 5384;
  #[doc = "source-name: RaidGroupSize"]
  pub unsafe fn raid_group_size(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RAID_GROUP_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: RaidGroupSize"]
  pub unsafe fn set_raid_group_size(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RAID_GROUP_SIZE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: Status"]
  pub const STATUS_OFFSET: usize = 96;
  #[doc = "source-name: Status"]
  pub unsafe fn status(&self) -> *mut crate::native::client::ui::agent::HudStatus {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATUS_OFFSET).cast())
  }
  #[doc = "source-name: Status"]
  pub unsafe fn set_status(&mut self, value: *mut crate::native::client::ui::agent::HudStatus) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATUS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: SystemMenuAddonId"]
  pub const SYSTEM_MENU_ADDON_ID_OFFSET: usize = 360;
  #[doc = "source-name: SystemMenuAddonId"]
  pub unsafe fn system_menu_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SYSTEM_MENU_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: SystemMenuAddonId"]
  pub unsafe fn set_system_menu_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SYSTEM_MENU_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: SystemMenuEntryCount"]
  pub const SYSTEM_MENU_ENTRY_COUNT_OFFSET: usize = 356;
  #[doc = "source-name: SystemMenuEntryCount"]
  pub unsafe fn system_menu_entry_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SYSTEM_MENU_ENTRY_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: SystemMenuEntryCount"]
  pub unsafe fn set_system_menu_entry_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SYSTEM_MENU_ENTRY_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: TargetCounter"]
  pub const TARGET_COUNTER_OFFSET: usize = 3096;
  #[doc = "source-name: TargetCounter"]
  pub unsafe fn target_counter(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_COUNTER_OFFSET).cast())
  }
  #[doc = "source-name: TargetCounter"]
  pub unsafe fn set_target_counter(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_COUNTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: TargetPartyMemberId"]
  pub const TARGET_PARTY_MEMBER_ID_OFFSET: usize = 3104;
  #[doc = "source-name: TargetPartyMemberId"]
  pub unsafe fn target_party_member_id(&self) -> crate::native::client::game::object::GameObjectId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_PARTY_MEMBER_ID_OFFSET).cast())
  }
  #[doc = "source-name: TargetPartyMemberId"]
  pub unsafe fn set_target_party_member_id(&mut self, value: crate::native::client::game::object::GameObjectId) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_PARTY_MEMBER_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: TargetSwitchToSelfCounter"]
  pub const TARGET_SWITCH_TO_SELF_COUNTER_OFFSET: usize = 3112;
  #[doc = "source-name: TargetSwitchToSelfCounter"]
  pub unsafe fn target_switch_to_self_counter(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TARGET_SWITCH_TO_SELF_COUNTER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TargetSwitchToSelfCounter"]
  pub unsafe fn set_target_switch_to_self_counter(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TARGET_SWITCH_TO_SELF_COUNTER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_hud_members::AgentHUDVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_hud_members::AgentHUDVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: _hudPartyMemberEnmity"]
  pub const _HUD_PARTY_MEMBER_ENMITY_OFFSET: usize = 5404;
  #[doc = "source-name: _hudPartyMemberEnmity"]
  pub unsafe fn _hud_party_member_enmity(&self) -> [crate::native::client::ui::agent::HudPartyMemberEnmity; 10] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_HUD_PARTY_MEMBER_ENMITY_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _hudPartyMemberEnmity"]
  pub unsafe fn set__hud_party_member_enmity(
    &mut self,
    value: [crate::native::client::ui::agent::HudPartyMemberEnmity; 10]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_HUD_PARTY_MEMBER_ENMITY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: _hudPartyMemberEnmityPtrs"]
  pub const _HUD_PARTY_MEMBER_ENMITY_PTRS_OFFSET: usize = 5528;
  #[doc = "source-name: _hudPartyMemberEnmityPtrs"]
  pub unsafe fn _hud_party_member_enmity_ptrs(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_agent_hudpartymemberenmity; 10] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_HUD_PARTY_MEMBER_ENMITY_PTRS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _hudPartyMemberEnmityPtrs"]
  pub unsafe fn set__hud_party_member_enmity_ptrs(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_ui_agent_hudpartymemberenmity; 10]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_HUD_PARTY_MEMBER_ENMITY_PTRS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: _partyMembers"]
  pub const _PARTY_MEMBERS_OFFSET: usize = 3600;
  #[doc = "source-name: _partyMembers"]
  pub unsafe fn _party_members(&self) -> [crate::native::client::ui::agent::HudPartyMember; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PARTY_MEMBERS_OFFSET).cast())
  }
  #[doc = "source-name: _partyMembers"]
  pub unsafe fn set__party_members(&mut self, value: [crate::native::client::ui::agent::HudPartyMember; 10]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PARTY_MEMBERS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: _queuedBattleTalks"]
  pub const _QUEUED_BATTLE_TALKS_OFFSET: usize = 13904;
  #[doc = "source-name: _queuedBattleTalks"]
  pub unsafe fn _queued_battle_talks(&self) -> [crate::native::client::ui::agent::HudQueuedBattleTalk; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_QUEUED_BATTLE_TALKS_OFFSET).cast())
  }
  #[doc = "source-name: _queuedBattleTalks"]
  pub unsafe fn set__queued_battle_talks(
    &mut self,
    value: [crate::native::client::ui::agent::HudQueuedBattleTalk; 16]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_QUEUED_BATTLE_TALKS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: _raidMemberIds"]
  pub const _RAID_MEMBER_IDS_OFFSET: usize = 5224;
  #[doc = "source-name: _raidMemberIds"]
  pub unsafe fn _raid_member_ids(&self) -> [u32; 40] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_RAID_MEMBER_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _raidMemberIds"]
  pub unsafe fn set__raid_member_ids(&mut self, value: [u32; 40]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_RAID_MEMBER_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: _systemMenuCommandIds"]
  pub const _SYSTEM_MENU_COMMAND_IDS_OFFSET: usize = 272;
  #[doc = "source-name: _systemMenuCommandIds"]
  pub unsafe fn _system_menu_command_ids(&self) -> [i32; 20] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_SYSTEM_MENU_COMMAND_IDS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _systemMenuCommandIds"]
  pub unsafe fn set__system_menu_command_ids(&mut self, value: [i32; 20]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_SYSTEM_MENU_COMMAND_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: _systemMenuStrings"]
  pub const _SYSTEM_MENU_STRINGS_OFFSET: usize = 976;
  #[doc = "source-name: _systemMenuStrings"]
  pub unsafe fn _system_menu_strings(&self) -> [crate::native::client::system::string::Utf8String; 20] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SYSTEM_MENU_STRINGS_OFFSET).cast())
  }
  #[doc = "source-name: _systemMenuStrings"]
  pub unsafe fn set__system_menu_strings(&mut self, value: [crate::native::client::system::string::Utf8String; 20]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_SYSTEM_MENU_STRINGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: _targetInfoBuffTimeRemainingCache"]
  pub const _TARGET_INFO_BUFF_TIME_REMAINING_CACHE_OFFSET: usize = 13456;
  #[doc = "source-name: _targetInfoBuffTimeRemainingCache"]
  pub unsafe fn _target_info_buff_time_remaining_cache(
    &self
  ) -> [crate::native::client::ui::agent::HudTargetInfoBuffTimeRemainingCacheEntry; 30] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_TARGET_INFO_BUFF_TIME_REMAINING_CACHE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _targetInfoBuffTimeRemainingCache"]
  pub unsafe fn set__target_info_buff_time_remaining_cache(
    &mut self,
    value: [crate::native::client::ui::agent::HudTargetInfoBuffTimeRemainingCacheEntry; 30]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_TARGET_INFO_BUFF_TIME_REMAINING_CACHE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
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
impl AgentHUD {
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
impl AgentHUD {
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
impl AgentHUD {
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
impl AgentHUD {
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
impl AgentHUD {
  #[doc = "source-name: ChangeEventInterface.NextInterface"]
  pub const BASE_CHANGE_EVENT_INTERFACE_NEXT_INTERFACE_OFFSET: usize = 48;
  #[doc = "source-name: ChangeEventInterface.NextInterface"]
  pub unsafe fn base_change_event_interface_next_interface_ptr(
    &self
  ) -> *const *mut crate::native::common::configuration::config_base_members::ChangeEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_NEXT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: ChangeEventInterface.Owner"]
  pub const BASE_CHANGE_EVENT_INTERFACE_OWNER_OFFSET: usize = 56;
  #[doc = "source-name: ChangeEventInterface.Owner"]
  pub unsafe fn base_change_event_interface_owner_ptr(
    &self
  ) -> *const *mut crate::native::common::configuration::ConfigBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_OWNER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHUD {
  #[doc = "source-name: ChangeEventInterface.VirtualTable"]
  pub const BASE_CHANGE_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 40;
  #[doc = "source-name: ChangeEventInterface.VirtualTable"]  pub unsafe fn base_change_event_interface_virtual_table_ptr(&self) -> *const *mut crate::native::common::configuration::config_base_members::change_event_interface_members::ChangeEventInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CHANGE_EVENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AgentHudExpFlag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHudExpFlag {
  #[doc = "source-name: ExpLocked"]
  pub const EXP_LOCKED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHudExpFlag {
  #[doc = "source-name: InEureka"]
  pub const IN_EUREKA: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHudExpFlag {
  #[doc = "source-name: InOccultCrescent"]
  pub const IN_OCCULT_CRESCENT: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHudExpFlag {
  #[doc = "source-name: MaxLevel"]
  pub const MAX_LEVEL: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHudExpFlag {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHudExpFlag {
  #[doc = "source-name: Synced"]
  pub const SYNCED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHudExpFlag {
  #[doc = "source-name: Unk1"]
  pub const UNK1: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentHudExpFlag {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HudPartyMember {
  #[doc = "source-name: Object"]
  pub object: *mut crate::native::client::game::character::BattleChara,
  #[doc = "source-name: Name"]
  pub name: *const core::ffi::c_char,
  #[doc = "source-name: ContentId"]
  pub content_id: u64,
  #[doc = "source-name: EntityId"]
  pub entity_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Index"]
  pub index: u8,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct HudPartyMemberEnmity {
  #[doc = "source-name: EntityId"]
  pub entity_id: u32,
  #[doc = "source-name: Enmity"]
  pub enmity: i32,
  #[doc = "source-name: Index"]
  pub index: i16,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HudQueuedBattleTalk {
  #[doc = "source-name: IsPending"]
  pub is_pending: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: Style"]
  pub style: u8,
  pub __pad_1: [u8; 5],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Text"]
  pub text: crate::native::client::system::string::Utf8String,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: Image"]
  pub image: u32,
  #[doc = "source-name: Sound"]
  pub sound: i32,
  #[doc = "source-name: EntityId"]
  pub entity_id: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HudStatus {
  #[doc = "source-name: _DisplayedStatus"]
  pub _displayed_status: [crate::native::client::ui::agent::hud_status_members::DisplayStatus; 30],
  #[doc = "source-name: _StatusIds"]
  pub _status_ids: [u32; 30],
  #[doc = "source-name: _StatusCustomAddonIds"]
  pub _status_custom_addon_ids: [u16; 4],
  #[doc = "source-name: UiModuleInterface"]
  pub ui_module_interface: *mut crate::native::client::ui::UIModuleInterface,
  #[doc = "source-name: AgentHUD"]
  pub agent_hud: *mut crate::native::client::ui::agent::AgentHUD,
  #[doc = "source-name: AddonId"]
  pub addon_id: u16,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct HudTargetInfoBuffTimeRemainingCacheEntry {
  #[doc = "source-name: Icon"]
  pub icon: u32,
  #[doc = "source-name: TimeRemaining"]
  pub time_remaining: u32,
  #[doc = "source-name: Unk8"]
  pub unk8: u8,
  #[doc = "source-name: HasTimeRemaining"]
  pub has_time_remaining: u8,
  #[doc = "source-name: UnkA"]
  pub unk_a: u8,
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MainCommandOperation(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MainCommandOperation {
  #[doc = "source-name: ExecuteMainCommand"]
  pub const EXECUTE_MAIN_COMMAND: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MainCommandOperation {
  #[doc = "source-name: OpenSystemMenu"]
  pub const OPEN_SYSTEM_MENU: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MainCommandOperation {
  #[doc = "source-name: SetCategoryNames"]
  pub const SET_CATEGORY_NAMES: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MainCommandOperation {
  #[doc = "source-name: SetCategoryPatchMarks"]
  pub const SET_CATEGORY_PATCH_MARKS: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MainCommandOperation {
  #[doc = "source-name: SetMainCommandEnabledState"]
  pub const SET_MAIN_COMMAND_ENABLED_STATE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MainCommandOperation {
  #[doc = "source-name: SetVisibility"]
  pub const SET_VISIBILITY: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MainCommandOperation {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentHUD {
  /// source-name: IsMainCommandEnabled
  /// Generated native callable for IsMainCommandEnabled.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_main_command_enabled_718da1d2bb<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    main_command_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_718da1d2bbb7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, main_command_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentHUD {
  /// source-name: OpenContextMenuFromPartyAddon
  /// Generated native callable for OpenContextMenuFromPartyAddon.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_context_menu_from_party_addon_a48b37b06f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    owner_addon_id: i32,
    hud_party_member_index: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a48b37b06faa>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, owner_addon_id, hud_party_member_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentHUD {
  /// source-name: OpenContextMenuFromTarget
  /// Generated native callable for OpenContextMenuFromTarget.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_context_menu_from_target_aacb4601ad<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    game_object: *mut crate::native::client::game::object::GameObject
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_aacb4601ad9f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::object::GameObject
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, game_object) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentHUD {
  /// source-name: OpenSystemMenu
  /// Generated native callable for OpenSystemMenu.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_system_menu_dc7d6f32d1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    atk_value_args: *mut crate::native::component::gui::AtkValue,
    menu_size: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_dc7d6f32d194>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkValue,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, atk_value_args, menu_size) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentHUD {
  /// source-name: SetMainCommandEnabledState
  /// Generated native callable for SetMainCommandEnabledState.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_main_command_enabled_state_273c61f2c7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    main_command_id: u32,
    enabled: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_273c61f2c77b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, main_command_id, enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentHUD {
  /// source-name: UpdateExp
  /// Generated native callable for UpdateExp.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_exp_d0184880ff<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    exp_number_array: *mut crate::native::component::gui::NumberArrayData,
    exp_string_array: *mut crate::native::component::gui::StringArrayData,
    character_string_array: *mut crate::native::component::gui::StringArrayData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d0184880ff51>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::NumberArrayData,
        *mut crate::native::component::gui::StringArrayData,
        *mut crate::native::component::gui::StringArrayData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          exp_number_array,
          exp_string_array,
          character_string_array
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentHUD {
  /// source-name: UpdateStatusDisplay
  /// Generated native callable for UpdateStatusDisplay.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_status_display_d3576da406<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    display_status: *mut crate::native::client::ui::agent::hud_status_members::DisplayStatus,
    string_array: *mut crate::native::component::gui::StringArrayData,
    string_array_index: i32,
    icon_id: i32,
    remaining_time: i32,
    unk_crafter_status: u8,
    is_permanent: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d3576da40654>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::agent::hud_status_members::DisplayStatus,
        *mut crate::native::component::gui::StringArrayData,
        i32,
        i32,
        i32,
        u8,
        u8
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          display_status,
          string_array,
          string_array_index,
          icon_id,
          remaining_time,
          unk_crafter_status,
          is_permanent
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentHUD {
  /// source-name: UpdateTargetInfo
  /// Generated native callable for UpdateTargetInfo.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_target_info_15678b125f<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_15678b125f4d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::HudStatus {
  /// source-name: Update
  /// Generated native callable for Update.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_20a95b9674<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    number_array: *mut crate::native::component::gui::NumberArrayData,
    string_array: *mut crate::native::component::gui::StringArrayData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_20a95b96744c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::NumberArrayData,
        *mut crate::native::component::gui::StringArrayData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, number_array, string_array) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::HudStatus {
  /// source-name: UpdateCharacter
  /// Generated native callable for UpdateCharacter.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_character_b8dc8b4036<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    number_array: *mut crate::native::component::gui::NumberArrayData
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b8dc8b4036d7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::NumberArrayData
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, number_array) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::HudStatus {
  /// source-name: UpdateCharacterRecorded
  /// Generated native callable for UpdateCharacterRecorded.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_character_recorded_d0eca833c1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    number_array: *mut crate::native::component::gui::NumberArrayData,
    battle_chara: *mut crate::native::client::game::character::BattleChara
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d0eca833c106>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::NumberArrayData,
        *mut crate::native::client::game::character::BattleChara
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, number_array, battle_chara) });
    }
  }
}