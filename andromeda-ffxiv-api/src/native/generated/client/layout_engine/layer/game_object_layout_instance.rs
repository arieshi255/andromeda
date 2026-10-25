// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GameObjectLayoutInstance {
  pub __storage: [u8; 160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObjectLayoutInstance {
  #[doc = "source-name: BaseId"]
  pub const BASE_ID_OFFSET: usize = 48;
  #[doc = "source-name: BaseId"]
  pub unsafe fn base_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BASE_ID_OFFSET).cast())
  }
  #[doc = "source-name: BaseId"]
  pub unsafe fn set_base_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BASE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObjectLayoutInstance {
  #[doc = "source-name: BoundInstanceId"]
  pub const BOUND_INSTANCE_ID_OFFSET: usize = 52;
  #[doc = "source-name: BoundInstanceId"]
  pub unsafe fn bound_instance_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BOUND_INSTANCE_ID_OFFSET).cast())
  }
  #[doc = "source-name: BoundInstanceId"]
  pub unsafe fn set_bound_instance_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BOUND_INSTANCE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObjectLayoutInstance {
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
impl GameObjectLayoutInstance {
  #[doc = "source-name: ObjectIndex"]
  pub const OBJECT_INDEX_OFFSET: usize = 56;
  #[doc = "source-name: ObjectIndex"]
  pub unsafe fn object_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ObjectIndex"]
  pub unsafe fn set_object_index(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECT_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObjectLayoutInstance {
  #[doc = "source-name: Rotation"]
  pub const ROTATION_OFFSET: usize = 128;
  #[doc = "source-name: Rotation"]
  pub unsafe fn rotation(&self) -> crate::native::common::math::Quaternion {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROTATION_OFFSET).cast())
  }
  #[doc = "source-name: Rotation"]
  pub unsafe fn set_rotation(&mut self, value: crate::native::common::math::Quaternion) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROTATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObjectLayoutInstance {
  #[doc = "source-name: Scale"]
  pub const SCALE_OFFSET: usize = 144;
  #[doc = "source-name: Scale"]
  pub unsafe fn scale(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCALE_OFFSET).cast())
  }
  #[doc = "source-name: Scale"]
  pub unsafe fn set_scale(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCALE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObjectLayoutInstance {
  #[doc = "source-name: Transform"]
  pub const TRANSFORM_OFFSET: usize = 64;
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
impl GameObjectLayoutInstance {
  #[doc = "source-name: Translation"]
  pub const TRANSLATION_OFFSET: usize = 112;
  #[doc = "source-name: Translation"]
  pub unsafe fn translation(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TRANSLATION_OFFSET).cast())
  }
  #[doc = "source-name: Translation"]
  pub unsafe fn set_translation(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TRANSLATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObjectLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::layer::game_object_layout_instance_members::GameObjectLayoutInstanceVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::game_object_layout_instance_members::GameObjectLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GameObjectLayoutInstance {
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
impl GameObjectLayoutInstance {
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
impl GameObjectLayoutInstance {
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
impl GameObjectLayoutInstance {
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
impl GameObjectLayoutInstance {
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
impl GameObjectLayoutInstance {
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
impl GameObjectLayoutInstance {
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
impl GameObjectLayoutInstance {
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
impl GameObjectLayoutInstance {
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
impl GameObjectLayoutInstance {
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
