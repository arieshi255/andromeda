// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CategoryNodeContainer {
  #[doc = "source-name: Node"]
  pub node: *mut crate::native::component::gui::AtkComponentNode,
  #[doc = "source-name: Component"]
  pub component: *mut crate::native::component::gui::AtkComponentRadioButton,
  #[doc = "source-name: TextNode"]
  pub text_node: *mut crate::native::component::gui::AtkTextNode
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ColumnNodeContainer {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: ComponentNode"]
  pub component_node: *mut crate::native::component::gui::AtkComponentNode,
  #[doc = "source-name: ItemNodes"]
  pub item_nodes: *mut crate::native::client::ui::addon_main_cross_members::ItemNodeContainer
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CommandCategoryData {
  #[doc = "source-name: Commands"]
  pub commands: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_addonmaincross_commanddata,
  #[doc = "source-name: SortId"]
  pub sort_id: i32,
  #[doc = "source-name: IsUnseen"]
  pub is_unseen: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CommandData {
  #[doc = "source-name: RowId"]
  pub row_id: i32,
  #[doc = "source-name: SortId"]
  pub sort_id: i32,
  #[doc = "source-name: IconId"]
  pub icon_id: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Label"]
  pub label: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: LabelWithPatchMark"]
  pub label_with_patch_mark: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: IsEnabled"]
  pub is_enabled: u8,
  #[doc = "source-name: IsUnseen"]
  pub is_unseen: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ItemNodeContainer {
  #[doc = "source-name: Node"]
  pub node: *mut crate::native::component::gui::AtkComponentNode,
  #[doc = "source-name: Component"]
  pub component: *mut crate::native::component::gui::AtkComponentButton,
  #[doc = "source-name: TextNode"]
  pub text_node: *mut crate::native::component::gui::AtkTextNode
}
