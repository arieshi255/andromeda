// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ApartmentBuildingState(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ApartmentBuildingState {
  #[doc = "source-name: IsFull"]
  pub const IS_FULL: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ApartmentBuildingState {
  #[doc = "source-name: IsOwn"]
  pub const IS_OWN: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ApartmentBuildingState {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ApartmentBuildingState {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.Game.OutdoorTerritory: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct OutdoorTerritory;
pub struct OutdoorTerritoryView<'a> {
  bytes: &'a [u8]
}
impl<'a> OutdoorTerritoryView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field EditingEstateHallOfPlot at source offset 75234; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn editing_estate_hall_of_plot(&self) -> Option<i8> {
    let bytes = self.bytes.get(75234..75234 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EditingFixturesOfPlot at source offset 75226; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn editing_fixtures_of_plot(&self) -> Option<i8> {
    let bytes = self.bytes.get(75226..75226 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EditingFurnishingsOfPlot at source offset 75232; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn editing_furnishings_of_plot(&self) -> Option<i8> {
    let bytes = self.bytes.get(75232..75232 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field EditingPlotExteriorDataBackup at source offset 76504; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn editing_plot_exterior_data_backup(
    &self
  ) -> Option<crate::native::client::layout_engine::OutdoorPlotExteriorData> {
    let bytes = self.bytes.get(76504..76504 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FurnitureManager at source offset 16; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field FurniturePlacedWithPadModeEnabled at source offset 76572; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn furniture_placed_with_pad_mode_enabled(&self) -> Option<u8> {
    let bytes = self.bytes.get(76572..76572 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field FurnitureStruct at source offset 16; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field GuestBook at source offset 79296; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn guest_book(&self) -> Option<crate::native::client::game::HousingGuestBookData> {
    let bytes = self.bytes.get(79296..79296 + 1968)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HouseBuddy at source offset 76576; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn house_buddy(&self) -> Option<crate::native::client::game::HouseBuddy> {
    let bytes = self.bytes.get(76576..76576 + 96)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HouseId at source offset 75216; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn house_id(&self) -> Option<crate::native::client::game::HouseId> {
    let bytes = self.bytes.get(75216..75216 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HouseUnit at source offset 75224; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn house_unit(&self) -> Option<crate::native::client::game::HouseUnit> {
    let bytes = self.bytes.get(75224..75224 + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HousingTerritory at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.Game.OutdoorTerritory.Inheritance.InteropGenerator.g.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn housing_territory(&self) -> Option<crate::native::client::game::HousingTerritory> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field HoveredHousingObject at source offset 76280; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn hovered_housing_object(&self) -> Option<*mut crate::native::client::game::object::HousingObject> {
    let bytes = self.bytes.get(76280..76280 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ItemExcelSheet at source offset 75208; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn item_excel_sheet(&self) -> Option<*mut crate::native::common::component::excel::ExcelSheet> {
    let bytes = self.bytes.get(75208..75208 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field ItemExcelSheetWaiter at source offset 75200; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn item_excel_sheet_waiter(&self) -> Option<*mut crate::native::common::component::excel::ExcelSheetWaiter> {
    let bytes = self.bytes.get(75200..75200 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field MovingHousingObject at source offset 76288; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn moving_housing_object(&self) -> Option<*mut crate::native::client::game::object::HousingObject> {
    let bytes = self.bytes.get(76288..76288 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TargetedHousingObject at source offset 76272; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn targeted_housing_object(&self) -> Option<*mut crate::native::client::game::object::HousingObject> {
    let bytes = self.bytes.get(76272..76272 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TemporaryObject at source offset 76208; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn temporary_object(&self) -> Option<crate::native::client::game::HousingTemporaryObject> {
    let bytes = self.bytes.get(76208..76208 + 64)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIEventListener1 at source offset 76424; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn ui_event_listener1(
    &self
  ) -> Option<crate::native::client::game::housing_territory_members::HousingTerritoryUIEventListener> {
    let bytes = self.bytes.get(76424..76424 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UIEventListener2 at source offset 76464; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn ui_event_listener2(
    &self
  ) -> Option<crate::native::client::game::housing_territory_members::HousingTerritoryUIEventListener> {
    let bytes = self.bytes.get(76464..76464 + 40)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Unk9B50 at source offset 76416; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn unk9b50(&self) -> Option<u32> {
    let bytes = self.bytes.get(76416..76416 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field VirtualTable at source offset 0; provenance: FFXIVClientStructs.FFXIV.Client.Game.OutdoorTerritory.Inheritance.InteropGenerator.g.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn virtual_table(
    &self
  ) -> Option<*mut crate::native::client::game::outdoor_territory_members::OutdoorTerritoryVirtualTable> {
    let bytes = self.bytes.get(0..0 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _apartmentBuildings at source offset 76200; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
// getter omitted: verified descriptor transport is unavailable; pending metadata is retained
// pending field _housingMapMarkerInfos at source offset 78036; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn _housing_map_marker_infos(
    &self
  ) -> Option<[crate::native::client::game::outdoor_territory_members::HousingMapMarkerInfo; 62]> {
    let bytes = self.bytes.get(78036..78036 + 1240)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _plots at source offset 75240; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn _plots(&self) -> Option<[crate::native::client::game::PlotDetail; 60]> {
    let bytes = self.bytes.get(75240..75240 + 960)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field _unkEntityIds at source offset 76296; provenance: FFXIVClientStructs/FFXIV/Client/Game/Housing/OutdoorTerritory.cs
impl<'a> OutdoorTerritoryView<'a> {
  pub fn _unk_entity_ids(&self) -> Option<[u32; 30]> {
    let bytes = self.bytes.get(76296..76296 + 120)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct PlotDetail {
  #[doc = "source-name: State"]
  pub state: crate::native::client::game::PlotState,
  #[doc = "source-name: Size"]
  pub size: crate::native::client::game::PlotSize,
  #[doc = "source-name: IsOpen"]
  pub is_open: u8,
  #[doc = "source-name: Unk03"]
  pub unk03: u8,
  #[doc = "source-name: OwnerType"]
  pub owner_type: crate::native::client::game::PlotOwnerType,
  pub __tail: [u8; 8]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PlotOwnerType(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlotOwnerType {
  #[doc = "source-name: FreeCompany"]
  pub const FREE_COMPANY: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlotOwnerType {
  #[doc = "source-name: Individual"]
  pub const INDIVIDUAL: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlotOwnerType {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PlotSize(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlotSize {
  #[doc = "source-name: Large"]
  pub const LARGE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlotSize {
  #[doc = "source-name: Medium"]
  pub const MEDIUM: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlotSize {
  #[doc = "source-name: Small"]
  pub const SMALL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlotSize {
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
pub struct PlotState(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlotState {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlotState {
  #[doc = "source-name: OwnedEstate"]
  pub const OWNED_ESTATE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlotState {
  #[doc = "source-name: OwnedLand"]
  pub const OWNED_LAND: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlotState {
  #[doc = "source-name: UnownedLand"]
  pub const UNOWNED_LAND: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PlotState {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
