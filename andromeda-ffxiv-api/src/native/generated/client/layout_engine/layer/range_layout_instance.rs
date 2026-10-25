// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RangeLayoutInstance {
  pub __storage: [u8; 112]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeLayoutInstance {
  #[doc = "source-name: ILayoutInstance"]
  pub const I_LAYOUT_INSTANCE_OFFSET: usize = 0;
  #[doc = "source-name: ILayoutInstance"]
  pub unsafe fn i_layout_instance(&self) -> crate::native::client::layout_engine::ILayoutInstance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::I_LAYOUT_INSTANCE_OFFSET).cast())
  }
  #[doc = "source-name: ILayoutInstance"]
  pub unsafe fn set_i_layout_instance(&mut self, value: crate::native::client::layout_engine::ILayoutInstance) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::I_LAYOUT_INSTANCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeLayoutInstance {
  #[doc = "source-name: Transform"]
  pub const TRANSFORM_OFFSET: usize = 48;
  #[doc = "source-name: Transform"]
  pub unsafe fn transform(&self) -> crate::native::client::layout_engine::Transform {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSFORM_OFFSET).cast())
  }
  #[doc = "source-name: Transform"]
  pub unsafe fn set_transform(&mut self, value: crate::native::client::layout_engine::Transform) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TRANSFORM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeLayoutInstance {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 96;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(&self) -> crate::native::client::layout_engine::layer::RangeType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(&mut self, value: crate::native::client::layout_engine::layer::RangeType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::range_layout_instance_members::RangeLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Flags1"]
  pub const BASE_I_LAYOUT_INSTANCE_FLAGS1_OFFSET: usize = 41;
  #[doc = "source-name: ILayoutInstance.Flags1"]
  pub unsafe fn base_i_layout_instance_flags1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_FLAGS1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Flags2"]
  pub const BASE_I_LAYOUT_INSTANCE_FLAGS2_OFFSET: usize = 42;
  #[doc = "source-name: ILayoutInstance.Flags2"]
  pub unsafe fn base_i_layout_instance_flags2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_FLAGS2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Flags3"]
  pub const BASE_I_LAYOUT_INSTANCE_FLAGS3_OFFSET: usize = 43;
  #[doc = "source-name: ILayoutInstance.Flags3"]
  pub unsafe fn base_i_layout_instance_flags3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_FLAGS3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Id"]
  pub const BASE_I_LAYOUT_INSTANCE_ID_OFFSET: usize = 24;
  #[doc = "source-name: ILayoutInstance.Id"]
  pub unsafe fn base_i_layout_instance_id_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::i_layout_instance_members::Identifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeLayoutInstance {
  #[doc = "source-name: ILayoutInstance.IndexInPool"]
  pub const BASE_I_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET: usize = 36;
  #[doc = "source-name: ILayoutInstance.IndexInPool"]
  pub unsafe fn base_i_layout_instance_index_in_pool_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeLayoutInstance {
  #[doc = "source-name: ILayoutInstance.IndexInPrefab"]
  pub const BASE_I_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET: usize = 40;
  #[doc = "source-name: ILayoutInstance.IndexInPrefab"]
  pub unsafe fn base_i_layout_instance_index_in_prefab_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Layer"]
  pub const BASE_I_LAYOUT_INSTANCE_LAYER_OFFSET: usize = 8;
  #[doc = "source-name: ILayoutInstance.Layer"]
  pub unsafe fn base_i_layout_instance_layer_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::layer::LayerManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_LAYER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeLayoutInstance {
  #[doc = "source-name: ILayoutInstance.Layout"]
  pub const BASE_I_LAYOUT_INSTANCE_LAYOUT_OFFSET: usize = 16;
  #[doc = "source-name: ILayoutInstance.Layout"]
  pub unsafe fn base_i_layout_instance_layout_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::LayoutManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_LAYOUT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeLayoutInstance {
  #[doc = "source-name: ILayoutInstance.SubId"]
  pub const BASE_I_LAYOUT_INSTANCE_SUB_ID_OFFSET: usize = 32;
  #[doc = "source-name: ILayoutInstance.SubId"]
  pub unsafe fn base_i_layout_instance_sub_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_SUB_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeLayoutInstance {
  #[doc = "source-name: ILayoutInstance.VirtualTable"]
  pub const BASE_I_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ILayoutInstance.VirtualTable"]
  pub unsafe fn base_i_layout_instance_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::i_layout_instance_members::ILayoutInstanceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RangeType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeType {
  #[doc = "source-name: Box"]
  pub const BOX: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeType {
  #[doc = "source-name: Cylinder"]
  pub const CYLINDER: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeType {
  #[doc = "source-name: Plane"]
  pub const PLANE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeType {
  #[doc = "source-name: Sphere"]
  pub const SPHERE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RangeType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
