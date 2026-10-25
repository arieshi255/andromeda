// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CategoryItem {
  #[doc = "source-name: AtkComponentListItemRenderer"]
  pub atk_component_list_item_renderer: *mut crate::native::component::gui::AtkComponentListItemRenderer,
  #[doc = "source-name: NodeList"]
  pub node_list: *mut crate::native::component::gui::AtkComponentNode,
  #[doc = "source-name: NodeCount"]
  pub node_count: u16,
  #[doc = "source-name: NodeId"]
  pub node_id: u16,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ColumnNodeInfo {
  #[doc = "source-name: NodeId"]
  pub node_id: u32,
  #[doc = "source-name: ParentNodeId"]
  pub parent_node_id: u32,
  #[doc = "source-name: AtkResNode"]
  pub atk_res_node: *mut crate::native::component::gui::AtkResNode
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ListItem {
  #[doc = "source-name: Label"]
  pub label: *const core::ffi::c_char,
  #[doc = "source-name: AtkComponentListItemRenderer"]
  pub atk_component_list_item_renderer: *mut crate::native::component::gui::AtkComponentListItemRenderer,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: IsHighlighted"]
  pub is_highlighted: u8,
  #[doc = "source-name: IsDisabled"]
  pub is_disabled: u8,
  pub __tail: [u8; 2]
}
