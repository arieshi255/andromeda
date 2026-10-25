// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Entry {
  pub __pad_0: [u8; 24],
  #[doc = "source-name: Checkbox"]
  pub checkbox: *mut crate::native::component::gui::AtkComponentBase,
  #[doc = "source-name: TitleNode"]
  pub title_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: ClickAreaNode"]
  pub click_area_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: Title"]
  pub title: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: IsActive"]
  pub is_active: u8,
  #[doc = "source-name: IsHovered"]
  pub is_hovered: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TooltipContext {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: RootNode"]
  pub root_node: *mut crate::native::component::gui::AtkResNode,
  #[doc = "source-name: TextNode"]
  pub text_node: *mut crate::native::component::gui::AtkTextNode,
  #[doc = "source-name: BackgroundNode"]
  pub background_node: *mut crate::native::component::gui::AtkResNode
}
