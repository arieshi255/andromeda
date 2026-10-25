// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ShowHideRangeLayoutInstance {
  pub __storage: [u8; 160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShowHideRangeLayoutInstance {
  #[doc = "source-name: Active"]
  pub const ACTIVE_OFFSET: usize = 144;
  #[doc = "source-name: Active"]
  pub unsafe fn active(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_OFFSET).cast())
  }
  #[doc = "source-name: Active"]
  pub unsafe fn set_active(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ACTIVE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShowHideRangeLayoutInstance {
  #[doc = "source-name: LayerSetReferenceCount"]
  pub const LAYER_SET_REFERENCE_COUNT_OFFSET: usize = 128;
  #[doc = "source-name: LayerSetReferenceCount"]
  pub unsafe fn layer_set_reference_count(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LAYER_SET_REFERENCE_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LayerSetReferenceCount"]
  pub unsafe fn set_layer_set_reference_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LAYER_SET_REFERENCE_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShowHideRangeLayoutInstance {
  #[doc = "source-name: LayerSetReferences"]
  pub const LAYER_SET_REFERENCES_OFFSET: usize = 136;
  #[doc = "source-name: LayerSetReferences"]
  pub unsafe fn layer_set_references(&self) -> *mut u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LAYER_SET_REFERENCES_OFFSET).cast())
  }
  #[doc = "source-name: LayerSetReferences"]
  pub unsafe fn set_layer_set_references(&mut self, value: *mut u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LAYER_SET_REFERENCES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShowHideRangeLayoutInstance {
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
impl ShowHideRangeLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::show_hide_range_layout_instance_members::ShowHideRangeLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ShowHideRangeLayoutInstance {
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
impl ShowHideRangeLayoutInstance {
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
impl ShowHideRangeLayoutInstance {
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
impl ShowHideRangeLayoutInstance {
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
impl ShowHideRangeLayoutInstance {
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
impl ShowHideRangeLayoutInstance {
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
impl ShowHideRangeLayoutInstance {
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
impl ShowHideRangeLayoutInstance {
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
impl ShowHideRangeLayoutInstance {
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
impl ShowHideRangeLayoutInstance {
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
impl ShowHideRangeLayoutInstance {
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
impl ShowHideRangeLayoutInstance {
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
impl ShowHideRangeLayoutInstance {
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
impl ShowHideRangeLayoutInstance {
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
impl ShowHideRangeLayoutInstance {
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
impl ShowHideRangeLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.VirtualTable"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: TriggerBoxLayoutInstance.VirtualTable"]  pub unsafe fn base_trigger_box_layout_instance_virtual_table_ptr(&self) -> *const *mut crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
