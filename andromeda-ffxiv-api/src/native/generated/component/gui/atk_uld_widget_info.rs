// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AlignmentType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlignmentType {
  #[doc = "source-name: Bottom"]
  pub const BOTTOM: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlignmentType {
  #[doc = "source-name: BottomLeft"]
  pub const BOTTOM_LEFT: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlignmentType {
  #[doc = "source-name: BottomRight"]
  pub const BOTTOM_RIGHT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlignmentType {
  #[doc = "source-name: Center"]
  pub const CENTER: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlignmentType {
  #[doc = "source-name: Left"]
  pub const LEFT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlignmentType {
  #[doc = "source-name: Right"]
  pub const RIGHT: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlignmentType {
  #[doc = "source-name: Top"]
  pub const TOP: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlignmentType {
  #[doc = "source-name: TopLeft"]
  pub const TOP_LEFT: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlignmentType {
  #[doc = "source-name: TopRight"]
  pub const TOP_RIGHT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AlignmentType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkUldWidgetInfo {
  #[doc = "source-name: AtkUldObjectInfo"]
  pub atk_uld_object_info: crate::native::component::gui::AtkUldObjectInfo,
  #[doc = "source-name: WidgetAlignment"]
  pub widget_alignment: crate::native::component::gui::AtkWidgetAlignment
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkUldWidgetInfo {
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
impl AtkUldWidgetInfo {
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
impl AtkUldWidgetInfo {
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

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AtkWidgetAlignment {
  #[doc = "source-name: AlignmentType"]
  pub alignment_type: crate::native::component::gui::AlignmentType,
  #[doc = "source-name: X"]
  pub x: f32,
  #[doc = "source-name: Y"]
  pub y: f32,
  pub __tail: [u8; 4]
}
