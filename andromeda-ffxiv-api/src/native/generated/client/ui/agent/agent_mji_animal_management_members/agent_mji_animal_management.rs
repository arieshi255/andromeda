// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AnimalDesc {
  #[doc = "source-name: AnimalRowId"]
  pub animal_row_id: u8,
  #[doc = "source-name: Rarity"]
  pub rarity: u8,
  #[doc = "source-name: Sort"]
  pub sort: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: Leaving1ItemId"]
  pub leaving1_item_id: u32,
  #[doc = "source-name: Leaving2ItemId"]
  pub leaving2_item_id: u32,
  #[doc = "source-name: BNpcNameId"]
  pub b_npc_name_id: u32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: Nickname"]
  pub nickname: crate::native::client::system::string::Utf8String
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ItemDesc {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: CategoryId"]
  pub category_id: u32,
  #[doc = "source-name: CountInInventory"]
  pub count_in_inventory: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Link"]
  pub link: crate::native::client::system::string::Utf8String
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Slot {
  #[doc = "source-name: EntityId"]
  pub entity_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Desc"]
  pub desc: crate::native::client::ui::agent::agent_mji_animal_management_members::AnimalDesc,
  #[doc = "source-name: FoodItemId"]
  pub food_item_id: u32,
  #[doc = "source-name: FoodItemCategoryId"]
  pub food_item_category_id: u32,
  #[doc = "source-name: FoodCount"]
  pub food_count: u32,
  #[doc = "source-name: FoodIconId"]
  pub food_icon_id: u32,
  #[doc = "source-name: FoodName"]
  pub food_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: FoodLink"]
  pub food_link: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Mood"]
  pub mood: u8,
  #[doc = "source-name: FoodLevel"]
  pub food_level: u8,
  #[doc = "source-name: AvailLeavings1"]
  pub avail_leavings1: u8,
  #[doc = "source-name: AvailLeavings2"]
  pub avail_leavings2: u8,
  #[doc = "source-name: HaveUngatheredLeavings"]
  pub have_ungathered_leavings: u8,
  #[doc = "source-name: UnderCare"]
  pub under_care: u8,
  #[doc = "source-name: CareHalted"]
  pub care_halted: u8,
  #[doc = "source-name: WasCared"]
  pub was_cared: u8
}
