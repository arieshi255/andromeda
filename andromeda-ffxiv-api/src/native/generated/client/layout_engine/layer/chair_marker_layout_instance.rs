// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ChairMarkerEnableFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerEnableFlags {
  #[doc = "source-name: Back"]
  pub const BACK: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerEnableFlags {
  #[doc = "source-name: Front"]
  pub const FRONT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerEnableFlags {
  #[doc = "source-name: Left"]
  pub const LEFT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerEnableFlags {
  #[doc = "source-name: Right"]
  pub const RIGHT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerEnableFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ChairMarkerLayoutInstance {
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerLayoutInstance {
  #[doc = "source-name: EnableFlags"]
  pub const ENABLE_FLAGS_OFFSET: usize = 112;
  #[doc = "source-name: EnableFlags"]
  pub unsafe fn enable_flags(&self) -> crate::native::client::layout_engine::layer::ChairMarkerEnableFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENABLE_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: EnableFlags"]
  pub unsafe fn set_enable_flags(
    &mut self,
    value: crate::native::client::layout_engine::layer::ChairMarkerEnableFlags
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENABLE_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerLayoutInstance {
  #[doc = "source-name: MarkerLayoutInstance"]
  pub const MARKER_LAYOUT_INSTANCE_OFFSET: usize = 0;
  #[doc = "source-name: MarkerLayoutInstance"]
  pub unsafe fn marker_layout_instance(&self) -> crate::native::client::layout_engine::layer::MarkerLayoutInstance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MARKER_LAYOUT_INSTANCE_OFFSET).cast())
  }
  #[doc = "source-name: MarkerLayoutInstance"]
  pub unsafe fn set_marker_layout_instance(
    &mut self,
    value: crate::native::client::layout_engine::layer::MarkerLayoutInstance
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MARKER_LAYOUT_INSTANCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerLayoutInstance {
  #[doc = "source-name: ObjectType"]
  pub const OBJECT_TYPE_OFFSET: usize = 116;
  #[doc = "source-name: ObjectType"]
  pub unsafe fn object_type(&self) -> crate::native::client::layout_engine::layer::ChairMarkerObjectType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECT_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: ObjectType"]
  pub unsafe fn set_object_type(&mut self, value: crate::native::client::layout_engine::layer::ChairMarkerObjectType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECT_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::chair_marker_layout_instance_members::ChairMarkerLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerLayoutInstance {
  #[doc = "source-name: MarkerLayoutInstance.Flags1"]
  pub const BASE_MARKER_LAYOUT_INSTANCE_FLAGS1_OFFSET: usize = 41;
  #[doc = "source-name: MarkerLayoutInstance.Flags1"]
  pub unsafe fn base_marker_layout_instance_flags1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_MARKER_LAYOUT_INSTANCE_FLAGS1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerLayoutInstance {
  #[doc = "source-name: MarkerLayoutInstance.Flags2"]
  pub const BASE_MARKER_LAYOUT_INSTANCE_FLAGS2_OFFSET: usize = 42;
  #[doc = "source-name: MarkerLayoutInstance.Flags2"]
  pub unsafe fn base_marker_layout_instance_flags2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_MARKER_LAYOUT_INSTANCE_FLAGS2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerLayoutInstance {
  #[doc = "source-name: MarkerLayoutInstance.Flags3"]
  pub const BASE_MARKER_LAYOUT_INSTANCE_FLAGS3_OFFSET: usize = 43;
  #[doc = "source-name: MarkerLayoutInstance.Flags3"]
  pub unsafe fn base_marker_layout_instance_flags3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_MARKER_LAYOUT_INSTANCE_FLAGS3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerLayoutInstance {
  #[doc = "source-name: MarkerLayoutInstance.ILayoutInstance"]
  pub const BASE_MARKER_LAYOUT_INSTANCE_I_LAYOUT_INSTANCE_OFFSET: usize = 0;
  #[doc = "source-name: MarkerLayoutInstance.ILayoutInstance"]
  pub unsafe fn base_marker_layout_instance_i_layout_instance_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::ILayoutInstance {
    (self as *const Self as *const u8)
      .add(Self::BASE_MARKER_LAYOUT_INSTANCE_I_LAYOUT_INSTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerLayoutInstance {
  #[doc = "source-name: MarkerLayoutInstance.Id"]
  pub const BASE_MARKER_LAYOUT_INSTANCE_ID_OFFSET: usize = 24;
  #[doc = "source-name: MarkerLayoutInstance.Id"]
  pub unsafe fn base_marker_layout_instance_id_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::i_layout_instance_members::Identifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_MARKER_LAYOUT_INSTANCE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerLayoutInstance {
  #[doc = "source-name: MarkerLayoutInstance.IndexInPool"]
  pub const BASE_MARKER_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET: usize = 36;
  #[doc = "source-name: MarkerLayoutInstance.IndexInPool"]
  pub unsafe fn base_marker_layout_instance_index_in_pool_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_MARKER_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerLayoutInstance {
  #[doc = "source-name: MarkerLayoutInstance.IndexInPrefab"]
  pub const BASE_MARKER_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET: usize = 40;
  #[doc = "source-name: MarkerLayoutInstance.IndexInPrefab"]
  pub unsafe fn base_marker_layout_instance_index_in_prefab_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_MARKER_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerLayoutInstance {
  #[doc = "source-name: MarkerLayoutInstance.Layer"]
  pub const BASE_MARKER_LAYOUT_INSTANCE_LAYER_OFFSET: usize = 8;
  #[doc = "source-name: MarkerLayoutInstance.Layer"]
  pub unsafe fn base_marker_layout_instance_layer_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::layer::LayerManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_MARKER_LAYOUT_INSTANCE_LAYER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerLayoutInstance {
  #[doc = "source-name: MarkerLayoutInstance.Layout"]
  pub const BASE_MARKER_LAYOUT_INSTANCE_LAYOUT_OFFSET: usize = 16;
  #[doc = "source-name: MarkerLayoutInstance.Layout"]
  pub unsafe fn base_marker_layout_instance_layout_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::LayoutManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_MARKER_LAYOUT_INSTANCE_LAYOUT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerLayoutInstance {
  #[doc = "source-name: MarkerLayoutInstance.SubId"]
  pub const BASE_MARKER_LAYOUT_INSTANCE_SUB_ID_OFFSET: usize = 32;
  #[doc = "source-name: MarkerLayoutInstance.SubId"]
  pub unsafe fn base_marker_layout_instance_sub_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_MARKER_LAYOUT_INSTANCE_SUB_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerLayoutInstance {
  #[doc = "source-name: MarkerLayoutInstance.Transform"]
  pub const BASE_MARKER_LAYOUT_INSTANCE_TRANSFORM_OFFSET: usize = 48;
  #[doc = "source-name: MarkerLayoutInstance.Transform"]
  pub unsafe fn base_marker_layout_instance_transform_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::Transform {
    (self as *const Self as *const u8)
      .add(Self::BASE_MARKER_LAYOUT_INSTANCE_TRANSFORM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerLayoutInstance {
  #[doc = "source-name: MarkerLayoutInstance.VirtualTable"]
  pub const BASE_MARKER_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: MarkerLayoutInstance.VirtualTable"]  pub unsafe fn base_marker_layout_instance_virtual_table_ptr(&self) -> *const *mut crate::native::client::layout_engine::layer::marker_layout_instance_members::MarkerLayoutInstanceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_MARKER_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ChairMarkerObjectType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerObjectType {
  #[doc = "source-name: Bed"]
  pub const BED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerObjectType {
  #[doc = "source-name: Chair"]
  pub const CHAIR: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChairMarkerObjectType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
