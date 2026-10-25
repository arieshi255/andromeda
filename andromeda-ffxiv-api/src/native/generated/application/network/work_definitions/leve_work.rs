// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct LeveWork {
  #[doc = "source-name: Base"]
  pub base: crate::native::application::network::work_definitions::Base,
  #[doc = "source-name: LeveId"]
  pub leve_id: u16,
  #[doc = "source-name: Sequence"]
  pub sequence: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: Flags"]
  pub flags: u16,
  #[doc = "source-name: LeveSeed"]
  pub leve_seed: u16,
  #[doc = "source-name: ClearClass"]
  pub clear_class: u8,
  pub __tail: [u8; 7]
}
