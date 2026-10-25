// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Retainer {
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Index"]
  pub index: u8,
  #[doc = "source-name: SortedIndex"]
  pub sorted_index: u8,
  pub __tail: [u8; 2]
}
