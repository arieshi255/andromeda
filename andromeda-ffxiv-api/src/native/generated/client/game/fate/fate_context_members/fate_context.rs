// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FateMapMarker {
  pub __pad_0: [u8; 16],
  #[doc = "source-name: Name"]
  pub name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: MapMarkerData"]
  pub map_marker_data: crate::native::client::game::ui::MapMarkerData,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FateObjective {
  #[doc = "source-name: IconId"]
  pub icon_id: u32,
  #[doc = "source-name: TargetMarkerLayoutId"]
  pub target_marker_layout_id: u32,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Position"]
  pub position: crate::native::interop::framework::Vector3,
  #[doc = "source-name: Flags"]
  pub flags: u32
}
