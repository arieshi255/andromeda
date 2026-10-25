// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct MapInfo {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: MapId"]
  pub map_id: u32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: Unk12"]
  pub unk12: u8,
  pub __tail: [u8; 5]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MemberInfo {
  #[doc = "source-name: MapInfo"]
  pub map_info: crate::native::client::ui::ui3d_module_members::MapInfo,
  #[doc = "source-name: BattleChara"]
  pub battle_chara: *mut crate::native::client::game::character::BattleChara,
  #[doc = "source-name: Unk20"]
  pub unk20: u8,
  pub __tail: [u8; 7]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MemberInfo {
  #[doc = "source-name: MapInfo.IconId"]
  pub const BASE_MAP_INFO_ICON_ID_OFFSET: usize = 12;
  #[doc = "source-name: MapInfo.IconId"]
  pub unsafe fn base_map_info_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_MAP_INFO_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MemberInfo {
  #[doc = "source-name: MapInfo.MapId"]
  pub const BASE_MAP_INFO_MAP_ID_OFFSET: usize = 8;
  #[doc = "source-name: MapInfo.MapId"]
  pub unsafe fn base_map_info_map_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_MAP_INFO_MAP_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MemberInfo {
  #[doc = "source-name: MapInfo.Unk12"]
  pub const BASE_MAP_INFO_UNK12_OFFSET: usize = 18;
  #[doc = "source-name: MapInfo.Unk12"]
  pub unsafe fn base_map_info_unk12_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_MAP_INFO_UNK12_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ObjectInfo {
  #[doc = "source-name: MapInfo"]
  pub map_info: crate::native::client::ui::ui3d_module_members::MapInfo,
  #[doc = "source-name: GameObject"]
  pub game_object: *mut crate::native::client::game::object::GameObject,
  #[doc = "source-name: NamePlatePos"]
  pub name_plate_pos: crate::native::common::math::Vector3,
  #[doc = "source-name: ObjectPosProjectedScreenSpace"]
  pub object_pos_projected_screen_space: crate::native::common::math::Vector3,
  #[doc = "source-name: DistanceFromCamera"]
  pub distance_from_camera: f32,
  #[doc = "source-name: DistanceFromPlayer"]
  pub distance_from_player: f32,
  #[doc = "source-name: Unk48"]
  pub unk48: u32,
  #[doc = "source-name: NamePlateScale"]
  pub name_plate_scale: u8,
  #[doc = "source-name: NamePlateObjectKind"]
  pub name_plate_object_kind: crate::native::client::ui::UIObjectKind,
  #[doc = "source-name: NamePlateObjectKindAdjusted"]
  pub name_plate_object_kind_adjusted: crate::native::client::ui::UIObjectKind,
  #[doc = "source-name: NamePlateIndex"]
  pub name_plate_index: u8,
  #[doc = "source-name: Unk50"]
  pub unk50: u8,
  #[doc = "source-name: SortPriority"]
  pub sort_priority: u8,
  pub __tail: [u8; 14]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectInfo {
  #[doc = "source-name: MapInfo.IconId"]
  pub const BASE_MAP_INFO_ICON_ID_OFFSET: usize = 12;
  #[doc = "source-name: MapInfo.IconId"]
  pub unsafe fn base_map_info_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_MAP_INFO_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectInfo {
  #[doc = "source-name: MapInfo.MapId"]
  pub const BASE_MAP_INFO_MAP_ID_OFFSET: usize = 8;
  #[doc = "source-name: MapInfo.MapId"]
  pub unsafe fn base_map_info_map_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_MAP_INFO_MAP_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ObjectInfo {
  #[doc = "source-name: MapInfo.Unk12"]
  pub const BASE_MAP_INFO_UNK12_OFFSET: usize = 18;
  #[doc = "source-name: MapInfo.Unk12"]
  pub unsafe fn base_map_info_unk12_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_MAP_INFO_UNK12_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct UnkInfo {
  #[doc = "source-name: MapInfo"]
  pub map_info: crate::native::client::ui::ui3d_module_members::MapInfo,
  pub __tail: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UnkInfo {
  #[doc = "source-name: MapInfo.IconId"]
  pub const BASE_MAP_INFO_ICON_ID_OFFSET: usize = 12;
  #[doc = "source-name: MapInfo.IconId"]
  pub unsafe fn base_map_info_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_MAP_INFO_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UnkInfo {
  #[doc = "source-name: MapInfo.MapId"]
  pub const BASE_MAP_INFO_MAP_ID_OFFSET: usize = 8;
  #[doc = "source-name: MapInfo.MapId"]
  pub unsafe fn base_map_info_map_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_MAP_INFO_MAP_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UnkInfo {
  #[doc = "source-name: MapInfo.Unk12"]
  pub const BASE_MAP_INFO_UNK12_OFFSET: usize = 18;
  #[doc = "source-name: MapInfo.Unk12"]
  pub unsafe fn base_map_info_unk12_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_MAP_INFO_UNK12_OFFSET)
      .cast()
  }
}
