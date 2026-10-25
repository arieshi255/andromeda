// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Atk2DAreaMap {
  #[doc = "source-name: Atk2DMap"]
  pub atk2d_map: crate::native::client::ui::Atk2DMap,
  #[doc = "source-name: SavedMarkerRadiusScale"]
  pub saved_marker_radius_scale: f32,
  #[doc = "source-name: MapOffsetX"]
  pub map_offset_x: f32,
  #[doc = "source-name: MapOffsetY"]
  pub map_offset_y: f32,
  #[doc = "source-name: MapScale"]
  pub map_scale: f32,
  #[doc = "source-name: DragSpeed"]
  pub drag_speed: f32,
  #[doc = "source-name: DragCursorX"]
  pub drag_cursor_x: f32,
  #[doc = "source-name: DragCursorY"]
  pub drag_cursor_y: f32,
  #[doc = "source-name: PlayerMarkerX"]
  pub player_marker_x: f32,
  #[doc = "source-name: PlayerMarkerY"]
  pub player_marker_y: f32,
  #[doc = "source-name: FollowedPlayerMarkerX"]
  pub followed_player_marker_x: f32,
  #[doc = "source-name: FollowedPlayerMarkerY"]
  pub followed_player_marker_y: f32,
  #[doc = "source-name: MapCenterX"]
  pub map_center_x: f32,
  #[doc = "source-name: MapCenterY"]
  pub map_center_y: f32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: ComponentMap"]
  pub component_map: *mut crate::native::component::gui::AtkComponentMap,
  #[doc = "source-name: MarkerMemory"]
  pub marker_memory: *mut crate::native::client::ui::atk2d_area_map_members::AreaMapMarker,
  #[doc = "source-name: MarkerMemorySize"]
  pub marker_memory_size: u16,
  #[doc = "source-name: Unk9A"]
  pub unk9a: i16,
  #[doc = "source-name: Unk9C"]
  pub unk9c: u8,
  #[doc = "source-name: Unk9D"]
  pub unk9d: u8,
  #[doc = "source-name: _unkTimelineLabelIdsMaybe"]
  pub _unk_timeline_label_ids_maybe: [u16; 5]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl Atk2DAreaMap {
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
impl crate::native::client::ui::Atk2DAreaMap {
  /// source-name: CenterOnPlayer
  /// Generated native callable for CenterOnPlayer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn center_on_player_734c03d8a1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_734c03d8a107>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::Atk2DAreaMap {
  /// source-name: ClampPosition
  /// Generated native callable for ClampPosition.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn clamp_position_2375e776eb<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2375e776eb3a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::Atk2DAreaMap {
  /// source-name: CreateMarkerArray
  /// Generated native callable for CreateMarkerArray.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_marker_array_b56a482e50<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    size: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b56a482e50b9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, size) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::Atk2DAreaMap {
  /// source-name: GetMarker
  /// Generated native callable for GetMarker.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_marker_c4d308fdf5<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32
  ) -> Result<*mut crate::native::client::ui::atk2d_area_map_members::AreaMapMarker, crate::native::support::CallError>
  {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c4d308fdf55d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> *mut crate::native::client::ui::atk2d_area_map_members::AreaMapMarker = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::Atk2DAreaMap {
  /// source-name: GetMarkerNodeContainer
  /// Generated native callable for GetMarkerNodeContainer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_marker_node_container_0bc26d98bd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32
  ) -> Result<*mut crate::native::component::gui::MapMarkerNodeContainer, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0bc26d98bd4a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      )
        -> *mut crate::native::component::gui::MapMarkerNodeContainer =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::Atk2DAreaMap {
  /// source-name: HandleDragPosition
  /// Generated native callable for HandleDragPosition.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_drag_position_5efaad9187<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    x: f32,
    y: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5efaad918787>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, x, y) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::Atk2DAreaMap {
  /// source-name: SetComponentMap
  /// Generated native callable for SetComponentMap.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_component_map_7536cef6cc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    component: *mut crate::native::component::gui::AtkComponentMap
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7536cef6cc97>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkComponentMap
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, component) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::Atk2DAreaMap {
  /// source-name: SetMarkerRadiusScale
  /// Generated native callable for SetMarkerRadiusScale.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_marker_radius_scale_717844c60c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    value: f32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_717844c60cf3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, value) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::Atk2DAreaMap {
  /// source-name: SetPosition
  /// Generated native callable for SetPosition.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_position_fd8b8e760b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    x: f32,
    y: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_fd8b8e760b2f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, x, y) });
    }
  }
}