// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap"]
  pub atk2d_map: crate::native::client::ui::Atk2DMap,
  #[doc = "source-name: _naviMapMarkers"]
  pub _navi_map_markers: [crate::native::client::ui::NaviMapMarker; 101],
  #[doc = "source-name: CompassFrame"]
  pub compass_frame: *mut crate::native::component::gui::AtkResNode,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: NorthLockedUp"]
  pub north_locked_up: u8,
  pub __tail: [u8; 3]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.CrosshairOriginX"]
  pub const BASE_ATK2D_MAP_CROSSHAIR_ORIGIN_X_OFFSET: usize = 56;
  #[doc = "source-name: Atk2DMap.CrosshairOriginX"]
  pub unsafe fn base_atk2d_map_crosshair_origin_x_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_CROSSHAIR_ORIGIN_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.CrosshairOriginY"]
  pub const BASE_ATK2D_MAP_CROSSHAIR_ORIGIN_Y_OFFSET: usize = 60;
  #[doc = "source-name: Atk2DMap.CrosshairOriginY"]
  pub unsafe fn base_atk2d_map_crosshair_origin_y_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_CROSSHAIR_ORIGIN_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.Height"]
  pub const BASE_ATK2D_MAP_HEIGHT_OFFSET: usize = 66;
  #[doc = "source-name: Atk2DMap.Height"]
  pub unsafe fn base_atk2d_map_height_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_HEIGHT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.MarkerPositionScaling"]
  pub const BASE_ATK2D_MAP_MARKER_POSITION_SCALING_OFFSET: usize = 44;
  #[doc = "source-name: Atk2DMap.MarkerPositionScaling"]
  pub unsafe fn base_atk2d_map_marker_position_scaling_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_MARKER_POSITION_SCALING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.MarkerRadiusScale"]
  pub const BASE_ATK2D_MAP_MARKER_RADIUS_SCALE_OFFSET: usize = 40;
  #[doc = "source-name: Atk2DMap.MarkerRadiusScale"]
  pub unsafe fn base_atk2d_map_marker_radius_scale_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_MARKER_RADIUS_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.PlayerCone"]
  pub const BASE_ATK2D_MAP_PLAYER_CONE_OFFSET: usize = 16;
  #[doc = "source-name: Atk2DMap.PlayerCone"]
  pub unsafe fn base_atk2d_map_player_cone_ptr(&self) -> *const *mut crate::native::component::gui::AtkImageNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_PLAYER_CONE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.PlayerConeRotation"]
  pub const BASE_ATK2D_MAP_PLAYER_CONE_ROTATION_OFFSET: usize = 52;
  #[doc = "source-name: Atk2DMap.PlayerConeRotation"]
  pub unsafe fn base_atk2d_map_player_cone_rotation_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_PLAYER_CONE_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.PlayerPin"]
  pub const BASE_ATK2D_MAP_PLAYER_PIN_OFFSET: usize = 8;
  #[doc = "source-name: Atk2DMap.PlayerPin"]
  pub unsafe fn base_atk2d_map_player_pin_ptr(&self) -> *const *mut crate::native::component::gui::AtkComponentNode {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_PLAYER_PIN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.PlayerPinRotation"]
  pub const BASE_ATK2D_MAP_PLAYER_PIN_ROTATION_OFFSET: usize = 48;
  #[doc = "source-name: Atk2DMap.PlayerPinRotation"]
  pub unsafe fn base_atk2d_map_player_pin_rotation_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_PLAYER_PIN_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.PlayerPositionX"]
  pub const BASE_ATK2D_MAP_PLAYER_POSITION_X_OFFSET: usize = 24;
  #[doc = "source-name: Atk2DMap.PlayerPositionX"]
  pub unsafe fn base_atk2d_map_player_position_x_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_PLAYER_POSITION_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.PlayerPositionY"]
  pub const BASE_ATK2D_MAP_PLAYER_POSITION_Y_OFFSET: usize = 28;
  #[doc = "source-name: Atk2DMap.PlayerPositionY"]
  pub unsafe fn base_atk2d_map_player_position_y_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_PLAYER_POSITION_Y_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.Unk44"]
  pub const BASE_ATK2D_MAP_UNK44_OFFSET: usize = 68;
  #[doc = "source-name: Atk2DMap.Unk44"]
  pub unsafe fn base_atk2d_map_unk44_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_UNK44_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.Unk46"]
  pub const BASE_ATK2D_MAP_UNK46_OFFSET: usize = 70;
  #[doc = "source-name: Atk2DMap.Unk46"]
  pub unsafe fn base_atk2d_map_unk46_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_UNK46_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.Unk48"]
  pub const BASE_ATK2D_MAP_UNK48_OFFSET: usize = 72;
  #[doc = "source-name: Atk2DMap.Unk48"]
  pub unsafe fn base_atk2d_map_unk48_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_UNK48_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.Unk4A"]
  pub const BASE_ATK2D_MAP_UNK4A_OFFSET: usize = 74;
  #[doc = "source-name: Atk2DMap.Unk4A"]
  pub unsafe fn base_atk2d_map_unk4a_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_UNK4A_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.Width"]
  pub const BASE_ATK2D_MAP_WIDTH_OFFSET: usize = 64;
  #[doc = "source-name: Atk2DMap.Width"]
  pub unsafe fn base_atk2d_map_width_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_WIDTH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.X"]
  pub const BASE_ATK2D_MAP_X_OFFSET: usize = 32;
  #[doc = "source-name: Atk2DMap.X"]
  pub unsafe fn base_atk2d_map_x_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_X_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DNaviMap {
  #[doc = "source-name: Atk2DMap.Y"]
  pub const BASE_ATK2D_MAP_Y_OFFSET: usize = 36;
  #[doc = "source-name: Atk2DMap.Y"]
  pub unsafe fn base_atk2d_map_y_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK2D_MAP_Y_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NaviMapMarker {
  #[doc = "source-name: SubtextOrientation"]
  pub subtext_orientation: i32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: SecondaryIconId"]
  pub secondary_icon_id: u32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: ComponentNode"]
  pub component_node: *mut crate::native::component::gui::AtkComponentNode,
  #[doc = "source-name: Unknown18"]
  pub unknown18: u32,
  #[doc = "source-name: Unknown1C"]
  pub unknown1c: f32,
  #[doc = "source-name: Scale"]
  pub scale: f32,
  #[doc = "source-name: X"]
  pub x: i16,
  #[doc = "source-name: Y"]
  pub y: i16,
  #[doc = "source-name: Unknown28"]
  pub unknown28: f32,
  #[doc = "source-name: Unknown2C"]
  pub unknown2c: u8,
  pub __tail: [u8; 3]
}
