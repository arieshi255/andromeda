// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EventEffectRangeLayoutInstance {
  pub __storage: [u8; 4720]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
  #[doc = "source-name: EffectBoundsCenter"]
  pub const EFFECT_BOUNDS_CENTER_OFFSET: usize = 160;
  #[doc = "source-name: EffectBoundsCenter"]
  pub unsafe fn effect_bounds_center(&self) -> crate::native::interop::framework::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EFFECT_BOUNDS_CENTER_OFFSET).cast())
  }
  #[doc = "source-name: EffectBoundsCenter"]
  pub unsafe fn set_effect_bounds_center(&mut self, value: crate::native::interop::framework::Vector3) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EFFECT_BOUNDS_CENTER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventEffectRangeLayoutInstance {
  #[doc = "source-name: EffectBoundsRadius"]
  pub const EFFECT_BOUNDS_RADIUS_OFFSET: usize = 172;
  #[doc = "source-name: EffectBoundsRadius"]
  pub unsafe fn effect_bounds_radius(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EFFECT_BOUNDS_RADIUS_OFFSET).cast())
  }
  #[doc = "source-name: EffectBoundsRadius"]
  pub unsafe fn set_effect_bounds_radius(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EFFECT_BOUNDS_RADIUS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventEffectRangeLayoutInstance {
  #[doc = "source-name: EffectFarClipBegin"]
  pub const EFFECT_FAR_CLIP_BEGIN_OFFSET: usize = 152;
  #[doc = "source-name: EffectFarClipBegin"]
  pub unsafe fn effect_far_clip_begin(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EFFECT_FAR_CLIP_BEGIN_OFFSET).cast())
  }
  #[doc = "source-name: EffectFarClipBegin"]
  pub unsafe fn set_effect_far_clip_begin(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EFFECT_FAR_CLIP_BEGIN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventEffectRangeLayoutInstance {
  #[doc = "source-name: EffectFarClipEnd"]
  pub const EFFECT_FAR_CLIP_END_OFFSET: usize = 156;
  #[doc = "source-name: EffectFarClipEnd"]
  pub unsafe fn effect_far_clip_end(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EFFECT_FAR_CLIP_END_OFFSET).cast())
  }
  #[doc = "source-name: EffectFarClipEnd"]
  pub unsafe fn set_effect_far_clip_end(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EFFECT_FAR_CLIP_END_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventEffectRangeLayoutInstance {
  #[doc = "source-name: EffectPointSpacing"]
  pub const EFFECT_POINT_SPACING_OFFSET: usize = 148;
  #[doc = "source-name: EffectPointSpacing"]
  pub unsafe fn effect_point_spacing(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EFFECT_POINT_SPACING_OFFSET).cast())
  }
  #[doc = "source-name: EffectPointSpacing"]
  pub unsafe fn set_effect_point_spacing(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EFFECT_POINT_SPACING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventEffectRangeLayoutInstance {
  #[doc = "source-name: EffectsEnabled"]
  pub const EFFECTS_ENABLED_OFFSET: usize = 176;
  #[doc = "source-name: EffectsEnabled"]
  pub unsafe fn effects_enabled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EFFECTS_ENABLED_OFFSET).cast())
  }
  #[doc = "source-name: EffectsEnabled"]
  pub unsafe fn set_effects_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EFFECTS_ENABLED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::layer::event_effect_range_layout_instance_members::EventEffectRangeLayoutInstanceVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::event_effect_range_layout_instance_members::EventEffectRangeLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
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
impl EventEffectRangeLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.VirtualTable"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: TriggerBoxLayoutInstance.VirtualTable"]  pub unsafe fn base_trigger_box_layout_instance_virtual_table_ptr(&self) -> *const *mut crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
