// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct Item {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Quantity"]
  pub quantity: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Patch"]
  pub patch: u16,
  pub __pad_1: [u8; 6],
  #[doc = "source-name: IsOwned"]
  pub is_owned: u8,
  #[doc = "source-name: IsUnavailable"]
  pub is_unavailable: u8,
  #[doc = "source-name: IsCached"]
  pub is_cached: u8,
  pub __tail: [u8; 1]
}
