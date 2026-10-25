// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Acquaintance {
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: WorldName"]
  pub world_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: WorldId"]
  pub world_id: u16,
  pub __pad_0: [u8; 6],
  #[doc = "source-name: ContentId"]
  pub content_id: u64,
  #[doc = "source-name: AccountId"]
  pub account_id: u64
}
