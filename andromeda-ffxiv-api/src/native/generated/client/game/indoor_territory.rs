// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.Game.IndoorTerritory: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct IndoorTerritory;
pub struct IndoorTerritoryView<'a> {
  bytes: &'a [u8]
}
impl<'a> IndoorTerritoryView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field AquariumData at source offset 75816; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn aquarium_data(
    &self
  ) -> Option<crate::native::client::game::indoor_territory_members::IndoorTerritoryAquariumData> {
    let bytes = self.bytes.get(75816..75816 + 88)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BrightnessCurrent at source offset 75988; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn brightness_current(&self) -> Option<f32> {
    let bytes = self.bytes.get(75988..75988 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BrightnessTarget at source offset 75992; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn brightness_target(&self) -> Option<f32> {
    let bytes = self.bytes.get(75992..75992 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field BrightnessTransitionSpeed at source offset 75996; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn brightness_transition_speed(&self) -> Option<f32> {
    let bytes = self.bytes.get(75996..75996 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ConfirmReleaseText at source offset 75664; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn confirm_release_text(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(75664..75664 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field CurrentFloor at source offset 75324; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn current_floor(&self) -> Option<u32> {
    let bytes = self.bytes.get(75324..75324 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FurnitureManager at source offset 16; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field FurniturePlacedWithPadModeEnabled at source offset 76007; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn furniture_placed_with_pad_mode_enabled(&self) -> Option<u8> {
    let bytes = self.bytes.get(76007..76007 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field GuestBook at source offset 76016; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn guest_book(&self) -> Option<crate::native::client::game::HousingGuestBookData> {
    let bytes = self.bytes.get(76016..76016 + 1968)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HouseId at source offset 75216; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn house_id(&self) -> Option<crate::native::client::game::HouseId> {
    let bytes = self.bytes.get(75216..75216 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HousingEmploymentNpcListRowId at source offset 75768; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn housing_employment_npc_list_row_id(&self) -> Option<u8> {
    let bytes = self.bytes.get(75768..75768 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HousingEmploymentNpcRace at source offset 75769; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn housing_employment_npc_race(&self) -> Option<u8> {
    let bytes = self.bytes.get(75769..75769 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HousingTerritory at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.Game.IndoorTerritory.Inheritance.InteropGenerator.g.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn housing_territory(&self) -> Option<crate::native::client::game::HousingTerritory> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HoveredHousingObject at source offset 75304; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn hovered_housing_object(&self) -> Option<*mut crate::native::client::game::object::HousingObject> {
    let bytes = self.bytes.get(75304..75304 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IndoorAreaLayoutData at source offset 75408; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn indoor_area_layout_data(&self) -> Option<crate::native::client::layout_engine::IndoorAreaLayoutData> {
    let bytes = self.bytes.get(75408..75408 + 132)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field InvertedBrightness at source offset 75984; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn inverted_brightness(&self) -> Option<u8> {
    let bytes = self.bytes.get(75984..75984 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field IsBrightnessTransitioning at source offset 76000; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn is_brightness_transitioning(&self) -> Option<u8> {
    let bytes = self.bytes.get(76000..76000 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ItemExcelSheet at source offset 75208; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn item_excel_sheet(&self) -> Option<*mut crate::native::common::component::excel::ExcelSheet> {
    let bytes = self.bytes.get(75208..75208 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ItemExcelSheetWaiter at source offset 75200; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn item_excel_sheet_waiter(&self) -> Option<*mut crate::native::common::component::excel::ExcelSheetWaiter> {
    let bytes = self.bytes.get(75200..75200 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MovingHousingObject at source offset 75312; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn moving_housing_object(&self) -> Option<*mut crate::native::client::game::object::HousingObject> {
    let bytes = self.bytes.get(75312..75312 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SSAOEnable at source offset 76004; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn ssao_enable(&self) -> Option<u8> {
    let bytes = self.bytes.get(76004..76004 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SavedInvertedBrightness at source offset 76005; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn saved_inverted_brightness(&self) -> Option<u8> {
    let bytes = self.bytes.get(76005..76005 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field SavedSSAOEnable at source offset 76006; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn saved_ssao_enable(&self) -> Option<u8> {
    let bytes = self.bytes.get(76006..76006 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ShowStoreroomTab at source offset 76010; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn show_storeroom_tab(&self) -> Option<u8> {
    let bytes = self.bytes.get(76010..76010 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field StoreroomItemInventoryIsPadModeEnabled at source offset 75910; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn storeroom_item_inventory_is_pad_mode_enabled(&self) -> Option<u8> {
    let bytes = self.bytes.get(75910..75910 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field StoreroomItemInventorySlot at source offset 75908; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn storeroom_item_inventory_slot(&self) -> Option<i16> {
    let bytes = self.bytes.get(75908..75908 + 2)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field StoreroomItemInventoryType at source offset 75904; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field StoreroomItemPlacePosition at source offset 75920; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn storeroom_item_place_position(&self) -> Option<crate::native::common::math::Vector3> {
    let bytes = self.bytes.get(75920..75920 + 16)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field StoreroomItemPlaceRotation at source offset 75936; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn storeroom_item_place_rotation(&self) -> Option<f32> {
    let bytes = self.bytes.get(75936..75936 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TargetedHousingObject at source offset 75296; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn targeted_housing_object(&self) -> Option<*mut crate::native::client::game::object::HousingObject> {
    let bytes = self.bytes.get(75296..75296 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TemporaryObject at source offset 75232; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn temporary_object(&self) -> Option<crate::native::client::game::HousingTemporaryObject> {
    let bytes = self.bytes.get(75232..75232 + 64)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIEventListener1 at source offset 75328; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn ui_event_listener1(
    &self
  ) -> Option<crate::native::client::game::indoor_territory_members::IndoorTerritoryUIEventListener> {
    let bytes = self.bytes.get(75328..75328 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIEventListener2 at source offset 75368; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn ui_event_listener2(
    &self
  ) -> Option<crate::native::client::game::indoor_territory_members::IndoorTerritoryUIEventListener> {
    let bytes = self.bytes.get(75368..75368 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk96A8 at source offset 75224; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn unk96a8(&self) -> Option<u32> {
    let bytes = self.bytes.get(75224..75224 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk9708 at source offset 75320; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn unk9708(&self) -> Option<u32> {
    let bytes = self.bytes.get(75320..75320 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk97E8 at source offset 75544; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn unk97e8(&self) -> Option<u32> {
    let bytes = self.bytes.get(75544..75544 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk97F0 at source offset 75552; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn unk97f0(&self) -> Option<i64> {
    let bytes = self.bytes.get(75552..75552 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk99B8 at source offset 76008; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn unk99b8(&self) -> Option<u8> {
    let bytes = self.bytes.get(76008..76008 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk99B9 at source offset 76009; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn unk99b9(&self) -> Option<u8> {
    let bytes = self.bytes.get(76009..76009 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UnkInventoryItem9978 at source offset 75944; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn unk_inventory_item9978(&self) -> Option<*mut crate::native::client::game::InventoryItem> {
    let bytes = self.bytes.get(75944..75944 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UnkInventoryItem9990 at source offset 75968; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn unk_inventory_item9990(&self) -> Option<*mut crate::native::client::game::InventoryItem> {
    let bytes = self.bytes.get(75968..75968 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UnkInventoryItem9998 at source offset 75976; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn unk_inventory_item9998(&self) -> Option<*mut crate::native::client::game::InventoryItem> {
    let bytes = self.bytes.get(75976..75976 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UnplacementText at source offset 75560; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/IndoorTerritory.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn unplacement_text(&self) -> Option<crate::native::client::system::string::Utf8String> {
    let bytes = self.bytes.get(75560..75560 + 104)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.Game.IndoorTerritory.Inheritance.InteropGenerator.g.cs
impl<'a> IndoorTerritoryView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::client::game::indoor_territory_members::IndoorTerritoryVirtualTable> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
