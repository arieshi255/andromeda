// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GatherItem {
  #[doc = "source-name: Radius"]
  pub radius: u16,
  #[doc = "source-name: X"]
  pub x: i16,
  #[doc = "source-name: Y"]
  pub y: i16,
  #[doc = "source-name: Unknown2"]
  pub unknown2: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: Sort"]
  pub sort: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: Icon"]
  pub icon: u32,
  #[doc = "source-name: RowId"]
  pub row_id: u8,
  pub __pad_2: [u8; 3],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String
}
