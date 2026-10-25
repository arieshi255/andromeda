// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BuddyDataEntry {
  #[doc = "source-name: EntityId"]
  pub entity_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: LastUpdate"]
  pub last_update: i64,
  #[doc = "source-name: _bardingIds"]
  pub _barding_ids: [u32; 3],
  #[doc = "source-name: ModelScaleId"]
  pub model_scale_id: u8,
  #[doc = "source-name: StainId"]
  pub stain_id: u8,
  #[doc = "source-name: EventState"]
  pub event_state: u8,
  pub __tail: [u8; 1]
}
