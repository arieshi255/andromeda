// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Writer {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Items"]
  pub items: *mut core::ffi::c_void,
  #[doc = "source-name: ItemCount"]
  pub item_count: u32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: Owner"]
  pub owner: *mut crate::native::client::graphics::JobSystem,
  #[doc = "source-name: Block"]
  pub block: *mut u32
}
