// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct FishInfo {
  #[doc = "source-name: Available"]
  pub available: u8,
  pub __pad_0: [u8; 7],
  #[doc = "source-name: InverseDirection"]
  pub inverse_direction: u8,
  #[doc = "source-name: GuaranteedLarge"]
  pub guaranteed_large: u8,
  #[doc = "source-name: Size"]
  pub size: crate::native::client::ui::SpearfishSize,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: Speed"]
  pub speed: i16,
  pub __tail: [u8; 14]
}
