// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Seed {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Count"]
  pub count: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Slot {
  #[doc = "source-name: YieldName"]
  pub yield_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: YieldIconId"]
  pub yield_icon_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: SeedItemId"]
  pub seed_item_id: u32,
  #[doc = "source-name: SeedInventoryCount"]
  pub seed_inventory_count: u32,
  #[doc = "source-name: SeedIconId"]
  pub seed_icon_id: u32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: SeedName"]
  pub seed_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: WaterLevel"]
  pub water_level: u8,
  #[doc = "source-name: GrowthLevel"]
  pub growth_level: u8,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: YieldItemId"]
  pub yield_item_id: u32,
  #[doc = "source-name: YieldAvailable"]
  pub yield_available: u32,
  #[doc = "source-name: UnderCare"]
  pub under_care: u8,
  #[doc = "source-name: CareHalted"]
  pub care_halted: u8,
  #[doc = "source-name: WasUnderCare"]
  pub was_under_care: u8,
  #[doc = "source-name: Flag8"]
  pub flag8: u8
}
