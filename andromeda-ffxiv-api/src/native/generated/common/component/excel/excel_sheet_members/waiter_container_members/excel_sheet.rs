// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WaiterEntry {
  #[doc = "source-name: Waiter"]
  pub waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter,
  #[doc = "source-name: Index"]
  pub index: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Next"]
  pub next: *mut crate::native::common::component::excel::excel_sheet_members::waiter_container_members::WaiterEntry
}
