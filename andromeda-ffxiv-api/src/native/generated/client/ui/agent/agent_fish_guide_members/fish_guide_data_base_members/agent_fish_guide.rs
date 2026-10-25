// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FishGuideListEntry {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Id"]
  pub id: u16,
  #[doc = "source-name: Unk6"]
  pub unk6: u16,
  #[doc = "source-name: GatheringSubCategoryId"]
  pub gathering_sub_category_id: u16,
  #[doc = "source-name: SpotId"]
  pub spot_id: u16,
  #[doc = "source-name: Size"]
  pub size: u8,
  #[doc = "source-name: AquariumWater"]
  pub aquarium_water: u8,
  #[doc = "source-name: IsCaught"]
  pub is_caught: u8,
  #[doc = "source-name: IsCollectable"]
  pub is_collectable: u8,
  #[doc = "source-name: IsBigFish"]
  pub is_big_fish: u8,
  #[doc = "source-name: IsHidden"]
  pub is_hidden: u8,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct PlaceNameEntry {
  #[doc = "source-name: PlaceName"]
  pub place_name: u16,
  #[doc = "source-name: TerritoryPlaceNameRegion"]
  pub territory_place_name_region: u16,
  #[doc = "source-name: TerritoryPlaceName"]
  pub territory_place_name: u16
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SelectedFishInfo {
  #[doc = "source-name: Entry"]
  pub entry:
    crate::native::client::ui::agent::agent_fish_guide_members::fish_guide_data_base_members::FishGuideListEntry,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Description"]
  pub description: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: BaitName"]
  pub bait_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: BaitItemId"]
  pub bait_item_id: u32,
  #[doc = "source-name: Unk158"]
  pub unk158: u32,
  #[doc = "source-name: Unk15C"]
  pub unk15c: u16,
  #[doc = "source-name: GatheringItemLevel"]
  pub gathering_item_level: u16,
  #[doc = "source-name: Unk160"]
  pub unk160: u16,
  #[doc = "source-name: Unk162"]
  pub unk162: u16,
  #[doc = "source-name: OceanStars"]
  pub ocean_stars: u8,
  #[doc = "source-name: FishingRecordType"]
  pub fishing_record_type: u8,
  #[doc = "source-name: IsInLog"]
  pub is_in_log: u8,
  #[doc = "source-name: IsCaught"]
  pub is_caught: u8,
  pub __tail: [u8; 8]
}
