// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CheckboxSlot {
  #[doc = "source-name: Type"]
  pub type_: crate::native::client::ui::SalvageDialogCheckboxType,
  pub __pad_0: [u8; 7],
  #[doc = "source-name: Checkbox"]
  pub checkbox: *mut crate::native::component::gui::AtkComponentCheckBox,
  #[doc = "source-name: IsCheckedCached"]
  pub is_checked_cached: u8,
  pub __tail: [u8; 7]
}
