// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ListingItem {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  pub __pad_1: [u8; 12],
  #[doc = "source-name: Index"]
  pub index: u16,
  #[doc = "source-name: OfferCount"]
  pub offer_count: u16,
  #[doc = "source-name: Demand"]
  pub demand: u16,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct StringHolder {
  pub __pad_0: [u8; 40],
  #[doc = "source-name: SearchParam"]
  pub search_param: crate::native::client::system::string::Utf8String,
  pub __tail: [u8; 8]
}
