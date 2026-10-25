// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HouseBuddy {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: _name"]
  pub _name: [u8; 21],
  pub __pad_1: [u8; 7],
  #[doc = "source-name: NewMaxRank"]
  pub new_max_rank: u8,
  pub __pad_2: [u8; 3],
  #[doc = "source-name: FavoriteFoodItemId"]
  pub favorite_food_item_id: u32,
  pub __pad_3: [u8; 4],
  #[doc = "source-name: BuddyData"]
  pub buddy_data: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_housebuddy_buddydataentry,
  #[doc = "source-name: BuddyObjectSetupState"]
  pub buddy_object_setup_state: u32,
  pub __pad_4: [u8; 4],
  #[doc = "source-name: BuddyObject"]
  pub buddy_object: *mut crate::native::client::game::character::BattleChara,
  #[doc = "source-name: BuddyObjectIndex"]
  pub buddy_object_index: i32,
  pub __tail: [u8; 4]
}
