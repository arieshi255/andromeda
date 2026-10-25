// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DetailUpdateData {
  #[doc = "source-name: OnlineStatusMask"]
  pub online_status_mask:
    crate::native::client::ui::info::info_proxy_common_list_members::character_data_members::OnlineStatus,
  #[doc = "source-name: LookingForPartyClassJobIdMask"]
  pub looking_for_party_class_job_id_mask: u64,
  #[doc = "source-name: ClassJobId"]
  pub class_job_id: u8,
  #[doc = "source-name: LanguageMask"]
  pub language_mask:
    crate::native::client::ui::info::info_proxy_common_list_members::character_data_members::LanguageMask,
  #[doc = "source-name: _searchComment"]
  pub _search_comment: [u8; 193],
  pub __tail: [u8; 5]
}
