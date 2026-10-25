// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AdditionalItemReward {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Amount"]
  pub amount: u32,
  #[doc = "source-name: ItemRow"]
  pub item_row: *mut core::ffi::c_void
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ItemReward {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Amount"]
  pub amount: u32,
  #[doc = "source-name: ItemRow"]
  pub item_row: *mut core::ffi::c_void,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __tail: [u8; 7]
}
