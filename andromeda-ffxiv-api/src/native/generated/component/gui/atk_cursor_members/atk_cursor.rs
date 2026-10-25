// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CursorType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: Arrow"]
  pub const ARROW: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: Attack"]
  pub const ATTACK: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: Boot"]
  pub const BOOT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: ChatBubble"]
  pub const CHAT_BUBBLE: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: ChatPointer"]
  pub const CHAT_POINTER: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: Clickable"]
  pub const CLICKABLE: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: Grab"]
  pub const GRAB: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: Hand"]
  pub const HAND: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: Hidden"]
  pub const HIDDEN: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: Interact"]
  pub const INTERACT: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: NoAccess"]
  pub const NO_ACCESS: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: ResizeNESW"]
  pub const RESIZE_NESW: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: ResizeNS"]
  pub const RESIZE_NS: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: ResizeNWSE"]
  pub const RESIZE_NWSE: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: ResizeWE"]
  pub const RESIZE_WE: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: Search"]
  pub const SEARCH: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: TextClick"]
  pub const TEXT_CLICK: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  #[doc = "source-name: TextInput"]
  pub const TEXT_INPUT: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CursorType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
