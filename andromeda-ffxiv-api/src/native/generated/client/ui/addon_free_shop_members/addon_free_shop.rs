// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Item {
  #[doc = "source-name: ItemId"]
  pub item_id: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: Name"]
  pub name: *const core::ffi::c_char,
  #[doc = "source-name: RequirementText"]
  pub requirement_text: *const core::ffi::c_char,
  #[doc = "source-name: Index"]
  pub index: i32,
  #[doc = "source-name: ClassJobCategoryId"]
  pub class_job_category_id: u32,
  #[doc = "source-name: IsOwned"]
  pub is_owned: u8,
  #[doc = "source-name: IsUnavailable"]
  pub is_unavailable: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: IsNew"]
  pub is_new: u8,
  pub __tail: [u8; 4]
}
