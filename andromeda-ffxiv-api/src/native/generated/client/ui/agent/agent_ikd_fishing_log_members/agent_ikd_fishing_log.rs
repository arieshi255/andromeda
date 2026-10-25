// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct LogEntry {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Average"]
  pub average: u16,
  #[doc = "source-name: Large"]
  pub large: u16,
  #[doc = "source-name: Points"]
  pub points: u16,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct PotentialCatchSpot {
  #[doc = "source-name: SpotId"]
  pub spot_id: u32,
  #[doc = "source-name: _catchEntries"]
  pub _catch_entries: [crate::native::client::ui::agent::agent_ikd_fishing_log_members::LogEntry; 10],
  #[doc = "source-name: SpecialSpotId"]
  pub special_spot_id: u32,
  #[doc = "source-name: _specialCatchEntries"]
  pub _special_catch_entries: [crate::native::client::ui::agent::agent_ikd_fishing_log_members::LogEntry; 10]
}
