// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MissionInfo {
  #[doc = "source-name: ServerTime"]
  pub server_time: i64,
  #[doc = "source-name: AddonId"]
  pub addon_id: u32,
  #[doc = "source-name: CurrentMissionUnitId"]
  pub current_mission_unit_id: u32,
  #[doc = "source-name: State"]
  pub state: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __tail: [u8; 3]
}
