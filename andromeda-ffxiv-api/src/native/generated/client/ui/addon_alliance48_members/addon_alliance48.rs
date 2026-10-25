// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Alliance48MemberStruct {
  #[doc = "source-name: AtkComponentBase"]
  pub atk_component_base: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: ClassJobImageNode"]
  pub class_job_image_node: *mut crate::native::component::gui::AtkImageNode,
  #[doc = "source-name: ClassJobIconUldAsset"]
  pub class_job_icon_uld_asset: *mut crate::native::component::gui::AtkUldAsset,
  #[doc = "source-name: AtkResNode"]
  pub atk_res_node: *mut crate::native::component::gui::AtkResNode,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Alliance48Struct {
  #[doc = "source-name: _members"]
  pub _members: [crate::native::client::ui::addon_alliance48_members::Alliance48MemberStruct; 8],
  #[doc = "source-name: ComponentBase"]
  pub component_base: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: HeaderText"]
  pub header_text: *mut crate::native::component::gui::AtkTextNode
}
