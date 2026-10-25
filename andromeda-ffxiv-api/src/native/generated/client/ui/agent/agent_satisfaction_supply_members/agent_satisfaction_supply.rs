// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DeliveryItemInfo {
  #[doc = "source-name: Singular"]
  pub singular: u32,
  pub __pad_0: [u8; 155],
  #[doc = "source-name: PackedBool9F"]
  pub packed_bool9f: u8,
  #[doc = "source-name: ItemName"]
  pub item_name: crate::native::client::system::string::Utf8String
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ItemInfo {
  #[doc = "source-name: Id"]
  pub id: u32,
  #[doc = "source-name: Collectability1"]
  pub collectability1: u16,
  #[doc = "source-name: Collectability2"]
  pub collectability2: u16,
  #[doc = "source-name: Collectability3"]
  pub collectability3: u16,
  #[doc = "source-name: IsBonus"]
  pub is_bonus: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: Reward1Id"]
  pub reward1_id: u32,
  #[doc = "source-name: Reward2Id"]
  pub reward2_id: u32,
  #[doc = "source-name: _reward1Quantity"]
  pub _reward1_quantity: [u16; 3],
  #[doc = "source-name: _reward2Quantity"]
  pub _reward2_quantity: [u16; 3],
  #[doc = "source-name: _satisfactionQuantity"]
  pub _satisfaction_quantity: [u16; 3],
  #[doc = "source-name: _gilQuantity"]
  pub _gil_quantity: [u16; 3],
  #[doc = "source-name: _expQuantity"]
  pub _exp_quantity: [i32; 3],
  #[doc = "source-name: FishingSpotId"]
  pub fishing_spot_id: u16,
  #[doc = "source-name: SpearFishingSpotId"]
  pub spear_fishing_spot_id: u16
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SatisfactionSupplyNpcInfo {
  #[doc = "source-name: Id"]
  pub id: u32,
  #[doc = "source-name: SatisfactionRank"]
  pub satisfaction_rank: u32,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Valid"]
  pub valid: u8,
  #[doc = "source-name: Initialized"]
  pub initialized: u8,
  #[doc = "source-name: AddonUpdated"]
  pub addon_updated: u8,
  #[doc = "source-name: ForceRefresh"]
  pub force_refresh: u8,
  #[doc = "source-name: SelectedItemIndex"]
  pub selected_item_index: u16,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: IsQuestSomething"]
  pub is_quest_something: u8,
  pub __tail: [u8; 2]
}
