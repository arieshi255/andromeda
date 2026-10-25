// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CrossRealmListing {
  #[doc = "source-name: ListingId"]
  pub listing_id: u64,
  #[doc = "source-name: AccountId"]
  pub account_id: u64,
  #[doc = "source-name: ContentId"]
  pub content_id: u64,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Category"]
  pub category: u32,
  #[doc = "source-name: Duty"]
  pub duty: u16,
  #[doc = "source-name: DutyType"]
  pub duty_type: u16,
  pub __pad_1: [u8; 10],
  #[doc = "source-name: WorldId"]
  pub world_id: u16,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: Objective"]
  pub objective: u8,
  #[doc = "source-name: BeginnersWelcome"]
  pub beginners_welcome: u8,
  #[doc = "source-name: CompletionStatus"]
  pub completion_status: u8,
  #[doc = "source-name: DutyFinderSettings"]
  pub duty_finder_settings: u8,
  #[doc = "source-name: LootRule"]
  pub loot_rule: u8,
  pub __pad_3: [u8; 3],
  #[doc = "source-name: LastPatchHotfixTimestamp"]
  pub last_patch_hotfix_timestamp: i32,
  #[doc = "source-name: TimeLeft"]
  pub time_left: u16,
  pub __pad_4: [u8; 6],
  #[doc = "source-name: AvgItemLv"]
  pub avg_item_lv: u16,
  #[doc = "source-name: HomeWorldId"]
  pub home_world_id: u16,
  #[doc = "source-name: CurrentWorldId"]
  pub current_world_id: u16,
  #[doc = "source-name: ClientLanguage"]
  pub client_language: u8,
  #[doc = "source-name: TotalSlots"]
  pub total_slots: u8,
  #[doc = "source-name: SlotsFilled"]
  pub slots_filled: u8,
  pub __pad_5: [u8; 1],
  #[doc = "source-name: JoinConditionFlags"]
  pub join_condition_flags: u8,
  #[doc = "source-name: IsAlliance"]
  pub is_alliance: u8,
  #[doc = "source-name: NumberOfParties"]
  pub number_of_parties: u8,
  pub __pad_6: [u8; 7],
  #[doc = "source-name: _slotFlags"]
  pub _slot_flags: [u64; 8],
  #[doc = "source-name: _jobsPresent"]
  pub _jobs_present: [u8; 8],
  #[doc = "source-name: _name"]
  pub _name: [u8; 32],
  #[doc = "source-name: _description"]
  pub _description: [u8; 192],
  pub __tail: [u8; 8]
}
