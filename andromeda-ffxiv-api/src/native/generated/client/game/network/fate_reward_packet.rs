// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FateRewardFlag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateRewardFlag {
  #[doc = "source-name: Bonus"]
  pub const BONUS: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateRewardFlag {
  #[doc = "source-name: Success"]
  pub const SUCCESS: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateRewardFlag {
  #[doc = "source-name: SuppressPopup"]
  pub const SUPPRESS_POPUP: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateRewardFlag {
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
pub struct FateRewardMedal(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateRewardMedal {
  #[doc = "source-name: Bronze"]
  pub const BRONZE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateRewardMedal {
  #[doc = "source-name: CriticalEngagement"]
  pub const CRITICAL_ENGAGEMENT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateRewardMedal {
  #[doc = "source-name: Gold"]
  pub const GOLD: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateRewardMedal {
  #[doc = "source-name: Silver"]
  pub const SILVER: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FateRewardMedal {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FateRewardPacket {
  #[doc = "source-name: Experience"]
  pub experience: u32,
  #[doc = "source-name: BonusExperience"]
  pub bonus_experience: u32,
  #[doc = "source-name: GilAmount"]
  pub gil_amount: u32,
  #[doc = "source-name: GCSealsAmount"]
  pub gc_seals_amount: u32,
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: FateTokenTypeAmount"]
  pub fate_token_type_amount: u32,
  #[doc = "source-name: FateId"]
  pub fate_id: u16,
  #[doc = "source-name: ItemAmount"]
  pub item_amount: u16,
  #[doc = "source-name: FateTokenTypeId"]
  pub fate_token_type_id: u8,
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::game::network::FateRewardFlag,
  #[doc = "source-name: Medal"]
  pub medal: crate::native::client::game::network::FateRewardMedal,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: _itemRewards"]
  pub _item_rewards: [crate::native::client::game::network::fate_reward_packet_members::ItemReward; 5]
}
