// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BgPartsLayoutInstance {
  pub __storage: [u8; 104]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgPartsLayoutInstance {
  #[doc = "source-name: AnalyticShapeDataCrc"]
  pub const ANALYTIC_SHAPE_DATA_CRC_OFFSET: usize = 68;
  #[doc = "source-name: AnalyticShapeDataCrc"]
  pub unsafe fn analytic_shape_data_crc(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANALYTIC_SHAPE_DATA_CRC_OFFSET).cast())
  }
  #[doc = "source-name: AnalyticShapeDataCrc"]
  pub unsafe fn set_analytic_shape_data_crc(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ANALYTIC_SHAPE_DATA_CRC_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgPartsLayoutInstance {
  #[doc = "source-name: BoundingSphereSize"]
  pub const BOUNDING_SPHERE_SIZE_OFFSET: usize = 88;
  #[doc = "source-name: BoundingSphereSize"]
  pub unsafe fn bounding_sphere_size(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BOUNDING_SPHERE_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: BoundingSphereSize"]
  pub unsafe fn set_bounding_sphere_size(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BOUNDING_SPHERE_SIZE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgPartsLayoutInstance {
  #[doc = "source-name: Collider"]
  pub const COLLIDER_OFFSET: usize = 56;
  #[doc = "source-name: Collider"]
  pub unsafe fn collider(&self) -> *mut crate::native::common::component::bg_collision::Collider {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLLIDER_OFFSET).cast())
  }
  #[doc = "source-name: Collider"]
  pub unsafe fn set_collider(&mut self, value: *mut crate::native::common::component::bg_collision::Collider) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COLLIDER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgPartsLayoutInstance {
  #[doc = "source-name: CollisionMaterialIdHigh"]
  pub const COLLISION_MATERIAL_ID_HIGH_OFFSET: usize = 80;
  #[doc = "source-name: CollisionMaterialIdHigh"]
  pub unsafe fn collision_material_id_high(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::COLLISION_MATERIAL_ID_HIGH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CollisionMaterialIdHigh"]
  pub unsafe fn set_collision_material_id_high(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COLLISION_MATERIAL_ID_HIGH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgPartsLayoutInstance {
  #[doc = "source-name: CollisionMaterialIdLow"]
  pub const COLLISION_MATERIAL_ID_LOW_OFFSET: usize = 72;
  #[doc = "source-name: CollisionMaterialIdLow"]
  pub unsafe fn collision_material_id_low(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::COLLISION_MATERIAL_ID_LOW_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CollisionMaterialIdLow"]
  pub unsafe fn set_collision_material_id_low(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COLLISION_MATERIAL_ID_LOW_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgPartsLayoutInstance {
  #[doc = "source-name: CollisionMaterialMaskHigh"]
  pub const COLLISION_MATERIAL_MASK_HIGH_OFFSET: usize = 84;
  #[doc = "source-name: CollisionMaterialMaskHigh"]
  pub unsafe fn collision_material_mask_high(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::COLLISION_MATERIAL_MASK_HIGH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CollisionMaterialMaskHigh"]
  pub unsafe fn set_collision_material_mask_high(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COLLISION_MATERIAL_MASK_HIGH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgPartsLayoutInstance {
  #[doc = "source-name: CollisionMaterialMaskLow"]
  pub const COLLISION_MATERIAL_MASK_LOW_OFFSET: usize = 76;
  #[doc = "source-name: CollisionMaterialMaskLow"]
  pub unsafe fn collision_material_mask_low(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::COLLISION_MATERIAL_MASK_LOW_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CollisionMaterialMaskLow"]
  pub unsafe fn set_collision_material_mask_low(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COLLISION_MATERIAL_MASK_LOW_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgPartsLayoutInstance {
  #[doc = "source-name: CollisionMeshPathCrc"]
  pub const COLLISION_MESH_PATH_CRC_OFFSET: usize = 64;
  #[doc = "source-name: CollisionMeshPathCrc"]
  pub unsafe fn collision_mesh_path_crc(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLLISION_MESH_PATH_CRC_OFFSET).cast())
  }
  #[doc = "source-name: CollisionMeshPathCrc"]
  pub unsafe fn set_collision_mesh_path_crc(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COLLISION_MESH_PATH_CRC_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgPartsLayoutInstance {
  #[doc = "source-name: CollisionUpdateListener"]
  pub const COLLISION_UPDATE_LISTENER_OFFSET: usize = 96;
  #[doc = "source-name: CollisionUpdateListener"]
  pub unsafe fn collision_update_listener(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::COLLISION_UPDATE_LISTENER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CollisionUpdateListener"]
  pub unsafe fn set_collision_update_listener(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COLLISION_UPDATE_LISTENER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgPartsLayoutInstance {
  #[doc = "source-name: GraphicsObject"]
  pub const GRAPHICS_OBJECT_OFFSET: usize = 48;
  #[doc = "source-name: GraphicsObject"]
  pub unsafe fn graphics_object(&self) -> *mut crate::native::client::graphics::scene::BgObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRAPHICS_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: GraphicsObject"]
  pub unsafe fn set_graphics_object(&mut self, value: *mut crate::native::client::graphics::scene::BgObject) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GRAPHICS_OBJECT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgPartsLayoutInstance {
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
impl BgPartsLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::bg_parts_layout_instance_members::BgPartsLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BgPartsLayoutInstance {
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
impl BgPartsLayoutInstance {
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
impl BgPartsLayoutInstance {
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
impl BgPartsLayoutInstance {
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
impl BgPartsLayoutInstance {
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
impl BgPartsLayoutInstance {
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
impl BgPartsLayoutInstance {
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
impl BgPartsLayoutInstance {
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
impl BgPartsLayoutInstance {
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
impl BgPartsLayoutInstance {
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
