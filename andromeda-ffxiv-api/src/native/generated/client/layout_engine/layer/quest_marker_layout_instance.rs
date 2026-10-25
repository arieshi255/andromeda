// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct QuestMarkerLayoutInstance {
  pub __storage: [u8; 128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestMarkerLayoutInstance {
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
impl QuestMarkerLayoutInstance {
  #[doc = "source-name: Unk70"]
  pub const UNK70_OFFSET: usize = 112;
  #[doc = "source-name: Unk70"]
  pub unsafe fn unk70(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK70_OFFSET).cast())
  }
  #[doc = "source-name: Unk70"]
  pub unsafe fn set_unk70(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK70_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestMarkerLayoutInstance {
  #[doc = "source-name: Unk74"]
  pub const UNK74_OFFSET: usize = 116;
  #[doc = "source-name: Unk74"]
  pub unsafe fn unk74(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK74_OFFSET).cast())
  }
  #[doc = "source-name: Unk74"]
  pub unsafe fn set_unk74(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK74_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestMarkerLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::quest_marker_layout_instance_members::QuestMarkerLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestMarkerLayoutInstance {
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
impl QuestMarkerLayoutInstance {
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
impl QuestMarkerLayoutInstance {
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
impl QuestMarkerLayoutInstance {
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
impl QuestMarkerLayoutInstance {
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
impl QuestMarkerLayoutInstance {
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
impl QuestMarkerLayoutInstance {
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
impl QuestMarkerLayoutInstance {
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
impl QuestMarkerLayoutInstance {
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
impl QuestMarkerLayoutInstance {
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
impl QuestMarkerLayoutInstance {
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
impl QuestMarkerLayoutInstance {
  #[doc = "source-name: MarkerLayoutInstance.VirtualTable"]
  pub const BASE_MARKER_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: MarkerLayoutInstance.VirtualTable"]  pub unsafe fn base_marker_layout_instance_virtual_table_ptr(&self) -> *const *mut crate::native::client::layout_engine::layer::marker_layout_instance_members::MarkerLayoutInstanceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_MARKER_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
