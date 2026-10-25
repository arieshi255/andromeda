// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ItemEntry {
  #[doc = "source-name: Index"]
  pub index: u32,
  #[doc = "source-name: ItemId"]
  pub item_id: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SearchResult {
  #[doc = "source-name: EntryIndex"]
  pub entry_index: u32,
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String
}
