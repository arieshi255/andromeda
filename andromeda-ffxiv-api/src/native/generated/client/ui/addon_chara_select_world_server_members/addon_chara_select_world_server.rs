// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WorldEntry {
  #[doc = "source-name: Unk0"]
  pub unk0: u16,
  pub __pad_0: [u8; 6],
  #[doc = "source-name: DisplayName"]
  pub display_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: WorldId"]
  pub world_id: u16,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: CharacterCount"]
  pub character_count: u32
}
