// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct ContentCurrencyItem {
  #[doc = "source-name: MaxCount"]
  pub max_count: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: Count"]
  pub count: u16,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: IsUnlimited"]
  pub is_unlimited: u8,
  pub __tail: [u8; 23]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct CurrencyItem {
  #[doc = "source-name: MaxCount"]
  pub max_count: u16,
  #[doc = "source-name: Count"]
  pub count: u16,
  #[doc = "source-name: IsUnlimited"]
  pub is_unlimited: u8,
  pub __tail: [u8; 27]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SpecialCurrencyItem {
  #[doc = "source-name: SpecialId"]
  pub special_id: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: MaxCount"]
  pub max_count: u32,
  #[doc = "source-name: Count"]
  pub count: u32,
  pub __tail: [u8; 20]
}
