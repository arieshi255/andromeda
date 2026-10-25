// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FishSlot {
  #[doc = "source-name: Id"]
  pub id: u32,
  #[doc = "source-name: IsUpdated"]
  pub is_updated: u8,
  #[doc = "source-name: IsCaught"]
  pub is_caught: u8,
  #[doc = "source-name: GatheringSubCategoryId"]
  pub gathering_sub_category_id: u16,
  #[doc = "source-name: Unk08"]
  pub unk08: u8,
  #[doc = "source-name: Unk09"]
  pub unk09: u8,
  #[doc = "source-name: Unk0A"]
  pub unk0a: u8,
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct SpotEntry {
  #[doc = "source-name: Order"]
  pub order: u16,
  #[doc = "source-name: PlaceNameId"]
  pub place_name_id: u16,
  #[doc = "source-name: MapId"]
  pub map_id: u16
}
