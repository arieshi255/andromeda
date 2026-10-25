// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GlassesEntry {
  #[doc = "source-name: Id"]
  pub id: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Description"]
  pub description: crate::native::client::system::string::Utf8String
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GlassesStyleEntry {
  #[doc = "source-name: Id"]
  pub id: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Unk70"]
  pub unk70: crate::native::client::system::string::Utf8String,
  pub __tail: [u8; 8]
}
