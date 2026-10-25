// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct NpcInfo {
  #[doc = "source-name: NpcId"]
  pub npc_id: u32,
  #[doc = "source-name: ImageId"]
  pub image_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: SatisfactionCur"]
  pub satisfaction_cur: u16,
  #[doc = "source-name: SatisfactionMax"]
  pub satisfaction_max: u16,
  #[doc = "source-name: RankCur"]
  pub rank_cur: u8,
  #[doc = "source-name: RankMax"]
  pub rank_max: u8,
  #[doc = "source-name: UsedAllowances"]
  pub used_allowances: u8,
  #[doc = "source-name: MaxAllowances"]
  pub max_allowances: u8,
  #[doc = "source-name: RemainingAllowances"]
  pub remaining_allowances: u16,
  #[doc = "source-name: LevelUnlocked"]
  pub level_unlocked: i16,
  #[doc = "source-name: CanGlamour"]
  pub can_glamour: u8,
  #[doc = "source-name: RankQuestComplete"]
  pub rank_quest_complete: u8,
  pub __tail: [u8; 2]
}
