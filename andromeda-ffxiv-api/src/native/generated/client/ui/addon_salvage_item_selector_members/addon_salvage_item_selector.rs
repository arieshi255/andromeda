// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SalvageItem {
  #[doc = "source-name: Inventory"]
  pub inventory: crate::native::client::game::InventoryType,
  #[doc = "source-name: Slot"]
  pub slot: i32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: NamePtr"]
  pub name_ptr: *const core::ffi::c_char,
  #[doc = "source-name: Quantity"]
  pub quantity: u32,
  #[doc = "source-name: JobIconId"]
  pub job_icon_id: u32,
  #[doc = "source-name: JobNamePtr"]
  pub job_name_ptr: *const core::ffi::c_char,
  #[doc = "source-name: Unknown28"]
  pub unknown28: u8,
  pub __tail: [u8; 7]
}
