// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Reward {
  #[doc = "source-name: Type"]
  pub type_: crate::native::client::ui::agent::agent_fate_reward_members::RewardType,
  #[doc = "source-name: IsSuccess"]
  pub is_success: u8,
  pub __pad_0: [u8; 6],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Icon"]
  pub icon: u32,
  #[doc = "source-name: Medal"]
  pub medal: u32,
  #[doc = "source-name: Id"]
  pub id: u32,
  #[doc = "source-name: EurekaFate"]
  pub eureka_fate: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: Experience"]
  pub experience: u32,
  #[doc = "source-name: ExperienceFlags"]
  pub experience_flags: u8,
  pub __pad_2: [u8; 3],
  #[doc = "source-name: CurrencyAmount"]
  pub currency_amount: u32,
  #[doc = "source-name: CurrencyFlags"]
  pub currency_flags: u8,
  pub __pad_3: [u8; 3],
  #[doc = "source-name: _items"]
  pub _items: [crate::native::client::ui::agent::agent_fate_reward_members::reward_members::ItemReward; 5],
  #[doc = "source-name: FateTokenTypeId"]
  pub fate_token_type_id: u8,
  pub __pad_4: [u8; 3],
  #[doc = "source-name: FateTokenTypeItemId"]
  pub fate_token_type_item_id: u32,
  #[doc = "source-name: FateTokenTypeAmount"]
  pub fate_token_type_amount: u32,
  pub __pad_5: [u8; 4],
  #[doc = "source-name: FateTokenTypeItemRow"]
  pub fate_token_type_item_row: *mut core::ffi::c_void,
  #[doc = "source-name: FateTokenTypeFlags"]
  pub fate_token_type_flags: u8,
  pub __pad_6: [u8; 7],
  #[doc = "source-name: GrandCompany"]
  pub grand_company: u8,
  pub __pad_7: [u8; 3],
  #[doc = "source-name: GCSealsAmount"]
  pub gc_seals_amount: u32,
  #[doc = "source-name: _additionalItems"]
  pub _additional_items:
    [crate::native::client::ui::agent::agent_fate_reward_members::reward_members::AdditionalItemReward; 3],
  #[doc = "source-name: ItemProcessedBits"]
  pub item_processed_bits: u8,
  #[doc = "source-name: ItemProcessedCount"]
  pub item_processed_count: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RewardType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardType {
  #[doc = "source-name: DynamicEventReward"]
  pub const DYNAMIC_EVENT_REWARD: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardType {
  #[doc = "source-name: FateReward"]
  pub const FATE_REWARD: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardType {
  #[doc = "source-name: GoldSaucerReward"]
  pub const GOLD_SAUCER_REWARD: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardType {
  #[doc = "source-name: MJIReward"]
  pub const MJI_REWARD: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardType {
  #[doc = "source-name: TreasureHuntReward"]
  pub const TREASURE_HUNT_REWARD: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardType {
  #[doc = "source-name: WKSReward"]
  pub const WKS_REWARD: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
