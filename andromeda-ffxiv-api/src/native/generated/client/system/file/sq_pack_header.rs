// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct SqPackHeader {
  #[doc = "source-name: _magic"]
  pub _magic: [u8; 8],
  #[doc = "source-name: Platform"]
  pub platform: crate::native::client::system::file::sq_pack_header_members::PlatformId,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: Size"]
  pub size: u32,
  #[doc = "source-name: Version"]
  pub version: u32,
  #[doc = "source-name: Type"]
  pub type_: u32,
  pub __tail: [u8; 1000]
}
