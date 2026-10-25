// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Map {
  pub __pad_0: [u8; 192],
  #[doc = "source-name: _questMarkers"]
  pub _quest_markers: [crate::native::client::game::ui::MarkerInfo; 30],
  #[doc = "source-name: _levequestMarkers"]
  pub _levequest_markers: [crate::native::client::game::ui::MarkerInfo; 16],
  pub __pad_1: [u8; 8],
  #[doc = "source-name: ActiveLevequestMarker"]
  pub active_levequest_marker: crate::native::client::game::ui::MarkerInfo,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: UnacceptedQuestMarkers"]
  pub unaccepted_quest_markers: crate::native::std::StdList__ffxivclientstructs_ffxiv_client_game_ui_markerinfo,
  pub __pad_3: [u8; 56],
  #[doc = "source-name: GuildLeveAssignmentMarkers"]
  pub guild_leve_assignment_markers: crate::native::std::StdList__ffxivclientstructs_ffxiv_client_game_ui_markerinfo,
  pub __pad_4: [u8; 56],
  #[doc = "source-name: GuildOrderGuideMarkers"]
  pub guild_order_guide_markers: crate::native::std::StdList__ffxivclientstructs_ffxiv_client_game_ui_markerinfo,
  #[doc = "source-name: _housingMarkers"]
  pub _housing_markers: [crate::native::client::game::ui::MarkerInfo; 62],
  #[doc = "source-name: TripleTriadMarkers"]
  pub triple_triad_markers: crate::native::std::StdList__ffxivclientstructs_ffxiv_client_game_ui_markerinfo,
  #[doc = "source-name: CustomTalkMarkers"]
  pub custom_talk_markers: crate::native::std::StdList__ffxivclientstructs_ffxiv_client_game_ui_markerinfo,
  pub __pad_5: [u8; 152],
  #[doc = "source-name: GemstoneTraderMarkers"]
  pub gemstone_trader_markers: crate::native::std::StdList__ffxivclientstructs_ffxiv_client_game_ui_markerinfo,
  pub __tail: [u8; 152]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MapMarkerData {
  #[doc = "source-name: LevelId"]
  pub level_id: u32,
  #[doc = "source-name: ObjectiveId"]
  pub objective_id: u32,
  #[doc = "source-name: TooltipString"]
  pub tooltip_string: *mut crate::native::client::system::string::Utf8String,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Position"]
  pub position: crate::native::interop::framework::Vector3,
  #[doc = "source-name: Radius"]
  pub radius: f32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: MapId"]
  pub map_id: u32,
  #[doc = "source-name: PlaceNameZoneId"]
  pub place_name_zone_id: u32,
  #[doc = "source-name: PlaceNameId"]
  pub place_name_id: u32,
  #[doc = "source-name: EndTimestamp"]
  pub end_timestamp: i32,
  #[doc = "source-name: RecommendedLevel"]
  pub recommended_level: u16,
  #[doc = "source-name: TerritoryTypeId"]
  pub territory_type_id: u16,
  #[doc = "source-name: DataId"]
  pub data_id: u16,
  #[doc = "source-name: MarkerType"]
  pub marker_type: u8,
  #[doc = "source-name: EventState"]
  pub event_state: i8,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MarkerInfo {
  pub __pad_0: [u8; 4],
  #[doc = "source-name: ObjectiveId"]
  pub objective_id: u32,
  #[doc = "source-name: Label"]
  pub label: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: MarkerData"]
  pub marker_data: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_mapmarkerdata,
  #[doc = "source-name: RecommendedLevel"]
  pub recommended_level: u16,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: ShouldRender"]
  pub should_render: u8,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Map {
  /// source-name: AddHousingMarker
  /// Generated native callable for AddHousingMarker.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn add_housing_marker_91f14694ae<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32,
    level_id: u32,
    housing_map_marker_info: *mut crate::native::client::game::outdoor_territory_members::HousingMapMarkerInfo,
    territory_type_id: u16,
    icon_id: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_91f14694ae35>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        u32,
        *mut crate::native::client::game::outdoor_territory_members::HousingMapMarkerInfo,
        u16,
        i32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          index,
          level_id,
          housing_map_marker_info,
          territory_type_id,
          icon_id
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::Map {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_5900ca00ca<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_5900ca00cadd>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::ui::MapMarkerData {
  /// source-name: SetData
  /// Generated native callable for SetData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_data_f26ca640b6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    level_id: u32,
    tooltip_string: *mut crate::native::client::system::string::Utf8String,
    icon_id: u32,
    x: f32,
    y: f32,
    z: f32,
    radius: f32,
    territory_type_id: u16,
    map_id: u32,
    place_name_zone_id: u32,
    place_name_id: u32,
    recommended_level: u16,
    event_state: i8
  ) -> Result<*mut crate::native::client::game::ui::MapMarkerData, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f26ca640b6cd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut crate::native::client::system::string::Utf8String,
        u32,
        f32,
        f32,
        f32,
        f32,
        u16,
        u32,
        u32,
        u32,
        u16,
        i8
      ) -> *mut crate::native::client::game::ui::MapMarkerData =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          level_id,
          tooltip_string,
          icon_id,
          x,
          y,
          z,
          radius,
          territory_type_id,
          map_id,
          place_name_zone_id,
          place_name_id,
          recommended_level,
          event_state
        )
      });
    }
  }
}