// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LoreEntry {
  #[doc = "source-name: Id"]
  pub id: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: NameOffset"]
  pub name_offset: u32,
  #[doc = "source-name: DescriptionOffset"]
  pub description_offset: u32,
  #[doc = "source-name: UnlockLink"]
  pub unlock_link: u32,
  #[doc = "source-name: Icon"]
  pub icon: u32,
  #[doc = "source-name: LayoutId"]
  pub layout_id: u32,
  #[doc = "source-name: Unknown5"]
  pub unknown5: u8,
  #[doc = "source-name: Unknown6"]
  pub unknown6: u8,
  pub __pad_1: [u8; 6],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Description"]
  pub description: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __tail: [u8; 7]
}
