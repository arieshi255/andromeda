// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HousingGuestBookEntry {
  #[doc = "source-name: Index"]
  pub index: i32,
  #[doc = "source-name: HasData"]
  pub has_data: u8,
  #[doc = "source-name: WasDelete"]
  pub was_delete: u8,
  #[doc = "source-name: IsInSameFreeCompanyAsOwner"]
  pub is_in_same_free_company_as_owner: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: ContentId"]
  pub content_id: u64,
  #[doc = "source-name: HomeWorld"]
  pub home_world: u16,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: Timestamp"]
  pub timestamp: i32,
  #[doc = "source-name: _characterName"]
  pub _character_name: [u8; 32],
  #[doc = "source-name: _message"]
  pub _message: [u8; 192],
  #[doc = "source-name: UnkF8"]
  pub unk_f8: u8,
  pub __tail: [u8; 7]
}
