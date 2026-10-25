// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LineVfxLayoutInstance {
  pub __storage: [u8; 160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxLayoutInstance {
  #[doc = "source-name: LineStyle"]
  pub const LINE_STYLE_OFFSET: usize = 112;
  #[doc = "source-name: LineStyle"]
  pub unsafe fn line_style(&self) -> crate::native::client::layout_engine::layer::LineVfxStyle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINE_STYLE_OFFSET).cast())
  }
  #[doc = "source-name: LineStyle"]
  pub unsafe fn set_line_style(&mut self, value: crate::native::client::layout_engine::layer::LineVfxStyle) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LINE_STYLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxLayoutInstance {
  #[doc = "source-name: RangeLayoutInstance"]
  pub const RANGE_LAYOUT_INSTANCE_OFFSET: usize = 0;
  #[doc = "source-name: RangeLayoutInstance"]
  pub unsafe fn range_layout_instance(&self) -> crate::native::client::layout_engine::layer::RangeLayoutInstance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RANGE_LAYOUT_INSTANCE_OFFSET).cast())
  }
  #[doc = "source-name: RangeLayoutInstance"]
  pub unsafe fn set_range_layout_instance(
    &mut self,
    value: crate::native::client::layout_engine::layer::RangeLayoutInstance
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RANGE_LAYOUT_INSTANCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::layer::line_vfx_layout_instance_members::LineVfxLayoutInstanceVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::line_vfx_layout_instance_members::LineVfxLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxLayoutInstance {
  #[doc = "source-name: RangeLayoutInstance.Flags1"]
  pub const BASE_RANGE_LAYOUT_INSTANCE_FLAGS1_OFFSET: usize = 41;
  #[doc = "source-name: RangeLayoutInstance.Flags1"]
  pub unsafe fn base_range_layout_instance_flags1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RANGE_LAYOUT_INSTANCE_FLAGS1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxLayoutInstance {
  #[doc = "source-name: RangeLayoutInstance.Flags2"]
  pub const BASE_RANGE_LAYOUT_INSTANCE_FLAGS2_OFFSET: usize = 42;
  #[doc = "source-name: RangeLayoutInstance.Flags2"]
  pub unsafe fn base_range_layout_instance_flags2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RANGE_LAYOUT_INSTANCE_FLAGS2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxLayoutInstance {
  #[doc = "source-name: RangeLayoutInstance.Flags3"]
  pub const BASE_RANGE_LAYOUT_INSTANCE_FLAGS3_OFFSET: usize = 43;
  #[doc = "source-name: RangeLayoutInstance.Flags3"]
  pub unsafe fn base_range_layout_instance_flags3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RANGE_LAYOUT_INSTANCE_FLAGS3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxLayoutInstance {
  #[doc = "source-name: RangeLayoutInstance.ILayoutInstance"]
  pub const BASE_RANGE_LAYOUT_INSTANCE_I_LAYOUT_INSTANCE_OFFSET: usize = 0;
  #[doc = "source-name: RangeLayoutInstance.ILayoutInstance"]
  pub unsafe fn base_range_layout_instance_i_layout_instance_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::ILayoutInstance {
    (self as *const Self as *const u8)
      .add(Self::BASE_RANGE_LAYOUT_INSTANCE_I_LAYOUT_INSTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxLayoutInstance {
  #[doc = "source-name: RangeLayoutInstance.Id"]
  pub const BASE_RANGE_LAYOUT_INSTANCE_ID_OFFSET: usize = 24;
  #[doc = "source-name: RangeLayoutInstance.Id"]
  pub unsafe fn base_range_layout_instance_id_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::i_layout_instance_members::Identifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_RANGE_LAYOUT_INSTANCE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxLayoutInstance {
  #[doc = "source-name: RangeLayoutInstance.IndexInPool"]
  pub const BASE_RANGE_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET: usize = 36;
  #[doc = "source-name: RangeLayoutInstance.IndexInPool"]
  pub unsafe fn base_range_layout_instance_index_in_pool_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RANGE_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxLayoutInstance {
  #[doc = "source-name: RangeLayoutInstance.IndexInPrefab"]
  pub const BASE_RANGE_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET: usize = 40;
  #[doc = "source-name: RangeLayoutInstance.IndexInPrefab"]
  pub unsafe fn base_range_layout_instance_index_in_prefab_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RANGE_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxLayoutInstance {
  #[doc = "source-name: RangeLayoutInstance.Layer"]
  pub const BASE_RANGE_LAYOUT_INSTANCE_LAYER_OFFSET: usize = 8;
  #[doc = "source-name: RangeLayoutInstance.Layer"]
  pub unsafe fn base_range_layout_instance_layer_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::layer::LayerManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_RANGE_LAYOUT_INSTANCE_LAYER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxLayoutInstance {
  #[doc = "source-name: RangeLayoutInstance.Layout"]
  pub const BASE_RANGE_LAYOUT_INSTANCE_LAYOUT_OFFSET: usize = 16;
  #[doc = "source-name: RangeLayoutInstance.Layout"]
  pub unsafe fn base_range_layout_instance_layout_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::LayoutManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_RANGE_LAYOUT_INSTANCE_LAYOUT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxLayoutInstance {
  #[doc = "source-name: RangeLayoutInstance.SubId"]
  pub const BASE_RANGE_LAYOUT_INSTANCE_SUB_ID_OFFSET: usize = 32;
  #[doc = "source-name: RangeLayoutInstance.SubId"]
  pub unsafe fn base_range_layout_instance_sub_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RANGE_LAYOUT_INSTANCE_SUB_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxLayoutInstance {
  #[doc = "source-name: RangeLayoutInstance.Transform"]
  pub const BASE_RANGE_LAYOUT_INSTANCE_TRANSFORM_OFFSET: usize = 48;
  #[doc = "source-name: RangeLayoutInstance.Transform"]
  pub unsafe fn base_range_layout_instance_transform_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::Transform {
    (self as *const Self as *const u8)
      .add(Self::BASE_RANGE_LAYOUT_INSTANCE_TRANSFORM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxLayoutInstance {
  #[doc = "source-name: RangeLayoutInstance.Type"]
  pub const BASE_RANGE_LAYOUT_INSTANCE_TYPE__OFFSET: usize = 96;
  #[doc = "source-name: RangeLayoutInstance.Type"]
  pub unsafe fn base_range_layout_instance_type__ptr(
    &self
  ) -> *const crate::native::client::layout_engine::layer::RangeType {
    (self as *const Self as *const u8)
      .add(Self::BASE_RANGE_LAYOUT_INSTANCE_TYPE__OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxLayoutInstance {
  #[doc = "source-name: RangeLayoutInstance.VirtualTable"]
  pub const BASE_RANGE_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: RangeLayoutInstance.VirtualTable"]  pub unsafe fn base_range_layout_instance_virtual_table_ptr(&self) -> *const *mut crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_RANGE_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LineVfxStyle(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxStyle {
  #[doc = "source-name: Blue"]
  pub const BLUE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxStyle {
  #[doc = "source-name: Red"]
  pub const RED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxStyle {
  #[doc = "source-name: RedFar"]
  pub const RED_FAR: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LineVfxStyle {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
