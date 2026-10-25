// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DuplicateItemEntry {
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Exists"]
  pub exists: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: IsEnabled"]
  pub is_enabled: u8,
  pub __pad_1: [u8; 3],
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: UiCategoryIconId"]
  pub ui_category_icon_id: u32
}
