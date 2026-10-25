// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkMessageBoxManager {
  pub __pad_0: [u8; 88],
  #[doc = "source-name: DialogueWrapper"]
  pub dialogue_wrapper: *mut crate::native::component::gui::atk_stage_members::DialogueStruct,
  #[doc = "source-name: ErrorSheet"]
  pub error_sheet: *mut crate::native::common::component::excel::ExcelSheet,
  #[doc = "source-name: OkText"]
  pub ok_text: *const core::ffi::c_char,
  #[doc = "source-name: CancelText"]
  pub cancel_text: *const core::ffi::c_char,
  #[doc = "source-name: YesText"]
  pub yes_text: *const core::ffi::c_char,
  #[doc = "source-name: NoText"]
  pub no_text: *const core::ffi::c_char,
  #[doc = "source-name: Unk88"]
  pub unk88: u8,
  #[doc = "source-name: Unk89"]
  pub unk89: u8,
  #[doc = "source-name: Unk8A"]
  pub unk8a: u8,
  pub __tail: [u8; 5]
}
