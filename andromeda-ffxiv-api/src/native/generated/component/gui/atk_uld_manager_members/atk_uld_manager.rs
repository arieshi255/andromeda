// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct DuplicateNodeInfo {
  #[doc = "source-name: NodeId"]
  pub node_id: u32,
  #[doc = "source-name: Count"]
  pub count: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DuplicateObjectList {
  #[doc = "source-name: NodeList"]
  pub node_list: *mut crate::native::component::gui::AtkComponentNode,
  #[doc = "source-name: NodeCount"]
  pub node_count: u32,
  pub __tail: [u8; 4]
}
