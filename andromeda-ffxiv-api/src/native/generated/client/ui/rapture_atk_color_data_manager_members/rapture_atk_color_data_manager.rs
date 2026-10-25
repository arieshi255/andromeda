// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ColorSet {
  #[doc = "source-name: Id"]
  pub id: u32,
  #[doc = "source-name: NumColors"]
  pub num_colors: i16,
  #[doc = "source-name: UnkBool"]
  pub unk_bool: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: Colors"]
  pub colors: *mut u32
}
