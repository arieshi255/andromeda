// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CollisionBoxLayoutInstance {
  pub __storage: [u8; 160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: CollisionUpdateListener"]
  pub const COLLISION_UPDATE_LISTENER_OFFSET: usize = 152;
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
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: LayerMaskIs43h"]
  pub const LAYER_MASK_IS43H_OFFSET: usize = 148;
  #[doc = "source-name: LayerMaskIs43h"]
  pub unsafe fn layer_mask_is43h(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAYER_MASK_IS43H_OFFSET).cast())
  }
  #[doc = "source-name: LayerMaskIs43h"]
  pub unsafe fn set_layer_mask_is43h(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LAYER_MASK_IS43H_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: MaterialIdHigh"]
  pub const MATERIAL_ID_HIGH_OFFSET: usize = 136;
  #[doc = "source-name: MaterialIdHigh"]
  pub unsafe fn material_id_high(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIAL_ID_HIGH_OFFSET).cast())
  }
  #[doc = "source-name: MaterialIdHigh"]
  pub unsafe fn set_material_id_high(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MATERIAL_ID_HIGH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: MaterialIdLow"]
  pub const MATERIAL_ID_LOW_OFFSET: usize = 128;
  #[doc = "source-name: MaterialIdLow"]
  pub unsafe fn material_id_low(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIAL_ID_LOW_OFFSET).cast())
  }
  #[doc = "source-name: MaterialIdLow"]
  pub unsafe fn set_material_id_low(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MATERIAL_ID_LOW_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: MaterialMaskHigh"]
  pub const MATERIAL_MASK_HIGH_OFFSET: usize = 140;
  #[doc = "source-name: MaterialMaskHigh"]
  pub unsafe fn material_mask_high(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIAL_MASK_HIGH_OFFSET).cast())
  }
  #[doc = "source-name: MaterialMaskHigh"]
  pub unsafe fn set_material_mask_high(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MATERIAL_MASK_HIGH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: MaterialMaskLow"]
  pub const MATERIAL_MASK_LOW_OFFSET: usize = 132;
  #[doc = "source-name: MaterialMaskLow"]
  pub unsafe fn material_mask_low(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIAL_MASK_LOW_OFFSET).cast())
  }
  #[doc = "source-name: MaterialMaskLow"]
  pub unsafe fn set_material_mask_low(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MATERIAL_MASK_LOW_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: PcbPathCrc"]
  pub const PCB_PATH_CRC_OFFSET: usize = 144;
  #[doc = "source-name: PcbPathCrc"]
  pub unsafe fn pcb_path_crc(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PCB_PATH_CRC_OFFSET).cast())
  }
  #[doc = "source-name: PcbPathCrc"]
  pub unsafe fn set_pcb_path_crc(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PCB_PATH_CRC_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance"]
  pub const TRIGGER_BOX_LAYOUT_INSTANCE_OFFSET: usize = 0;
  #[doc = "source-name: TriggerBoxLayoutInstance"]
  pub unsafe fn trigger_box_layout_instance(
    &self
  ) -> crate::native::client::layout_engine::layer::TriggerBoxLayoutInstance {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TRIGGER_BOX_LAYOUT_INSTANCE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TriggerBoxLayoutInstance"]
  pub unsafe fn set_trigger_box_layout_instance(
    &mut self,
    value: crate::native::client::layout_engine::layer::TriggerBoxLayoutInstance
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TRIGGER_BOX_LAYOUT_INSTANCE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::collision_box_layout_instance_members::CollisionBoxLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.Collider"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_COLLIDER_OFFSET: usize = 48;
  #[doc = "source-name: TriggerBoxLayoutInstance.Collider"]
  pub unsafe fn base_trigger_box_layout_instance_collider_ptr(
    &self
  ) -> *const *mut crate::native::common::component::bg_collision::Collider {
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_COLLIDER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.Flags1"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_FLAGS1_OFFSET: usize = 41;
  #[doc = "source-name: TriggerBoxLayoutInstance.Flags1"]
  pub unsafe fn base_trigger_box_layout_instance_flags1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_FLAGS1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.Flags2"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_FLAGS2_OFFSET: usize = 42;
  #[doc = "source-name: TriggerBoxLayoutInstance.Flags2"]
  pub unsafe fn base_trigger_box_layout_instance_flags2_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_FLAGS2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.Flags3"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_FLAGS3_OFFSET: usize = 43;
  #[doc = "source-name: TriggerBoxLayoutInstance.Flags3"]
  pub unsafe fn base_trigger_box_layout_instance_flags3_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_FLAGS3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.FlagsActive"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_FLAGS_ACTIVE_OFFSET: usize = 120;
  #[doc = "source-name: TriggerBoxLayoutInstance.FlagsActive"]
  pub unsafe fn base_trigger_box_layout_instance_flags_active_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_FLAGS_ACTIVE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.FlagsType"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_FLAGS_TYPE_OFFSET: usize = 116;
  #[doc = "source-name: TriggerBoxLayoutInstance.FlagsType"]
  pub unsafe fn base_trigger_box_layout_instance_flags_type_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_FLAGS_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.ILayoutInstance"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_I_LAYOUT_INSTANCE_OFFSET: usize = 0;
  #[doc = "source-name: TriggerBoxLayoutInstance.ILayoutInstance"]
  pub unsafe fn base_trigger_box_layout_instance_i_layout_instance_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::ILayoutInstance {
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_I_LAYOUT_INSTANCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.Id"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_ID_OFFSET: usize = 24;
  #[doc = "source-name: TriggerBoxLayoutInstance.Id"]
  pub unsafe fn base_trigger_box_layout_instance_id_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::i_layout_instance_members::Identifier {
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.IndexInPool"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET: usize = 36;
  #[doc = "source-name: TriggerBoxLayoutInstance.IndexInPool"]
  pub unsafe fn base_trigger_box_layout_instance_index_in_pool_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_INDEX_IN_POOL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.IndexInPrefab"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET: usize = 40;
  #[doc = "source-name: TriggerBoxLayoutInstance.IndexInPrefab"]
  pub unsafe fn base_trigger_box_layout_instance_index_in_prefab_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_INDEX_IN_PREFAB_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.Layer"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_LAYER_OFFSET: usize = 8;
  #[doc = "source-name: TriggerBoxLayoutInstance.Layer"]
  pub unsafe fn base_trigger_box_layout_instance_layer_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::layer::LayerManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_LAYER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.Layout"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_LAYOUT_OFFSET: usize = 16;
  #[doc = "source-name: TriggerBoxLayoutInstance.Layout"]
  pub unsafe fn base_trigger_box_layout_instance_layout_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::LayoutManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_LAYOUT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.Priority"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_PRIORITY_OFFSET: usize = 112;
  #[doc = "source-name: TriggerBoxLayoutInstance.Priority"]
  pub unsafe fn base_trigger_box_layout_instance_priority_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_PRIORITY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.SubId"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_SUB_ID_OFFSET: usize = 32;
  #[doc = "source-name: TriggerBoxLayoutInstance.SubId"]
  pub unsafe fn base_trigger_box_layout_instance_sub_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_SUB_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.Transform"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_TRANSFORM_OFFSET: usize = 64;
  #[doc = "source-name: TriggerBoxLayoutInstance.Transform"]
  pub unsafe fn base_trigger_box_layout_instance_transform_ptr(
    &self
  ) -> *const crate::native::client::layout_engine::Transform {
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_TRANSFORM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CollisionBoxLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.VirtualTable"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: TriggerBoxLayoutInstance.VirtualTable"]  pub unsafe fn base_trigger_box_layout_instance_virtual_table_ptr(&self) -> *const *mut crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
