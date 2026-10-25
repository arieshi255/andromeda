// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkUldComponentInfo {
  #[doc = "source-name: AtkUldObjectInfo"]
  pub atk_uld_object_info: crate::native::component::gui::AtkUldObjectInfo,
  #[doc = "source-name: ComponentType"]
  pub component_type: crate::native::component::gui::ComponentType,
  pub __tail: [u8; 7]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldComponentInfo {
  #[doc = "source-name: AtkUldObjectInfo.Id"]
  pub const BASE_ATK_ULD_OBJECT_INFO_ID_OFFSET: usize = 0;
  #[doc = "source-name: AtkUldObjectInfo.Id"]
  pub unsafe fn base_atk_uld_object_info_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ULD_OBJECT_INFO_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldComponentInfo {
  #[doc = "source-name: AtkUldObjectInfo.NodeCount"]
  pub const BASE_ATK_ULD_OBJECT_INFO_NODE_COUNT_OFFSET: usize = 4;
  #[doc = "source-name: AtkUldObjectInfo.NodeCount"]
  pub unsafe fn base_atk_uld_object_info_node_count_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ULD_OBJECT_INFO_NODE_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldComponentInfo {
  #[doc = "source-name: AtkUldObjectInfo.NodeList"]
  pub const BASE_ATK_ULD_OBJECT_INFO_NODE_LIST_OFFSET: usize = 8;
  #[doc = "source-name: AtkUldObjectInfo.NodeList"]
  pub unsafe fn base_atk_uld_object_info_node_list_ptr(
    &self
  ) -> *const *mut *mut crate::native::component::gui::AtkResNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_ULD_OBJECT_INFO_NODE_LIST_OFFSET)
      .cast()
  }
}
