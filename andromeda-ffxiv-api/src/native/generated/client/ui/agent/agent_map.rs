// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMap: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct AgentMap;
pub struct AgentMapView<'a> {
  bytes: &'a [u8]
}
impl<'a> AgentMapView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field AddonId at source offset 32; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMap.Inheritance.InteropGenerator.g.cs
impl<'a> AgentMapView<'a> {
  pub fn addon_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(32..32 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field AgentInterface at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMap.Inheritance.InteropGenerator.g.cs
impl<'a> AgentMapView<'a> {
  pub fn agent_interface(&self) -> Option<crate::native::client::ui::agent::AgentInterface> {
    let bytes = self.bytes.get(0..0 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentMapBgPath at source offset 768; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn current_map_bg_path(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(768..768 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentMapDiscoveryFlag at source offset 23088; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn current_map_discovery_flag(&self) -> Option<u32> {
    let bytes = self.bytes.get(23088..23088 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentMapId at source offset 23076; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn current_map_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(23076..23076 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentMapMarkerRange at source offset 23084; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn current_map_marker_range(&self) -> Option<u32> {
    let bytes = self.bytes.get(23084..23084 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentMapPath at source offset 456; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn current_map_path(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(456..456 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentMapSizeFactor at source offset 22898; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn current_map_size_factor(&self) -> Option<i16> {
    let bytes = self.bytes.get(22898..22898 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentMapSizeFactorFloat at source offset 22892; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn current_map_size_factor_float(&self) -> Option<f32> {
    let bytes = self.bytes.get(22892..22892 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentOffsetX at source offset 22904; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn current_offset_x(&self) -> Option<i16> {
    let bytes = self.bytes.get(22904..22904 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentOffsetY at source offset 22906; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn current_offset_y(&self) -> Option<i16> {
    let bytes = self.bytes.get(22906..22906 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentOpenMapInfo at source offset 22912; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn current_open_map_info(&self) -> Option<crate::native::client::ui::agent::OpenMapInfoBytes> {
    let bytes = self.bytes.get(22912..22912 + 156)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentTerritoryId at source offset 23072; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn current_territory_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(23072..23072 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EventMarkers at source offset 232; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn event_markers(
    &self
  ) -> Option<crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_mapmarkerdata> {
    let bytes = self.bytes.get(232..232 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EventMarkersPtrs at source offset 208; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn event_markers_ptrs(&self) -> Option<crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_ui_mapmarkerdata>{
    let bytes = self.bytes.get(208..208 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FlagMarkerCount at source offset 23294; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn flag_marker_count(&self) -> Option<u8> {
    let bytes = self.bytes.get(23294..23294 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsControlKeyPressed at source offset 23312; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn is_control_key_pressed(&self) -> Option<u8> {
    let bytes = self.bytes.get(23312..23312 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsPlayerMoving at source offset 23304; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn is_player_moving(&self) -> Option<u8> {
    let bytes = self.bytes.get(23304..23304 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MapMarkerCount at source offset 23291; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn map_marker_count(&self) -> Option<u8> {
    let bytes = self.bytes.get(23291..23291 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MapQuestLinkContainer at source offset 24352; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn map_quest_link_container(&self) -> Option<crate::native::client::ui::agent::QuestLinkContainer> {
    let bytes = self.bytes.get(24352..24352 + 2904)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MapTitleString at source offset 1288; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn map_title_string(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(1288..1288 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MiniMapMarkerCount at source offset 23296; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn mini_map_marker_count(&self) -> Option<u8> {
    let bytes = self.bytes.get(23296..23296 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MiniMapQuestLinkContainer at source offset 27256; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn mini_map_quest_link_container(&self) -> Option<crate::native::client::ui::agent::QuestLinkContainer> {
    let bytes = self.bytes.get(27256..27256 + 2904)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MinimapMSQLinkedTooltipMarkers at source offset 304; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn minimap_msq_linked_tooltip_markers(
    &self
  ) -> Option<crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_ui_agent_linkedtooltipmarker> {
    let bytes = self.bytes.get(304..304 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MinimapMSQLinkedTooltipMarkersList at source offset 328; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn minimap_msq_linked_tooltip_markers_list(&self) -> Option<crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_linkedtooltipmarker>{
    let bytes = self.bytes.get(328..328 + 24)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field OpenerEventInterface at source offset 24; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMap.Inheritance.InteropGenerator.g.cs
impl<'a> AgentMapView<'a> {
  pub fn opener_event_interface(
    &self
  ) -> Option<*mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface> {
    let bytes = self.bytes.get(24..24 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SelectedMapBgPath at source offset 664; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn selected_map_bg_path(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(664..664 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SelectedMapDiscoveryFlag at source offset 23104; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn selected_map_discovery_flag(&self) -> Option<u32> {
    let bytes = self.bytes.get(23104..23104 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SelectedMapId at source offset 23096; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn selected_map_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(23096..23096 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SelectedMapMarkerRange at source offset 23100; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn selected_map_marker_range(&self) -> Option<u32> {
    let bytes = self.bytes.get(23100..23100 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SelectedMapPath at source offset 560; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn selected_map_path(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(560..560 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SelectedMapSizeFactor at source offset 22896; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn selected_map_size_factor(&self) -> Option<i16> {
    let bytes = self.bytes.get(22896..22896 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SelectedMapSizeFactorFloat at source offset 22888; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn selected_map_size_factor_float(&self) -> Option<f32> {
    let bytes = self.bytes.get(22888..22888 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SelectedMapSub at source offset 23108; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn selected_map_sub(&self) -> Option<u32> {
    let bytes = self.bytes.get(23108..23108 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SelectedOffsetX at source offset 22900; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn selected_offset_x(&self) -> Option<i16> {
    let bytes = self.bytes.get(22900..22900 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SelectedOffsetY at source offset 22902; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn selected_offset_y(&self) -> Option<i16> {
    let bytes = self.bytes.get(22902..22902 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SelectedTerritoryId at source offset 23092; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn selected_territory_id(&self) -> Option<u32> {
    let bytes = self.bytes.get(23092..23092 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SymbolMap at source offset 352; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn symbol_map(&self) -> Option<crate::native::std::StdMap__uint__uint> {
    let bytes = self.bytes.get(352..352 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TempMapMarkerCount at source offset 23292; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn temp_map_marker_count(&self) -> Option<u8> {
    let bytes = self.bytes.get(23292..23292 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TooltipString at source offset 23328; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn tooltip_string(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(23328..23328 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIModuleInterface at source offset 16; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMap.Inheritance.InteropGenerator.g.cs
impl<'a> AgentMapView<'a> {
  pub fn ui_module_interface(&self) -> Option<*mut crate::native::client::ui::UIModuleInterface> {
    let bytes = self.bytes.get(16..16 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UpdateFlags at source offset 23132; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn update_flags(&self) -> Option<u32> {
    let bytes = self.bytes.get(23132..23132 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.UI.Agent.AgentMap.Inheritance.InteropGenerator.g.cs
impl<'a> AgentMapView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::client::ui::agent::agent_map_members::AgentMapVirtualTable> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WarpMarkerCount at source offset 23295; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn warp_marker_count(&self) -> Option<u8> {
    let bytes = self.bytes.get(23295..23295 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field WarpMarkerFlags at source offset 23297; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn warp_marker_flags(&self) -> Option<u8> {
    let bytes = self.bytes.get(23297..23297 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _flagMapMarkers at source offset 14568; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn _flag_map_markers(&self) -> Option<[crate::native::client::ui::agent::FlagMapMarker; 1]> {
    let bytes = self.bytes.get(14568..14568 + 72)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _mapMarkers at source offset 1704; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn _map_markers(&self) -> Option<[crate::native::client::ui::agent::MapMarkerInfo; 132]> {
    let bytes = self.bytes.get(1704..1704 + 9504)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _mapSelectionStrings at source offset 872; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn _map_selection_strings(&self) -> Option<[crate::native::client::system::string::Utf8String; 4]> {
    let bytes = self.bytes.get(872..872 + 416)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _miniMapGatheringMarkers at source offset 15312; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn _mini_map_gathering_markers(&self) -> Option<[crate::native::client::ui::agent::MiniMapGatheringMarker; 6]> {
    let bytes = self.bytes.get(15312..15312 + 1008)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _miniMapMarkers at source offset 16320; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn _mini_map_markers(&self) -> Option<[crate::native::client::ui::agent::MiniMapMarker; 100]> {
    let bytes = self.bytes.get(16320..16320 + 6400)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _rawTooltip at source offset 23432; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn _raw_tooltip(&self) -> Option<[u8; 512]> {
    let bytes = self.bytes.get(23432..23432 + 512)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _tempMapMarkers at source offset 11208; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn _temp_map_markers(&self) -> Option<[crate::native::client::ui::agent::TempMapMarker; 12]> {
    let bytes = self.bytes.get(11208..11208 + 3360)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _warpMarkers at source offset 14640; provenance: FFXIVClientStructs/FFXIV/Client/UI/Agent/AgentMap.cs
impl<'a> AgentMapView<'a> {
  pub fn _warp_markers(&self) -> Option<[crate::native::client::ui::agent::MapMarkerBase; 12]> {
    let bytes = self.bytes.get(14640..14640 + 672)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FlagMapMarker {
  #[doc = "source-name: MapMarker"]
  pub map_marker: crate::native::client::ui::agent::MapMarkerBase,
  #[doc = "source-name: TerritoryId"]
  pub territory_id: u32,
  #[doc = "source-name: MapId"]
  pub map_id: u32,
  #[doc = "source-name: XFloat"]
  pub x_float: f32,
  #[doc = "source-name: YFloat"]
  pub y_float: f32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LinkedTooltipMarker {
  #[doc = "source-name: TooltipText"]
  pub tooltip_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: LevelId"]
  pub level_id: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MapMarkerBase {
  #[doc = "source-name: SubtextOrientation"]
  pub subtext_orientation: u8,
  #[doc = "source-name: SubtextStyle"]
  pub subtext_style: u8,
  #[doc = "source-name: IconFlags"]
  pub icon_flags: u16,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: SecondaryIconId"]
  pub secondary_icon_id: u32,
  #[doc = "source-name: Scale"]
  pub scale: i32,
  #[doc = "source-name: Subtext"]
  pub subtext: *const core::ffi::c_char,
  #[doc = "source-name: Index"]
  pub index: u8,
  pub __pad_0: [u8; 19],
  #[doc = "source-name: X"]
  pub x: i16,
  #[doc = "source-name: Y"]
  pub y: i16,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MapMarkerInfo {
  #[doc = "source-name: MapMarker"]
  pub map_marker: crate::native::client::ui::agent::MapMarkerBase,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: DataType"]
  pub data_type: u16,
  #[doc = "source-name: DataKey"]
  pub data_key: u16,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: MapMarkerSubKey"]
  pub map_marker_sub_key: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MapType(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapType {
  #[doc = "source-name: AetherCurrent"]
  pub const AETHER_CURRENT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapType {
  #[doc = "source-name: Bozja"]
  pub const BOZJA: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapType {
  #[doc = "source-name: Centered"]
  pub const CENTERED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapType {
  #[doc = "source-name: FlagMarker"]
  pub const FLAG_MARKER: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapType {
  #[doc = "source-name: GatheringLog"]
  pub const GATHERING_LOG: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapType {
  #[doc = "source-name: MobHunt"]
  pub const MOB_HUNT: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapType {
  #[doc = "source-name: QuestLog"]
  pub const QUEST_LOG: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapType {
  #[doc = "source-name: SharedFate"]
  pub const SHARED_FATE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapType {
  #[doc = "source-name: Teleport"]
  pub const TELEPORT: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapType {
  #[doc = "source-name: Treasure"]
  pub const TREASURE: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MapType {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MiniMapGatheringMarker {
  #[doc = "source-name: TooltipText"]
  pub tooltip_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: MapMarker"]
  pub map_marker: crate::native::client::ui::agent::MapMarkerBase,
  #[doc = "source-name: RecommendedLevel"]
  pub recommended_level: u16,
  #[doc = "source-name: ShouldRender"]
  pub should_render: u8,
  pub __tail: [u8; 5]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MiniMapMarker {
  #[doc = "source-name: DataType"]
  pub data_type: u16,
  #[doc = "source-name: DataKey"]
  pub data_key: u16,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: MapMarker"]
  pub map_marker: crate::native::client::ui::agent::MapMarkerBase
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct OpenMapInfo {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfo {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OpenMapInfoBytes {
  pub __storage: [u8; 156]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfoBytes {
  pub const SOURCE_EXTENT: usize = 156;
  pub const SOURCE_STRIDE: usize = 156;
  pub fn from_slice(bytes: &[u8]) -> Option<Self> {
    let source = bytes.get(..Self::SOURCE_EXTENT)?;
    let mut value = Self {
      __storage: [0; Self::SOURCE_EXTENT]
    };
    value.__storage.copy_from_slice(source);
    Some(value)
  }
  pub fn as_bytes(&self) -> &[u8] {
    &self.__storage
  }
  pub fn as_bytes_mut(&mut self) -> &mut [u8] {
    &mut self.__storage
  }
  pub fn element_at(bytes: &[u8], index: usize) -> Option<Self> {
    let start = index.checked_mul(Self::SOURCE_STRIDE)?;
    Self::from_slice(bytes.get(start..)?)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfoBytes {
  #[doc = "source-name: AddonId"]
  pub const ADDON_ID_OFFSET: usize = 4;
  #[doc = "source-name: AddonId"]
  pub fn addon_id(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::ADDON_ID_OFFSET..Self::ADDON_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: AddonId"]
  pub fn set_addon_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::ADDON_ID_OFFSET..Self::ADDON_ID_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfoBytes {
  #[doc = "source-name: AetheryteId"]
  pub const AETHERYTE_ID_OFFSET: usize = 20;
  #[doc = "source-name: AetheryteId"]
  pub fn aetheryte_id(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::AETHERYTE_ID_OFFSET..Self::AETHERYTE_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: AetheryteId"]
  pub fn set_aetheryte_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::AETHERYTE_ID_OFFSET..Self::AETHERYTE_ID_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfoBytes {
  #[doc = "source-name: FateId"]
  pub const FATE_ID_OFFSET: usize = 24;
  #[doc = "source-name: FateId"]
  pub fn fate_id(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::FATE_ID_OFFSET..Self::FATE_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: FateId"]
  pub fn set_fate_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::FATE_ID_OFFSET..Self::FATE_ID_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfoBytes {
  #[doc = "source-name: MapId"]
  pub const MAP_ID_OFFSET: usize = 12;
  #[doc = "source-name: MapId"]
  pub fn map_id(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::MAP_ID_OFFSET..Self::MAP_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: MapId"]
  pub fn set_map_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::MAP_ID_OFFSET..Self::MAP_ID_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfoBytes {
  #[doc = "source-name: PlaceNameId"]
  pub const PLACE_NAME_ID_OFFSET: usize = 16;
  #[doc = "source-name: PlaceNameId"]
  pub fn place_name_id(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::PLACE_NAME_ID_OFFSET..Self::PLACE_NAME_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: PlaceNameId"]
  pub fn set_place_name_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::PLACE_NAME_ID_OFFSET..Self::PLACE_NAME_ID_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfoBytes {
  #[doc = "source-name: QuestId"]
  pub const QUEST_ID_OFFSET: usize = 28;
  #[doc = "source-name: QuestId"]
  pub fn quest_id(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::QUEST_ID_OFFSET..Self::QUEST_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: QuestId"]
  pub fn set_quest_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::QUEST_ID_OFFSET..Self::QUEST_ID_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfoBytes {
  #[doc = "source-name: TerritoryId"]
  pub const TERRITORY_ID_OFFSET: usize = 8;
  #[doc = "source-name: TerritoryId"]
  pub fn territory_id(&self) -> Option<u32> {
    let bytes = self
      .__storage
      .get(Self::TERRITORY_ID_OFFSET..Self::TERRITORY_ID_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: TerritoryId"]
  pub fn set_territory_id(&mut self, value: u32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::TERRITORY_ID_OFFSET..Self::TERRITORY_ID_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfoBytes {
  #[doc = "source-name: TitleString"]
  pub const TITLE_STRING_OFFSET: usize = 32;
  #[doc = "source-name: TitleString"]
  pub fn title_string(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self
      .__storage
      .get(Self::TITLE_STRING_OFFSET..Self::TITLE_STRING_OFFSET + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: TitleString"]
  pub fn set_title_string(&mut self, value: crate::native::client::system::string::Utf8String) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::TITLE_STRING_OFFSET..Self::TITLE_STRING_OFFSET + 104)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfoBytes {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 0;
  #[doc = "source-name: Type"]
  pub fn type_(&self) -> Option<crate::native::client::ui::agent::MapType> {
    let bytes = self.__storage.get(Self::TYPE__OFFSET..Self::TYPE__OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Type"]
  pub fn set_type_(&mut self, value: crate::native::client::ui::agent::MapType) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::TYPE__OFFSET..Self::TYPE__OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfoBytes {
  #[doc = "source-name: Unk88"]
  pub const UNK88_OFFSET: usize = 136;
  #[doc = "source-name: Unk88"]
  pub fn unk88(&self) -> Option<u32> {
    let bytes = self.__storage.get(Self::UNK88_OFFSET..Self::UNK88_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk88"]
  pub fn set_unk88(&mut self, value: u32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK88_OFFSET..Self::UNK88_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfoBytes {
  #[doc = "source-name: Unk90"]
  pub const UNK90_OFFSET: usize = 144;
  #[doc = "source-name: Unk90"]
  pub fn unk90(&self) -> Option<u64> {
    let bytes = self.__storage.get(Self::UNK90_OFFSET..Self::UNK90_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk90"]
  pub fn set_unk90(&mut self, value: u64) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK90_OFFSET..Self::UNK90_OFFSET + 8) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfoBytes {
  #[doc = "source-name: Unk98"]
  pub const UNK98_OFFSET: usize = 152;
  #[doc = "source-name: Unk98"]
  pub fn unk98(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::UNK98_OFFSET..Self::UNK98_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk98"]
  pub fn set_unk98(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK98_OFFSET..Self::UNK98_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfoBytes {
  #[doc = "source-name: Unk99"]
  pub const UNK99_OFFSET: usize = 153;
  #[doc = "source-name: Unk99"]
  pub fn unk99(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::UNK99_OFFSET..Self::UNK99_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk99"]
  pub fn set_unk99(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK99_OFFSET..Self::UNK99_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfoBytes {
  #[doc = "source-name: Unk9A"]
  pub const UNK9A_OFFSET: usize = 154;
  #[doc = "source-name: Unk9A"]
  pub fn unk9a(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::UNK9A_OFFSET..Self::UNK9A_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk9A"]
  pub fn set_unk9a(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK9A_OFFSET..Self::UNK9A_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OpenMapInfoBytes {
  #[doc = "source-name: Unk9B"]
  pub const UNK9B_OFFSET: usize = 155;
  #[doc = "source-name: Unk9B"]
  pub fn unk9b(&self) -> Option<u8> {
    let bytes = self.__storage.get(Self::UNK9B_OFFSET..Self::UNK9B_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk9B"]
  pub fn set_unk9b(&mut self, value: u8) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK9B_OFFSET..Self::UNK9B_OFFSET + 1) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct QuestLinkContainer {
  pub __storage: [u8; 2904]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestLinkContainer {
  #[doc = "source-name: MarkerCount"]
  pub const MARKER_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: MarkerCount"]
  pub unsafe fn marker_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MARKER_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: MarkerCount"]
  pub unsafe fn set_marker_count(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MARKER_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestLinkContainer {
  #[doc = "source-name: _markers"]
  pub const _MARKERS_OFFSET: usize = 24;
  #[doc = "source-name: _markers"]
  pub unsafe fn _markers(&self) -> [crate::native::client::ui::agent::QuestLinkMarker; 20] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MARKERS_OFFSET).cast())
  }
  #[doc = "source-name: _markers"]
  pub unsafe fn set__markers(&mut self, value: [crate::native::client::ui::agent::QuestLinkMarker; 20]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MARKERS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct QuestLinkMarker {
  #[doc = "source-name: Valid"]
  pub valid: u8,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: QuestId"]
  pub quest_id: u16,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: TooltipText"]
  pub tooltip_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: RecommendedLevel"]
  pub recommended_level: i32,
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: LevelId"]
  pub level_id: u32,
  #[doc = "source-name: SourceMapId"]
  pub source_map_id: u32,
  #[doc = "source-name: TargetMapId"]
  pub target_map_id: u32,
  pub __tail: [u8; 12]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TempMapMarker {
  #[doc = "source-name: TooltipText"]
  pub tooltip_text: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: MapMarker"]
  pub map_marker: crate::native::client::ui::agent::MapMarkerBase,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: StyleFlags"]
  pub style_flags: u32,
  #[doc = "source-name: Type"]
  pub type_: u32,
  pub __tail: [u8; 104]
}
