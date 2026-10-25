// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CrossWorldLinkshellEntry {
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  pub __pad_0: [u8; 16],
  #[doc = "source-name: FoundationTime"]
  pub foundation_time: u32,
  pub __pad_1: [u8; 8],
  #[doc = "source-name: MembershipType"]
  pub membership_type: u16,
  pub __tail: [u8; 2]
}
