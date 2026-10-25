// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FocusableNodeHolder {
  pub __pad_0: [u8; 40],
  #[doc = "source-name: Node"]
  pub node: *mut crate::native::component::gui::AtkCollisionNode
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ObjectiveTimerTextNodeData {
  #[doc = "source-name: Node"]
  pub node: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: StringArrayIndex"]
  pub string_array_index: u32,
  pub __tail: [u8; 4]
}
