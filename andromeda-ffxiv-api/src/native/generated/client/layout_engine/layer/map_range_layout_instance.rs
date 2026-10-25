// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MapRangeFlag1(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag1 {
  #[doc = "source-name: DiscoveryEnabled"]
  pub const DISCOVERY_ENABLED: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag1 {
  #[doc = "source-name: MapEnabled"]
  pub const MAP_ENABLED: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag1 {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag1 {
  #[doc = "source-name: PlaceNameEnabled"]
  pub const PLACE_NAME_ENABLED: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag1 {
  #[doc = "source-name: RestBonusEffective"]
  pub const REST_BONUS_EFFECTIVE: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag1 {
  #[doc = "source-name: Unk0"]
  pub const UNK0: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag1 {
  #[doc = "source-name: Unk1"]
  pub const UNK1: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag1 {
  #[doc = "source-name: Unk2"]
  pub const UNK2: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag1 {
  #[doc = "source-name: Unk3"]
  pub const UNK3: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag1 {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MapRangeFlag2(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag2 {
  #[doc = "source-name: BGMEnabled"]
  pub const BGM_ENABLED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag2 {
  #[doc = "source-name: BGMPlayZoneInOnly"]
  pub const BGM_PLAY_ZONE_IN_ONLY: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag2 {
  #[doc = "source-name: FlyingDisabled"]
  pub const FLYING_DISABLED: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag2 {
  #[doc = "source-name: HousingEnabled"]
  pub const HOUSING_ENABLED: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag2 {
  #[doc = "source-name: LiftEnabled"]
  pub const LIFT_ENABLED: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag2 {
  #[doc = "source-name: LogFlyingHeightMaxErr"]
  pub const LOG_FLYING_HEIGHT_MAX_ERR: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag2 {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag2 {
  #[doc = "source-name: RestBonusEnabled"]
  pub const REST_BONUS_ENABLED: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag2 {
  #[doc = "source-name: WeatherEnabled"]
  pub const WEATHER_ENABLED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag2 {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MapRangeFlag3(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag3 {
  #[doc = "source-name: LalafellOnly"]
  pub const LALAFELL_ONLY: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag3 {
  #[doc = "source-name: MountsAndOrnamentsDisabled"]
  pub const MOUNTS_AND_ORNAMENTS_DISABLED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag3 {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag3 {
  #[doc = "source-name: Unk0"]
  pub const UNK0: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag3 {
  #[doc = "source-name: Unk3"]
  pub const UNK3: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag3 {
  #[doc = "source-name: Unk4"]
  pub const UNK4: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag3 {
  #[doc = "source-name: Unk5"]
  pub const UNK5: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag3 {
  #[doc = "source-name: Unk7"]
  pub const UNK7: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag3 {
  #[doc = "source-name: Unk8"]
  pub const UNK8: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeFlag3 {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MapRangeLayoutInstance {
  pub __storage: [u8; 160]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeLayoutInstance {
  #[doc = "source-name: BGM"]
  pub const BGM_OFFSET: usize = 140;
  #[doc = "source-name: BGM"]
  pub unsafe fn bgm(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BGM_OFFSET).cast())
  }
  #[doc = "source-name: BGM"]
  pub unsafe fn set_bgm(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BGM_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeLayoutInstance {
  #[doc = "source-name: DiscoveryId"]
  pub const DISCOVERY_ID_OFFSET: usize = 148;
  #[doc = "source-name: DiscoveryId"]
  pub unsafe fn discovery_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISCOVERY_ID_OFFSET).cast())
  }
  #[doc = "source-name: DiscoveryId"]
  pub unsafe fn set_discovery_id(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DISCOVERY_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeLayoutInstance {
  #[doc = "source-name: HousingBlockId"]
  pub const HOUSING_BLOCK_ID_OFFSET: usize = 149;
  #[doc = "source-name: HousingBlockId"]
  pub unsafe fn housing_block_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOUSING_BLOCK_ID_OFFSET).cast())
  }
  #[doc = "source-name: HousingBlockId"]
  pub unsafe fn set_housing_block_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HOUSING_BLOCK_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeLayoutInstance {
  #[doc = "source-name: Map"]
  pub const MAP_OFFSET: usize = 128;
  #[doc = "source-name: Map"]
  pub unsafe fn map(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_OFFSET).cast())
  }
  #[doc = "source-name: Map"]
  pub unsafe fn set_map(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeLayoutInstance {
  #[doc = "source-name: MapRangeFlags1"]
  pub const MAP_RANGE_FLAGS1_OFFSET: usize = 150;
  #[doc = "source-name: MapRangeFlags1"]
  pub unsafe fn map_range_flags1(&self) -> crate::native::client::layout_engine::layer::MapRangeFlag1 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_RANGE_FLAGS1_OFFSET).cast())
  }
  #[doc = "source-name: MapRangeFlags1"]
  pub unsafe fn set_map_range_flags1(&mut self, value: crate::native::client::layout_engine::layer::MapRangeFlag1) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAP_RANGE_FLAGS1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeLayoutInstance {
  #[doc = "source-name: MapRangeFlags2"]
  pub const MAP_RANGE_FLAGS2_OFFSET: usize = 151;
  #[doc = "source-name: MapRangeFlags2"]
  pub unsafe fn map_range_flags2(&self) -> crate::native::client::layout_engine::layer::MapRangeFlag2 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_RANGE_FLAGS2_OFFSET).cast())
  }
  #[doc = "source-name: MapRangeFlags2"]
  pub unsafe fn set_map_range_flags2(&mut self, value: crate::native::client::layout_engine::layer::MapRangeFlag2) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAP_RANGE_FLAGS2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeLayoutInstance {
  #[doc = "source-name: MapRangeFlags3"]
  pub const MAP_RANGE_FLAGS3_OFFSET: usize = 152;
  #[doc = "source-name: MapRangeFlags3"]
  pub unsafe fn map_range_flags3(&self) -> crate::native::client::layout_engine::layer::MapRangeFlag3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_RANGE_FLAGS3_OFFSET).cast())
  }
  #[doc = "source-name: MapRangeFlags3"]
  pub unsafe fn set_map_range_flags3(&mut self, value: crate::native::client::layout_engine::layer::MapRangeFlag3) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAP_RANGE_FLAGS3_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeLayoutInstance {
  #[doc = "source-name: PlaceNameBlock"]
  pub const PLACE_NAME_BLOCK_OFFSET: usize = 132;
  #[doc = "source-name: PlaceNameBlock"]
  pub unsafe fn place_name_block(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLACE_NAME_BLOCK_OFFSET).cast())
  }
  #[doc = "source-name: PlaceNameBlock"]
  pub unsafe fn set_place_name_block(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PLACE_NAME_BLOCK_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeLayoutInstance {
  #[doc = "source-name: PlaceNameSpot"]
  pub const PLACE_NAME_SPOT_OFFSET: usize = 136;
  #[doc = "source-name: PlaceNameSpot"]
  pub unsafe fn place_name_spot(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLACE_NAME_SPOT_OFFSET).cast())
  }
  #[doc = "source-name: PlaceNameSpot"]
  pub unsafe fn set_place_name_spot(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PLACE_NAME_SPOT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeLayoutInstance {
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
impl MapRangeLayoutInstance {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::layout_engine::layer::map_range_layout_instance_members::MapRangeLayoutInstanceVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::layer::map_range_layout_instance_members::MapRangeLayoutInstanceVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeLayoutInstance {
  #[doc = "source-name: Weather"]
  pub const WEATHER_OFFSET: usize = 144;
  #[doc = "source-name: Weather"]
  pub unsafe fn weather(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEATHER_OFFSET).cast())
  }
  #[doc = "source-name: Weather"]
  pub unsafe fn set_weather(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WEATHER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapRangeLayoutInstance {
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
impl MapRangeLayoutInstance {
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
impl MapRangeLayoutInstance {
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
impl MapRangeLayoutInstance {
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
impl MapRangeLayoutInstance {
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
impl MapRangeLayoutInstance {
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
impl MapRangeLayoutInstance {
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
impl MapRangeLayoutInstance {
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
impl MapRangeLayoutInstance {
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
impl MapRangeLayoutInstance {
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
impl MapRangeLayoutInstance {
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
impl MapRangeLayoutInstance {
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
impl MapRangeLayoutInstance {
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
impl MapRangeLayoutInstance {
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
impl MapRangeLayoutInstance {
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
impl MapRangeLayoutInstance {
  #[doc = "source-name: TriggerBoxLayoutInstance.VirtualTable"]
  pub const BASE_TRIGGER_BOX_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: TriggerBoxLayoutInstance.VirtualTable"]  pub unsafe fn base_trigger_box_layout_instance_virtual_table_ptr(&self) -> *const *mut crate::native::client::layout_engine::layer::trigger_box_layout_instance_members::TriggerBoxLayoutInstanceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_TRIGGER_BOX_LAYOUT_INSTANCE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
