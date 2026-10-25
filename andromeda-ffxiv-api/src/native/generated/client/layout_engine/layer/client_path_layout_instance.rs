// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ClientPathLayoutInstance {
  pub __storage: [u8; 2608]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: PathLayoutInstance"]
  pub const PATH_LAYOUT_INSTANCE_OFFSET: usize = 0;
  #[doc = "source-name: PathLayoutInstance"]
  pub unsafe fn path_layout_instance(&self) -> crate::native::client::layout_engine::layer::PathLayoutInstance {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PATH_LAYOUT_INSTANCE_OFFSET).cast())
  }
  #[doc = "source-name: PathLayoutInstance"]
  pub unsafe fn set_path_layout_instance(
    &mut self,
    value: crate::native::client::layout_engine::layer::PathLayoutInstance
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PATH_LAYOUT_INSTANCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: UnkA00"]
  pub const UNK_A00_OFFSET: usize = 2560;
  #[doc = "source-name: UnkA00"]
  pub unsafe fn unk_a00(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_A00_OFFSET).cast())
  }
  #[doc = "source-name: UnkA00"]
  pub unsafe fn set_unk_a00(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_A00_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: UnkA20"]
  pub const UNK_A20_OFFSET: usize = 2592;
  #[doc = "source-name: UnkA20"]
  pub unsafe fn unk_a20(&self) -> crate::native::interop::framework::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_A20_OFFSET).cast())
  }
  #[doc = "source-name: UnkA20"]
  pub unsafe fn set_unk_a20(&mut self, value: crate::native::interop::framework::Vector3) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_A20_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::client_path_layout_instance_members::ClientPathLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: PathLayoutInstance.Data"]
  pub const BASE_PATH_LAYOUT_INSTANCE_DATA_OFFSET: usize = 96;
  #[doc = "source-name: PathLayoutInstance.Data"]
  pub unsafe fn base_path_layout_instance_data_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::layer::path_layout_instance_members::ControlPointData {
    (self as *const Self as *const u8)
      .add(Self::BASE_PATH_LAYOUT_INSTANCE_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: PathLayoutInstance.Flags1"]
  pub const BASE_PATH_LAYOUT_INSTANCE_FLAGS1_OFFSET: usize = 41;
  #[doc = "source-name: PathLayoutInstance.Flags1"]
  pub unsafe fn base_path_layout_instance_flags1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PATH_LAYOUT_INSTANCE_FLAGS1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: PathLayoutInstance.Flags2"]
  pub const BASE_PATH_LAYOUT_INSTANCE_FLAGS2_OFFSET: usize = 42;
  #[doc = "source-name: PathLayoutInstance.Flags2"]
  pub unsafe fn base_path_layout_instance_flags2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PATH_LAYOUT_INSTANCE_FLAGS2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: PathLayoutInstance.Flags3"]
  pub const BASE_PATH_LAYOUT_INSTANCE_FLAGS3_OFFSET: usize = 43;
  #[doc = "source-name: PathLayoutInstance.Flags3"]
  pub unsafe fn base_path_layout_instance_flags3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PATH_LAYOUT_INSTANCE_FLAGS3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: PathLayoutInstance.ILayoutInstance"]
  pub const BASE_PATH_LAYOUT_INSTANCE_I_LAYOUT_INSTANCE_OFFSET: usize = 0;
  #[doc = "source-name: PathLayoutInstance.ILayoutInstance"]
  pub unsafe fn base_path_layout_instance_i_layout_instance_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::ILayoutInstance {
    (self as *const Self as *const u8)
      .add(Self::BASE_PATH_LAYOUT_INSTANCE_I_LAYOUT_INSTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: PathLayoutInstance.Id"]
  pub const BASE_PATH_LAYOUT_INSTANCE_ID_OFFSET: usize = 24;
  #[doc = "source-name: PathLayoutInstance.Id"]
  pub unsafe fn base_path_layout_instance_id_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::i_layout_instance_members::Identifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_PATH_LAYOUT_INSTANCE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: PathLayoutInstance.IndexInPool"]
  pub const BASE_PATH_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET: usize = 36;
  #[doc = "source-name: PathLayoutInstance.IndexInPool"]
  pub unsafe fn base_path_layout_instance_index_in_pool_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PATH_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: PathLayoutInstance.IndexInPrefab"]
  pub const BASE_PATH_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET: usize = 40;
  #[doc = "source-name: PathLayoutInstance.IndexInPrefab"]
  pub unsafe fn base_path_layout_instance_index_in_prefab_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PATH_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: PathLayoutInstance.Layer"]
  pub const BASE_PATH_LAYOUT_INSTANCE_LAYER_OFFSET: usize = 8;
  #[doc = "source-name: PathLayoutInstance.Layer"]
  pub unsafe fn base_path_layout_instance_layer_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::layer::LayerManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_PATH_LAYOUT_INSTANCE_LAYER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: PathLayoutInstance.Layout"]
  pub const BASE_PATH_LAYOUT_INSTANCE_LAYOUT_OFFSET: usize = 16;
  #[doc = "source-name: PathLayoutInstance.Layout"]
  pub unsafe fn base_path_layout_instance_layout_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::LayoutManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_PATH_LAYOUT_INSTANCE_LAYOUT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: PathLayoutInstance.SubId"]
  pub const BASE_PATH_LAYOUT_INSTANCE_SUB_ID_OFFSET: usize = 32;
  #[doc = "source-name: PathLayoutInstance.SubId"]
  pub unsafe fn base_path_layout_instance_sub_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PATH_LAYOUT_INSTANCE_SUB_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: PathLayoutInstance.Transform"]
  pub const BASE_PATH_LAYOUT_INSTANCE_TRANSFORM_OFFSET: usize = 48;
  #[doc = "source-name: PathLayoutInstance.Transform"]
  pub unsafe fn base_path_layout_instance_transform_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::Transform {
    (self as *const Self as *const u8)
      .add(Self::BASE_PATH_LAYOUT_INSTANCE_TRANSFORM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: PathLayoutInstance.Unk68"]
  pub const BASE_PATH_LAYOUT_INSTANCE_UNK68_OFFSET: usize = 104;
  #[doc = "source-name: PathLayoutInstance.Unk68"]
  pub unsafe fn base_path_layout_instance_unk68_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PATH_LAYOUT_INSTANCE_UNK68_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ClientPathLayoutInstance {
  #[doc = "source-name: PathLayoutInstance.VirtualTable"]
  pub const BASE_PATH_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: PathLayoutInstance.VirtualTable"]  pub unsafe fn base_path_layout_instance_virtual_table_ptr(&self) -> *const *mut crate::native::client::layout_engine::layer::path_layout_instance_members::PathLayoutInstanceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_PATH_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
