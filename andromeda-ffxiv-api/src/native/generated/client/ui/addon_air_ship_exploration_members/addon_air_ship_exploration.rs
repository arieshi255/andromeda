// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Destination {
  #[doc = "source-name: DestinationName"]
  pub destination_name: *const core::ffi::c_char,
  #[doc = "source-name: LocationName"]
  pub location_name: *const core::ffi::c_char,
  #[doc = "source-name: X"]
  pub x: u16,
  #[doc = "source-name: Y"]
  pub y: u16,
  #[doc = "source-name: RankReq"]
  pub rank_req: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: ExpReward"]
  pub exp_reward: u32,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: Stars"]
  pub stars: u8,
  pub __tail: [u8; 1]
}
