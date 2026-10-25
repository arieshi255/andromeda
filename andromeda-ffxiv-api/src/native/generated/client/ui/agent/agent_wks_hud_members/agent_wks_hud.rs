// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HudInfo {
  #[doc = "source-name: State"]
  pub state: u8,
  pub __pad_0: [u8; 7],
  #[doc = "source-name: CosmoCredits"]
  pub cosmo_credits: i32,
  #[doc = "source-name: CosmoCreditsMax"]
  pub cosmo_credits_max: i32,
  #[doc = "source-name: CosmoCreditsIcon"]
  pub cosmo_credits_icon: i32,
  #[doc = "source-name: ZoneCredits"]
  pub zone_credits: i32,
  #[doc = "source-name: ZoneCreditsMax"]
  pub zone_credits_max: i32,
  #[doc = "source-name: ZoneCreditsItemId"]
  pub zone_credits_item_id: i32,
  #[doc = "source-name: ZoneCreditsIcon"]
  pub zone_credits_icon: i32,
  pub __pad_1: [u8; 1348],
  #[doc = "source-name: CosmoCreditsText"]
  pub cosmo_credits_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ZoneCreditsText"]
  pub zone_credits_text: crate::native::client::system::string::Utf8String,
  pub __tail: [u8; 352]
}
