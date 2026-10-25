// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct IndicatorNodesEntry {
  #[doc = "source-name: ResNode"]
  pub res_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: ImageNode"]
  pub image_node: *mut crate::native::component::gui::AtkImageNode
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct LocalizedIconInfo {
  #[doc = "source-name: Id"]
  pub id: u32,
  #[doc = "source-name: SubFolder"]
  pub sub_folder: crate::native::component::gui::IconSubFolder,
  #[doc = "source-name: CheckLoadedIconFirst"]
  pub check_loaded_icon_first: u8,
  pub __tail: [u8; 7]
}
