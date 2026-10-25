// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EventObjectLayoutInstance {
  pub __storage: [u8; 176]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance"]
  pub const GAME_OBJECT_LAYOUT_INSTANCE_OFFSET: usize = 0;
  #[doc = "source-name: GameObjectLayoutInstance"]
  pub unsafe fn game_object_layout_instance(
    &self
  ) -> crate::native::client::layout_engine::layer::GameObjectLayoutInstance {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::GAME_OBJECT_LAYOUT_INSTANCE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: GameObjectLayoutInstance"]
  pub unsafe fn set_game_object_layout_instance(
    &mut self,
    value: crate::native::client::layout_engine::layer::GameObjectLayoutInstance
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GAME_OBJECT_LAYOUT_INSTANCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::layer::event_object_layout_instance_members::EventObjectLayoutInstanceVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::event_object_layout_instance_members::EventObjectLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.BaseId"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_BASE_ID_OFFSET: usize = 48;
  #[doc = "source-name: GameObjectLayoutInstance.BaseId"]
  pub unsafe fn base_game_object_layout_instance_base_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_BASE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.BoundInstanceId"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_BOUND_INSTANCE_ID_OFFSET: usize = 52;
  #[doc = "source-name: GameObjectLayoutInstance.BoundInstanceId"]
  pub unsafe fn base_game_object_layout_instance_bound_instance_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_BOUND_INSTANCE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.Flags1"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_FLAGS1_OFFSET: usize = 41;
  #[doc = "source-name: GameObjectLayoutInstance.Flags1"]
  pub unsafe fn base_game_object_layout_instance_flags1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_FLAGS1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.Flags2"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_FLAGS2_OFFSET: usize = 42;
  #[doc = "source-name: GameObjectLayoutInstance.Flags2"]
  pub unsafe fn base_game_object_layout_instance_flags2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_FLAGS2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.Flags3"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_FLAGS3_OFFSET: usize = 43;
  #[doc = "source-name: GameObjectLayoutInstance.Flags3"]
  pub unsafe fn base_game_object_layout_instance_flags3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_FLAGS3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.ILayoutInstance"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_I_LAYOUT_INSTANCE_OFFSET: usize = 0;
  #[doc = "source-name: GameObjectLayoutInstance.ILayoutInstance"]
  pub unsafe fn base_game_object_layout_instance_i_layout_instance_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::ILayoutInstance {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_I_LAYOUT_INSTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.Id"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_ID_OFFSET: usize = 24;
  #[doc = "source-name: GameObjectLayoutInstance.Id"]
  pub unsafe fn base_game_object_layout_instance_id_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::i_layout_instance_members::Identifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.IndexInPool"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET: usize = 36;
  #[doc = "source-name: GameObjectLayoutInstance.IndexInPool"]
  pub unsafe fn base_game_object_layout_instance_index_in_pool_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.IndexInPrefab"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET: usize = 40;
  #[doc = "source-name: GameObjectLayoutInstance.IndexInPrefab"]
  pub unsafe fn base_game_object_layout_instance_index_in_prefab_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.Layer"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_LAYER_OFFSET: usize = 8;
  #[doc = "source-name: GameObjectLayoutInstance.Layer"]
  pub unsafe fn base_game_object_layout_instance_layer_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::layer::LayerManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_LAYER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.Layout"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_LAYOUT_OFFSET: usize = 16;
  #[doc = "source-name: GameObjectLayoutInstance.Layout"]
  pub unsafe fn base_game_object_layout_instance_layout_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::LayoutManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_LAYOUT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.ObjectIndex"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_OBJECT_INDEX_OFFSET: usize = 56;
  #[doc = "source-name: GameObjectLayoutInstance.ObjectIndex"]
  pub unsafe fn base_game_object_layout_instance_object_index_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_OBJECT_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.Rotation"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_ROTATION_OFFSET: usize = 128;
  #[doc = "source-name: GameObjectLayoutInstance.Rotation"]
  pub unsafe fn base_game_object_layout_instance_rotation_ptr(&self) -> *const crate::native::common::math::Quaternion {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.Scale"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_SCALE_OFFSET: usize = 144;
  #[doc = "source-name: GameObjectLayoutInstance.Scale"]
  pub unsafe fn base_game_object_layout_instance_scale_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.SubId"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_SUB_ID_OFFSET: usize = 32;
  #[doc = "source-name: GameObjectLayoutInstance.SubId"]
  pub unsafe fn base_game_object_layout_instance_sub_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_SUB_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.Transform"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_TRANSFORM_OFFSET: usize = 64;
  #[doc = "source-name: GameObjectLayoutInstance.Transform"]
  pub unsafe fn base_game_object_layout_instance_transform_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::Transform {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_TRANSFORM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.Translation"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_TRANSLATION_OFFSET: usize = 112;
  #[doc = "source-name: GameObjectLayoutInstance.Translation"]
  pub unsafe fn base_game_object_layout_instance_translation_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_TRANSLATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventObjectLayoutInstance {
  #[doc = "source-name: GameObjectLayoutInstance.VirtualTable"]
  pub const BASE_GAME_OBJECT_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: GameObjectLayoutInstance.VirtualTable"]  pub unsafe fn base_game_object_layout_instance_virtual_table_ptr(&self) -> *const *mut crate::native::client::layout_engine::layer::game_object_layout_instance_members::GameObjectLayoutInstanceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_GAME_OBJECT_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
