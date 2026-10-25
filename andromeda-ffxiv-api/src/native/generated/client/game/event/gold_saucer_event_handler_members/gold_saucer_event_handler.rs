// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EventContext {
  #[doc = "source-name: TextParameters"]
  pub text_parameters: crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter,
  #[doc = "source-name: ExcelSheetWaiter"]
  pub excel_sheet_waiter: crate::native::common::component::excel::ExcelSheetWaiter,
  pub __pad_0: [u8; 24],
  #[doc = "source-name: ExcelSheet"]
  pub excel_sheet: *mut crate::native::common::component::excel::ExcelSheet,
  #[doc = "source-name: EventHandler"]
  pub event_handler: *mut crate::native::client::game::event::EventHandler,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: SelectedOption"]
  pub selected_option: i32,
  #[doc = "source-name: ValueCount"]
  pub value_count: i32,
  #[doc = "source-name: _values"]
  pub _values: [u32; 10],
  pub __tail: [u8; 92]
}
