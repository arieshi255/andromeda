// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GearsetEntry {
  #[doc = "source-name: Index"]
  pub index: i32,
  #[doc = "source-name: JobIconId"]
  pub job_icon_id: u32,
  #[doc = "source-name: GearsetIconId"]
  pub gearset_icon_id: u32,
  #[doc = "source-name: GlamourPlateId"]
  pub glamour_plate_id: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: ItemLevelText"]
  pub item_level_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Name"]
  pub name: *const core::ffi::c_char,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::ui::misc::rapture_gearset_module_members::GearsetItemFlag,
  pub __tail: [u8; 11]
}
