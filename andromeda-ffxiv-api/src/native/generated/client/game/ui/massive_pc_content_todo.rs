// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MassivePcContentTodo {
  #[doc = "source-name: ExcelSheetWaiter"]
  pub excel_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter,
  #[doc = "source-name: Director"]
  pub director: *mut crate::native::client::game::massive_pc_content::MassivePcContentDirector,
  #[doc = "source-name: Title"]
  pub title: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Objective"]
  pub objective: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ReliefText"]
  pub relief_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: FullUpdatePending"]
  pub full_update_pending: u8,
  #[doc = "source-name: Shown"]
  pub shown: u8,
  pub __tail: [u8; 6]
}
