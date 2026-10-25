// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CompletionStatus(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionStatus {
  #[doc = "source-name: DutyComplete"]
  pub const DUTY_COMPLETE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionStatus {
  #[doc = "source-name: DutyCompleteWeeklyUnclaimed"]
  pub const DUTY_COMPLETE_WEEKLY_UNCLAIMED: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionStatus {
  #[doc = "source-name: DutyIncomplete"]
  pub const DUTY_INCOMPLETE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionStatus {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CompletionStatus {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Detailed {
  pub __storage: [u8; 1144]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: AvgItemLv"]
  pub const AVG_ITEM_LV_OFFSET: usize = 80;
  #[doc = "source-name: AvgItemLv"]
  pub unsafe fn avg_item_lv(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AVG_ITEM_LV_OFFSET).cast())
  }
  #[doc = "source-name: AvgItemLv"]
  pub unsafe fn set_avg_item_lv(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::AVG_ITEM_LV_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: BeginnerFriendly"]
  pub const BEGINNER_FRIENDLY_OFFSET: usize = 57;
  #[doc = "source-name: BeginnerFriendly"]
  pub unsafe fn beginner_friendly(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BEGINNER_FRIENDLY_OFFSET).cast())
  }
  #[doc = "source-name: BeginnerFriendly"]
  pub unsafe fn set_beginner_friendly(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BEGINNER_FRIENDLY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: Category"]
  pub const CATEGORY_OFFSET: usize = 36;
  #[doc = "source-name: Category"]
  pub unsafe fn category(&self) -> crate::native::client::ui::agent::agent_looking_for_group_members::DutyCategory {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CATEGORY_OFFSET).cast())
  }
  #[doc = "source-name: Category"]
  pub unsafe fn set_category(
    &mut self,
    value: crate::native::client::ui::agent::agent_looking_for_group_members::DutyCategory
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CATEGORY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: CompletionStatus"]
  pub const COMPLETION_STATUS_OFFSET: usize = 58;
  #[doc = "source-name: CompletionStatus"]
  pub unsafe fn completion_status(
    &self
  ) -> crate::native::client::ui::agent::agent_looking_for_group_members::CompletionStatus {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPLETION_STATUS_OFFSET).cast())
  }
  #[doc = "source-name: CompletionStatus"]
  pub unsafe fn set_completion_status(
    &mut self,
    value: crate::native::client::ui::agent::agent_looking_for_group_members::CompletionStatus
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPLETION_STATUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: CurrentWorld"]
  pub const CURRENT_WORLD_OFFSET: usize = 84;
  #[doc = "source-name: CurrentWorld"]
  pub unsafe fn current_world(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_WORLD_OFFSET).cast())
  }
  #[doc = "source-name: CurrentWorld"]
  pub unsafe fn set_current_world(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_WORLD_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: DutyFinderSettingFlags"]
  pub const DUTY_FINDER_SETTING_FLAGS_OFFSET: usize = 59;
  #[doc = "source-name: DutyFinderSettingFlags"]
  pub unsafe fn duty_finder_setting_flags(
    &self
  ) -> crate::native::client::ui::agent::agent_looking_for_group_members::DutyFinderSetting {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DUTY_FINDER_SETTING_FLAGS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DutyFinderSettingFlags"]
  pub unsafe fn set_duty_finder_setting_flags(
    &mut self,
    value: crate::native::client::ui::agent::agent_looking_for_group_members::DutyFinderSetting
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DUTY_FINDER_SETTING_FLAGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: DutyId"]
  pub const DUTY_ID_OFFSET: usize = 40;
  #[doc = "source-name: DutyId"]
  pub unsafe fn duty_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DUTY_ID_OFFSET).cast())
  }
  #[doc = "source-name: DutyId"]
  pub unsafe fn set_duty_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DUTY_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: HomeWorld"]
  pub const HOME_WORLD_OFFSET: usize = 82;
  #[doc = "source-name: HomeWorld"]
  pub unsafe fn home_world(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOME_WORLD_OFFSET).cast())
  }
  #[doc = "source-name: HomeWorld"]
  pub unsafe fn set_home_world(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HOME_WORLD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: IsAlliance"]
  pub const IS_ALLIANCE_OFFSET: usize = 93;
  #[doc = "source-name: IsAlliance"]
  pub unsafe fn is_alliance(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_ALLIANCE_OFFSET).cast())
  }
  #[doc = "source-name: IsAlliance"]
  pub unsafe fn set_is_alliance(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_ALLIANCE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: JoinConditionFlags"]
  pub const JOIN_CONDITION_FLAGS_OFFSET: usize = 91;
  #[doc = "source-name: JoinConditionFlags"]
  pub unsafe fn join_condition_flags(
    &self
  ) -> crate::native::client::ui::agent::agent_looking_for_group_members::JoinCondition {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOIN_CONDITION_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: JoinConditionFlags"]
  pub unsafe fn set_join_condition_flags(
    &mut self,
    value: crate::native::client::ui::agent::agent_looking_for_group_members::JoinCondition
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::JOIN_CONDITION_FLAGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: LanguageFlags"]
  pub const LANGUAGE_FLAGS_OFFSET: usize = 87;
  #[doc = "source-name: LanguageFlags"]
  pub unsafe fn language_flags(&self) -> crate::native::client::ui::agent::agent_looking_for_group_members::Language {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LANGUAGE_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: LanguageFlags"]
  pub unsafe fn set_language_flags(
    &mut self,
    value: crate::native::client::ui::agent::agent_looking_for_group_members::Language
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LANGUAGE_FLAGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: LastPatchHotfixTimestamp"]
  pub const LAST_PATCH_HOTFIX_TIMESTAMP_OFFSET: usize = 64;
  #[doc = "source-name: LastPatchHotfixTimestamp"]
  pub unsafe fn last_patch_hotfix_timestamp(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LAST_PATCH_HOTFIX_TIMESTAMP_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LastPatchHotfixTimestamp"]
  pub unsafe fn set_last_patch_hotfix_timestamp(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LAST_PATCH_HOTFIX_TIMESTAMP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: LeaderAccountId"]
  pub const LEADER_ACCOUNT_ID_OFFSET: usize = 8;
  #[doc = "source-name: LeaderAccountId"]
  pub unsafe fn leader_account_id(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEADER_ACCOUNT_ID_OFFSET).cast())
  }
  #[doc = "source-name: LeaderAccountId"]
  pub unsafe fn set_leader_account_id(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LEADER_ACCOUNT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: LeaderClientLanguage"]
  pub const LEADER_CLIENT_LANGUAGE_OFFSET: usize = 86;
  #[doc = "source-name: LeaderClientLanguage"]
  pub unsafe fn leader_client_language(
    &self
  ) -> crate::native::client::ui::agent::agent_looking_for_group_members::Language {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEADER_CLIENT_LANGUAGE_OFFSET).cast())
  }
  #[doc = "source-name: LeaderClientLanguage"]
  pub unsafe fn set_leader_client_language(
    &mut self,
    value: crate::native::client::ui::agent::agent_looking_for_group_members::Language
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LEADER_CLIENT_LANGUAGE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: LeaderContentId"]
  pub const LEADER_CONTENT_ID_OFFSET: usize = 16;
  #[doc = "source-name: LeaderContentId"]
  pub unsafe fn leader_content_id(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEADER_CONTENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: LeaderContentId"]
  pub unsafe fn set_leader_content_id(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LEADER_CONTENT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: ListingId"]
  pub const LISTING_ID_OFFSET: usize = 0;
  #[doc = "source-name: ListingId"]
  pub unsafe fn listing_id(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LISTING_ID_OFFSET).cast())
  }
  #[doc = "source-name: ListingId"]
  pub unsafe fn set_listing_id(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LISTING_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: LootRule"]
  pub const LOOT_RULE_OFFSET: usize = 60;
  #[doc = "source-name: LootRule"]
  pub unsafe fn loot_rule(&self) -> crate::native::client::ui::agent::agent_looking_for_group_members::LootRule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOOT_RULE_OFFSET).cast())
  }
  #[doc = "source-name: LootRule"]
  pub unsafe fn set_loot_rule(
    &mut self,
    value: crate::native::client::ui::agent::agent_looking_for_group_members::LootRule
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOOT_RULE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: NumberOfParties"]
  pub const NUMBER_OF_PARTIES_OFFSET: usize = 94;
  #[doc = "source-name: NumberOfParties"]
  pub unsafe fn number_of_parties(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NUMBER_OF_PARTIES_OFFSET).cast())
  }
  #[doc = "source-name: NumberOfParties"]
  pub unsafe fn set_number_of_parties(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NUMBER_OF_PARTIES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: Objective"]
  pub const OBJECTIVE_OFFSET: usize = 56;
  #[doc = "source-name: Objective"]
  pub unsafe fn objective(&self) -> crate::native::client::ui::agent::agent_looking_for_group_members::Objective {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECTIVE_OFFSET).cast())
  }
  #[doc = "source-name: Objective"]
  pub unsafe fn set_objective(
    &mut self,
    value: crate::native::client::ui::agent::agent_looking_for_group_members::Objective
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECTIVE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: SlotsFilled"]
  pub const SLOTS_FILLED_OFFSET: usize = 89;
  #[doc = "source-name: SlotsFilled"]
  pub unsafe fn slots_filled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SLOTS_FILLED_OFFSET).cast())
  }
  #[doc = "source-name: SlotsFilled"]
  pub unsafe fn set_slots_filled(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SLOTS_FILLED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: TimeLeft"]
  pub const TIME_LEFT_OFFSET: usize = 72;
  #[doc = "source-name: TimeLeft"]
  pub unsafe fn time_left(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIME_LEFT_OFFSET).cast())
  }
  #[doc = "source-name: TimeLeft"]
  pub unsafe fn set_time_left(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TIME_LEFT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: TotalSlots"]
  pub const TOTAL_SLOTS_OFFSET: usize = 88;
  #[doc = "source-name: TotalSlots"]
  pub unsafe fn total_slots(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOTAL_SLOTS_OFFSET).cast())
  }
  #[doc = "source-name: TotalSlots"]
  pub unsafe fn set_total_slots(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TOTAL_SLOTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: Unk32"]
  pub const UNK32_OFFSET: usize = 50;
  #[doc = "source-name: Unk32"]
  pub unsafe fn unk32(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK32_OFFSET).cast())
  }
  #[doc = "source-name: Unk32"]
  pub unsafe fn set_unk32(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK32_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: World"]
  pub const WORLD_OFFSET: usize = 54;
  #[doc = "source-name: World"]
  pub unsafe fn world(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WORLD_OFFSET).cast())
  }
  #[doc = "source-name: World"]
  pub unsafe fn set_world(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WORLD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: _comment"]
  pub const _COMMENT_OFFSET: usize = 944;
  #[doc = "source-name: _comment"]
  pub unsafe fn _comment(&self) -> [u8; 192] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_COMMENT_OFFSET).cast())
  }
  #[doc = "source-name: _comment"]
  pub unsafe fn set__comment(&mut self, value: [u8; 192]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_COMMENT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: _jobs"]
  pub const _JOBS_OFFSET: usize = 864;
  #[doc = "source-name: _jobs"]
  pub unsafe fn _jobs(&self) -> [u8; 48] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_JOBS_OFFSET).cast())
  }
  #[doc = "source-name: _jobs"]
  pub unsafe fn set__jobs(&mut self, value: [u8; 48]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_JOBS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: _leader"]
  pub const _LEADER_OFFSET: usize = 912;
  #[doc = "source-name: _leader"]
  pub unsafe fn _leader(&self) -> [u8; 32] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LEADER_OFFSET).cast())
  }
  #[doc = "source-name: _leader"]
  pub unsafe fn set__leader(&mut self, value: [u8; 32]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_LEADER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: _memberContentIds"]
  pub const _MEMBER_CONTENT_IDS_OFFSET: usize = 96;
  #[doc = "source-name: _memberContentIds"]
  pub unsafe fn _member_content_ids(&self) -> [u64; 48] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MEMBER_CONTENT_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _memberContentIds"]
  pub unsafe fn set__member_content_ids(&mut self, value: [u64; 48]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_MEMBER_CONTENT_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Detailed {
  #[doc = "source-name: _slotFlags"]
  pub const _SLOT_FLAGS_OFFSET: usize = 480;
  #[doc = "source-name: _slotFlags"]
  pub unsafe fn _slot_flags(&self) -> [u64; 48] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SLOT_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: _slotFlags"]
  pub unsafe fn set__slot_flags(&mut self, value: [u64; 48]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SLOT_FLAGS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DutyCategory(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  #[doc = "source-name: DeepDungeons"]
  pub const DEEP_DUNGEONS: Self = Self(8192);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  #[doc = "source-name: Dungeons"]
  pub const DUNGEONS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  #[doc = "source-name: FATEs"]
  pub const FAT_ES: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  #[doc = "source-name: FieldOperations"]
  pub const FIELD_OPERATIONS: Self = Self(16384);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  #[doc = "source-name: GatheringForays"]
  pub const GATHERING_FORAYS: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  #[doc = "source-name: GoldSaucer"]
  pub const GOLD_SAUCER: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  #[doc = "source-name: GuildQuests"]
  pub const GUILD_QUESTS: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  #[doc = "source-name: HighEndDuty"]
  pub const HIGH_END_DUTY: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  #[doc = "source-name: PvP"]
  pub const PV_P: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  #[doc = "source-name: Raids"]
  pub const RAIDS: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  #[doc = "source-name: Roulette"]
  pub const ROULETTE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  #[doc = "source-name: TheHunt"]
  pub const THE_HUNT: Self = Self(2048);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  #[doc = "source-name: TreasureHunts"]
  pub const TREASURE_HUNTS: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  #[doc = "source-name: Trials"]
  pub const TRIALS: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  #[doc = "source-name: VCDungeonFinder"]
  pub const VC_DUNGEON_FINDER: Self = Self(32768);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyCategory {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DutyFinderSetting(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyFinderSetting {
  #[doc = "source-name: MinimumIL"]
  pub const MINIMUM_IL: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyFinderSetting {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyFinderSetting {
  #[doc = "source-name: SilenceEcho"]
  pub const SILENCE_ECHO: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyFinderSetting {
  #[doc = "source-name: UnrestrictedParty"]
  pub const UNRESTRICTED_PARTY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DutyFinderSetting {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct GroupsSub {
  pub __tail: [u8; 294]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct JoinCondition(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JoinCondition {
  #[doc = "source-name: AllianceRaid"]
  pub const ALLIANCE_RAID: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JoinCondition {
  #[doc = "source-name: DataCenter"]
  pub const DATA_CENTER: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JoinCondition {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JoinCondition {
  #[doc = "source-name: OnePlayerPerJob"]
  pub const ONE_PLAYER_PER_JOB: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JoinCondition {
  #[doc = "source-name: Private"]
  pub const PRIVATE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JoinCondition {
  #[doc = "source-name: World"]
  pub const WORLD: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JoinCondition {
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
pub struct Language(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Language {
  #[doc = "source-name: English"]
  pub const ENGLISH: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Language {
  #[doc = "source-name: French"]
  pub const FRENCH: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Language {
  #[doc = "source-name: German"]
  pub const GERMAN: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Language {
  #[doc = "source-name: Japanese"]
  pub const JAPANESE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Language {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(1))]
pub struct ListingsSub {
  #[doc = "source-name: _listingIds"]
  pub _listing_ids: [u64; 50],
  pub __tail: [u8; 400]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LootRule(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LootRule {
  #[doc = "source-name: GreedOnly"]
  pub const GREED_ONLY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LootRule {
  #[doc = "source-name: Lootmaster"]
  pub const LOOTMASTER: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LootRule {
  #[doc = "source-name: Normal"]
  pub const NORMAL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LootRule {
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
pub struct Objective(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Objective {
  #[doc = "source-name: DutyCompletion"]
  pub const DUTY_COMPLETION: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Objective {
  #[doc = "source-name: Loot"]
  pub const LOOT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Objective {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Objective {
  #[doc = "source-name: Practice"]
  pub const PRACTICE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Objective {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, packed(4))]
pub struct RecruitmentSub {
  pub __pad_0: [u8; 12],
  #[doc = "source-name: SelectedCategory"]
  pub selected_category: crate::native::client::ui::agent::agent_looking_for_group_members::DutyCategory,
  #[doc = "source-name: SelectedDutyId"]
  pub selected_duty_id: u16,
  pub __pad_1: [u8; 6],
  #[doc = "source-name: Objective"]
  pub objective: crate::native::client::ui::agent::agent_looking_for_group_members::Objective,
  #[doc = "source-name: BeginnerFriendly"]
  pub beginner_friendly: u8,
  #[doc = "source-name: CompletionStatus"]
  pub completion_status: crate::native::client::ui::agent::agent_looking_for_group_members::CompletionStatus,
  #[doc = "source-name: DutyFinderSettingFlags"]
  pub duty_finder_setting_flags: crate::native::client::ui::agent::agent_looking_for_group_members::DutyFinderSetting,
  #[doc = "source-name: LootRule"]
  pub loot_rule: crate::native::client::ui::agent::agent_looking_for_group_members::LootRule,
  pub __pad_2: [u8; 5],
  #[doc = "source-name: Password"]
  pub password: u16,
  #[doc = "source-name: LanguageFlags"]
  pub language_flags: crate::native::client::ui::agent::agent_looking_for_group_members::Language,
  #[doc = "source-name: NumberOfSlotsInMainParty"]
  pub number_of_slots_in_main_party: u8,
  #[doc = "source-name: LimitRecruitingToWorld"]
  pub limit_recruiting_to_world: u8,
  #[doc = "source-name: OnePlayerPerJob"]
  pub one_player_per_job: u8,
  #[doc = "source-name: NumberOfGroups"]
  pub number_of_groups: u8,
  pub __pad_3: [u8; 7],
  #[doc = "source-name: _memberContentIds"]
  pub _member_content_ids: [u64; 48],
  #[doc = "source-name: _slotFlags"]
  pub _slot_flags: [u64; 48],
  #[doc = "source-name: _comment"]
  pub _comment: [u8; 192],
  pub __tail: [u8; 136]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TreasureMapDetail {
  #[doc = "source-name: String"]
  pub string: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: DisplayOrder"]
  pub display_order: u32,
  #[doc = "source-name: EventItemId"]
  pub event_item_id: u32,
  #[doc = "source-name: TreasureHuntRank"]
  pub treasure_hunt_rank: u8,
  pub __tail: [u8; 7]
}
