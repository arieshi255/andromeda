// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ExitRangeLayoutInstance {
  pub __storage: [u8; 160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExitRangeLayoutInstance {
  #[doc = "source-name: DestInstanceId"]
  pub const DEST_INSTANCE_ID_OFFSET: usize = 140;
  #[doc = "source-name: DestInstanceId"]
  pub unsafe fn dest_instance_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEST_INSTANCE_ID_OFFSET).cast())
  }
  #[doc = "source-name: DestInstanceId"]
  pub unsafe fn set_dest_instance_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DEST_INSTANCE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExitRangeLayoutInstance {
  #[doc = "source-name: ExitType"]
  pub const EXIT_TYPE_OFFSET: usize = 128;
  #[doc = "source-name: ExitType"]
  pub unsafe fn exit_type(&self) -> crate::native::client::layout_engine::layer::ExitRangeType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXIT_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: ExitType"]
  pub unsafe fn set_exit_type(&mut self, value: crate::native::client::layout_engine::layer::ExitRangeType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EXIT_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExitRangeLayoutInstance {
  #[doc = "source-name: Index"]
  pub const INDEX_OFFSET: usize = 136;
  #[doc = "source-name: Index"]
  pub unsafe fn index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INDEX_OFFSET).cast())
  }
  #[doc = "source-name: Index"]
  pub unsafe fn set_index(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExitRangeLayoutInstance {
  #[doc = "source-name: PlayerRunningDirection"]
  pub const PLAYER_RUNNING_DIRECTION_OFFSET: usize = 148;
  #[doc = "source-name: PlayerRunningDirection"]
  pub unsafe fn player_running_direction(&self) -> f32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::PLAYER_RUNNING_DIRECTION_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: PlayerRunningDirection"]
  pub unsafe fn set_player_running_direction(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PLAYER_RUNNING_DIRECTION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExitRangeLayoutInstance {
  #[doc = "source-name: ReturnInstanceId"]
  pub const RETURN_INSTANCE_ID_OFFSET: usize = 144;
  #[doc = "source-name: ReturnInstanceId"]
  pub unsafe fn return_instance_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RETURN_INSTANCE_ID_OFFSET).cast())
  }
  #[doc = "source-name: ReturnInstanceId"]
  pub unsafe fn set_return_instance_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RETURN_INSTANCE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExitRangeLayoutInstance {
  #[doc = "source-name: TerritoryType"]
  pub const TERRITORY_TYPE_OFFSET: usize = 134;
  #[doc = "source-name: TerritoryType"]
  pub unsafe fn territory_type(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TERRITORY_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: TerritoryType"]
  pub unsafe fn set_territory_type(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TERRITORY_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExitRangeLayoutInstance {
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
impl ExitRangeLayoutInstance {
  #[doc = "source-name: Unk9C"]
  pub const UNK9C_OFFSET: usize = 156;
  #[doc = "source-name: Unk9C"]
  pub unsafe fn unk9c(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK9C_OFFSET).cast())
  }
  #[doc = "source-name: Unk9C"]
  pub unsafe fn set_unk9c(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK9C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExitRangeLayoutInstance {
  #[doc = "source-name: UnkInstanceId"]
  pub const UNK_INSTANCE_ID_OFFSET: usize = 152;
  #[doc = "source-name: UnkInstanceId"]
  pub unsafe fn unk_instance_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_INSTANCE_ID_OFFSET).cast())
  }
  #[doc = "source-name: UnkInstanceId"]
  pub unsafe fn set_unk_instance_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_INSTANCE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExitRangeLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::layer::exit_range_layout_instance_members::ExitRangeLayoutInstanceVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::exit_range_layout_instance_members::ExitRangeLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExitRangeLayoutInstance {
  #[doc = "source-name: ZoneId"]
  pub const ZONE_ID_OFFSET: usize = 132;
  #[doc = "source-name: ZoneId"]
  pub unsafe fn zone_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ZONE_ID_OFFSET).cast())
  }
  #[doc = "source-name: ZoneId"]
  pub unsafe fn set_zone_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ZONE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExitRangeLayoutInstance {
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
impl ExitRangeLayoutInstance {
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
impl ExitRangeLayoutInstance {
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
impl ExitRangeLayoutInstance {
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
impl ExitRangeLayoutInstance {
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
impl ExitRangeLayoutInstance {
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
impl ExitRangeLayoutInstance {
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
impl ExitRangeLayoutInstance {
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
impl ExitRangeLayoutInstance {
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
impl ExitRangeLayoutInstance {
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
impl ExitRangeLayoutInstance {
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
impl ExitRangeLayoutInstance {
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
impl ExitRangeLayoutInstance {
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
impl ExitRangeLayoutInstance {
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
impl ExitRangeLayoutInstance {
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
impl ExitRangeLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.VirtualTable"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: TriggerBoxLayoutInstance.VirtualTable"]  pub unsafe fn base_trigger_box_layout_instance_virtual_table_ptr(&self) -> *const *mut crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ExitRangeType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExitRangeType {
  #[doc = "source-name: Invisible"]
  pub const INVISIBLE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExitRangeType {
  #[doc = "source-name: ZoneLine"]
  pub const ZONE_LINE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExitRangeType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
