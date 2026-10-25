// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RaptureAtkColorDataManager {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: ColorSets"]
  pub color_sets: *mut crate::native::client::ui::rapture_atk_color_data_manager_members::ColorSet,
  #[doc = "source-name: NumColorSets"]
  pub num_color_sets: i32,
  #[doc = "source-name: IsLoaded"]
  pub is_loaded: u8,
  pub __tail: [u8; 3]
}
