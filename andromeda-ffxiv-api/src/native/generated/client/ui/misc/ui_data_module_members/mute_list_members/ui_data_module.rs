// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MuteListEntry {
  #[doc = "source-name: AccountId"]
  pub account_id: u64,
  #[doc = "source-name: WorldId"]
  pub world_id: u16,
  pub __pad_0: [u8; 6],
  #[doc = "source-name: CharacterName"]
  pub character_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Comment"]
  pub comment: crate::native::client::system::string::Utf8String
}
