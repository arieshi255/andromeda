// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct RewardItemData {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Quantity"]
  pub quantity: u32,
  #[doc = "source-name: Unk08"]
  pub unk08: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct VoyageLogEntry {
  #[doc = "source-name: StringPtr"]
  pub string_ptr: *const core::ffi::c_char,
  #[doc = "source-name: String"]
  pub string: crate::native::client::system::string::Utf8String
}
