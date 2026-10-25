// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CraftworkDemandShift(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftworkDemandShift {
  #[doc = "source-name: Decreasing"]
  pub const DECREASING: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftworkDemandShift {
  #[doc = "source-name: Increasing"]
  pub const INCREASING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftworkDemandShift {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftworkDemandShift {
  #[doc = "source-name: Plummeting"]
  pub const PLUMMETING: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftworkDemandShift {
  #[doc = "source-name: Skyrocketing"]
  pub const SKYROCKETING: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftworkDemandShift {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CraftworkSupply(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftworkSupply {
  #[doc = "source-name: Insufficient"]
  pub const INSUFFICIENT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftworkSupply {
  #[doc = "source-name: Nonexistent"]
  pub const NONEXISTENT: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftworkSupply {
  #[doc = "source-name: Overflowing"]
  pub const OVERFLOWING: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftworkSupply {
  #[doc = "source-name: Sufficient"]
  pub const SUFFICIENT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftworkSupply {
  #[doc = "source-name: Surplus"]
  pub const SURPLUS: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CraftworkSupply {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MJIAllowedVisitors(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIAllowedVisitors {
  #[doc = "source-name: FreeCompany"]
  pub const FREE_COMPANY: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIAllowedVisitors {
  #[doc = "source-name: Friends"]
  pub const FRIENDS: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIAllowedVisitors {
  #[doc = "source-name: Party"]
  pub const PARTY: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIAllowedVisitors {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct MJIBuildingPlacement {
  pub __pad_0: [u8; 4],
  #[doc = "source-name: PlaceId"]
  pub place_id: u32,
  #[doc = "source-name: SgbId"]
  pub sgb_id: u16,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct MJIFarmPasturePlacement {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: SgbId"]
  pub sgb_id: u8,
  pub __tail: [u8; 3]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct MJILandmarkPlacement {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: HoursToCompletion"]
  pub hours_to_completion: u8,
  #[doc = "source-name: LandmarkId"]
  pub landmark_id: u8,
  #[doc = "source-name: UnderConstruction"]
  pub under_construction: u16,
  #[doc = "source-name: Rotation"]
  pub rotation: u16,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MJIManager {
  pub __storage: [u8; 1088]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: AllowedVisitors"]
  pub const ALLOWED_VISITORS_OFFSET: usize = 8;
  #[doc = "source-name: AllowedVisitors"]
  pub unsafe fn allowed_visitors(&self) -> crate::native::client::game::mji::MJIAllowedVisitors {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ALLOWED_VISITORS_OFFSET).cast())
  }
  #[doc = "source-name: AllowedVisitors"]
  pub unsafe fn set_allowed_visitors(&mut self, value: crate::native::client::game::mji::MJIAllowedVisitors) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ALLOWED_VISITORS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: CabinPlacement"]
  pub const CABIN_PLACEMENT_OFFSET: usize = 644;
  #[doc = "source-name: CabinPlacement"]
  pub unsafe fn cabin_placement(&self) -> crate::native::client::game::mji::MJIBuildingPlacement {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CABIN_PLACEMENT_OFFSET).cast())
  }
  #[doc = "source-name: CabinPlacement"]
  pub unsafe fn set_cabin_placement(&mut self, value: crate::native::client::game::mji::MJIBuildingPlacement) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CABIN_PLACEMENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: CurrentCycleDay"]
  pub const CURRENT_CYCLE_DAY_OFFSET: usize = 936;
  #[doc = "source-name: CurrentCycleDay"]
  pub unsafe fn current_cycle_day(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_CYCLE_DAY_OFFSET).cast())
  }
  #[doc = "source-name: CurrentCycleDay"]
  pub unsafe fn set_current_cycle_day(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_CYCLE_DAY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: CurrentGroove"]
  pub const CURRENT_GROOVE_OFFSET: usize = 1014;
  #[doc = "source-name: CurrentGroove"]
  pub unsafe fn current_groove(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_GROOVE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentGroove"]
  pub unsafe fn set_current_groove(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_GROOVE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: CurrentMode"]
  pub const CURRENT_MODE_OFFSET: usize = 16;
  #[doc = "source-name: CurrentMode"]
  pub unsafe fn current_mode(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_MODE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentMode"]
  pub unsafe fn set_current_mode(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENT_MODE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: CurrentModeItem"]
  pub const CURRENT_MODE_ITEM_OFFSET: usize = 28;
  #[doc = "source-name: CurrentModeItem"]
  pub unsafe fn current_mode_item(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_MODE_ITEM_OFFSET).cast())
  }
  #[doc = "source-name: CurrentModeItem"]
  pub unsafe fn set_current_mode_item(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_MODE_ITEM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: CurrentPopularity"]
  pub const CURRENT_POPULARITY_OFFSET: usize = 752;
  #[doc = "source-name: CurrentPopularity"]
  pub unsafe fn current_popularity(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_POPULARITY_OFFSET).cast())
  }
  #[doc = "source-name: CurrentPopularity"]
  pub unsafe fn set_current_popularity(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_POPULARITY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: DemandDirty"]
  pub const DEMAND_DIRTY_OFFSET: usize = 744;
  #[doc = "source-name: DemandDirty"]
  pub unsafe fn demand_dirty(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEMAND_DIRTY_OFFSET).cast())
  }
  #[doc = "source-name: DemandDirty"]
  pub unsafe fn set_demand_dirty(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DEMAND_DIRTY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: FarmState"]
  pub const FARM_STATE_OFFSET: usize = 304;
  #[doc = "source-name: FarmState"]
  pub unsafe fn farm_state(&self) -> *mut crate::native::client::game::mji::MJIFarmState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FARM_STATE_OFFSET).cast())
  }
  #[doc = "source-name: FarmState"]
  pub unsafe fn set_farm_state(&mut self, value: *mut crate::native::client::game::mji::MJIFarmState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FARM_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: FavorState"]
  pub const FAVOR_STATE_OFFSET: usize = 360;
  #[doc = "source-name: FavorState"]
  pub unsafe fn favor_state(&self) -> *mut crate::native::client::game::mji::MJIFavorState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAVOR_STATE_OFFSET).cast())
  }
  #[doc = "source-name: FavorState"]
  pub unsafe fn set_favor_state(&mut self, value: *mut crate::native::client::game::mji::MJIFavorState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FAVOR_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: GranariesState"]
  pub const GRANARIES_STATE_OFFSET: usize = 320;
  #[doc = "source-name: GranariesState"]
  pub unsafe fn granaries_state(&self) -> *mut crate::native::client::game::mji::MJIGranariesState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRANARIES_STATE_OFFSET).cast())
  }
  #[doc = "source-name: GranariesState"]
  pub unsafe fn set_granaries_state(&mut self, value: *mut crate::native::client::game::mji::MJIGranariesState) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GRANARIES_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: IsPlayerInSanctuary"]
  pub const IS_PLAYER_IN_SANCTUARY_OFFSET: usize = 6;
  #[doc = "source-name: IsPlayerInSanctuary"]
  pub unsafe fn is_player_in_sanctuary(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_PLAYER_IN_SANCTUARY_OFFSET).cast())
  }
  #[doc = "source-name: IsPlayerInSanctuary"]
  pub unsafe fn set_is_player_in_sanctuary(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::IS_PLAYER_IN_SANCTUARY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: IslandState"]
  pub const ISLAND_STATE_OFFSET: usize = 40;
  #[doc = "source-name: IslandState"]
  pub unsafe fn island_state(&self) -> crate::native::client::game::mji::IslandState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ISLAND_STATE_OFFSET).cast())
  }
  #[doc = "source-name: IslandState"]
  pub unsafe fn set_island_state(&mut self, value: crate::native::client::game::mji::IslandState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ISLAND_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: NextPopularity"]
  pub const NEXT_POPULARITY_OFFSET: usize = 753;
  #[doc = "source-name: NextPopularity"]
  pub unsafe fn next_popularity(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEXT_POPULARITY_OFFSET).cast())
  }
  #[doc = "source-name: NextPopularity"]
  pub unsafe fn set_next_popularity(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NEXT_POPULARITY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: PastureHandler"]
  pub const PASTURE_HANDLER_OFFSET: usize = 296;
  #[doc = "source-name: PastureHandler"]
  pub unsafe fn pasture_handler(&self) -> *mut crate::native::client::game::mji::MJIPastureHandler {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PASTURE_HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: PastureHandler"]
  pub unsafe fn set_pasture_handler(&mut self, value: *mut crate::native::client::game::mji::MJIPastureHandler) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PASTURE_HANDLER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: RequestDemandCraftId"]
  pub const REQUEST_DEMAND_CRAFT_ID_OFFSET: usize = 736;
  #[doc = "source-name: RequestDemandCraftId"]
  pub unsafe fn request_demand_craft_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUEST_DEMAND_CRAFT_ID_OFFSET).cast())
  }
  #[doc = "source-name: RequestDemandCraftId"]
  pub unsafe fn set_request_demand_craft_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REQUEST_DEMAND_CRAFT_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: RequestDemandType"]
  pub const REQUEST_DEMAND_TYPE_OFFSET: usize = 740;
  #[doc = "source-name: RequestDemandType"]
  pub unsafe fn request_demand_type(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUEST_DEMAND_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: RequestDemandType"]
  pub unsafe fn set_request_demand_type(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REQUEST_DEMAND_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: TerritoryId"]
  pub const TERRITORY_ID_OFFSET: usize = 0;
  #[doc = "source-name: TerritoryId"]
  pub unsafe fn territory_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TERRITORY_ID_OFFSET).cast())
  }
  #[doc = "source-name: TerritoryId"]
  pub unsafe fn set_territory_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TERRITORY_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: Unk2"]
  pub const UNK2_OFFSET: usize = 2;
  #[doc = "source-name: Unk2"]
  pub unsafe fn unk2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2_OFFSET).cast())
  }
  #[doc = "source-name: Unk2"]
  pub unsafe fn set_unk2(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: Unk3"]
  pub const UNK3_OFFSET: usize = 3;
  #[doc = "source-name: Unk3"]
  pub unsafe fn unk3(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK3_OFFSET).cast())
  }
  #[doc = "source-name: Unk3"]
  pub unsafe fn set_unk3(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: Unk4"]
  pub const UNK4_OFFSET: usize = 4;
  #[doc = "source-name: Unk4"]
  pub unsafe fn unk4(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK4_OFFSET).cast())
  }
  #[doc = "source-name: Unk4"]
  pub unsafe fn set_unk4(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: Unk5"]
  pub const UNK5_OFFSET: usize = 5;
  #[doc = "source-name: Unk5"]
  pub unsafe fn unk5(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK5_OFFSET).cast())
  }
  #[doc = "source-name: Unk5"]
  pub unsafe fn set_unk5(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK5_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: _buildingPlacements"]
  pub const _BUILDING_PLACEMENTS_OFFSET: usize = 548;
  #[doc = "source-name: _buildingPlacements"]
  pub unsafe fn _building_placements(&self) -> [crate::native::client::game::mji::MJIBuildingPlacement; 6] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_BUILDING_PLACEMENTS_OFFSET).cast())
  }
  #[doc = "source-name: _buildingPlacements"]
  pub unsafe fn set__building_placements(
    &mut self,
    value: [crate::native::client::game::mji::MJIBuildingPlacement; 6]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_BUILDING_PLACEMENTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: _craftworksRestDays"]
  pub const _CRAFTWORKS_REST_DAYS_OFFSET: usize = 937;
  #[doc = "source-name: _craftworksRestDays"]
  pub unsafe fn _craftworks_rest_days(&self) -> [u8; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CRAFTWORKS_REST_DAYS_OFFSET).cast())
  }
  #[doc = "source-name: _craftworksRestDays"]
  pub unsafe fn set__craftworks_rest_days(&mut self, value: [u8; 4]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_CRAFTWORKS_REST_DAYS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: _farmPlacements"]
  pub const _FARM_PLACEMENTS_OFFSET: usize = 660;
  #[doc = "source-name: _farmPlacements"]
  pub unsafe fn _farm_placements(&self) -> [crate::native::client::game::mji::MJIFarmPasturePlacement; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FARM_PLACEMENTS_OFFSET).cast())
  }
  #[doc = "source-name: _farmPlacements"]
  pub unsafe fn set__farm_placements(&mut self, value: [crate::native::client::game::mji::MJIFarmPasturePlacement; 3]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_FARM_PLACEMENTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: _landmarkPlacements"]
  pub const _LANDMARK_PLACEMENTS_OFFSET: usize = 468;
  #[doc = "source-name: _landmarkPlacements"]
  pub unsafe fn _landmark_placements(&self) -> [crate::native::client::game::mji::MJILandmarkPlacement; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LANDMARK_PLACEMENTS_OFFSET).cast())
  }
  #[doc = "source-name: _landmarkPlacements"]
  pub unsafe fn set__landmark_placements(
    &mut self,
    value: [crate::native::client::game::mji::MJILandmarkPlacement; 5]
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_LANDMARK_PLACEMENTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: _pasturePlacements"]
  pub const _PASTURE_PLACEMENTS_OFFSET: usize = 696;
  #[doc = "source-name: _pasturePlacements"]
  pub unsafe fn _pasture_placements(&self) -> [crate::native::client::game::mji::MJIFarmPasturePlacement; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PASTURE_PLACEMENTS_OFFSET).cast())
  }
  #[doc = "source-name: _pasturePlacements"]
  pub unsafe fn set__pasture_placements(
    &mut self,
    value: [crate::native::client::game::mji::MJIFarmPasturePlacement; 3]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PASTURE_PLACEMENTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIManager {
  #[doc = "source-name: _supplyAndDemandShifts"]
  pub const _SUPPLY_AND_DEMAND_SHIFTS_OFFSET: usize = 754;
  #[doc = "source-name: _supplyAndDemandShifts"]
  pub unsafe fn _supply_and_demand_shifts(&self) -> [u8; 91] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_SUPPLY_AND_DEMAND_SHIFTS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _supplyAndDemandShifts"]
  pub unsafe fn set__supply_and_demand_shifts(&mut self, value: [u8; 91]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_SUPPLY_AND_DEMAND_SHIFTS_OFFSET)
        .cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MJIMinimapIcons(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIMinimapIcons {
  #[doc = "source-name: Aquatic"]
  pub const AQUATIC: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIMinimapIcons {
  #[doc = "source-name: Minerals"]
  pub const MINERALS: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIMinimapIcons {
  #[doc = "source-name: Soils"]
  pub const SOILS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIMinimapIcons {
  #[doc = "source-name: Trees"]
  pub const TREES: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIMinimapIcons {
  #[doc = "source-name: Vegetation"]
  pub const VEGETATION: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIMinimapIcons {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::mji::MJIManager {
  /// source-name: GetFarmSlotCount
  /// Generated native callable for GetFarmSlotCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_farm_slot_count_6291ff9354<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6291ff9354fc>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::mji::MJIManager {
  /// source-name: GetPastureSlotCount
  /// Generated native callable for GetPastureSlotCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_pasture_slot_count_ae77c42a27<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ae77c42a275c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::mji::MJIManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_d1e76b3af4<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_d1e76b3af486>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::mji::MJIManager {
  /// source-name: IsFunctionUnlocked
  /// Generated native callable for IsFunctionUnlocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_function_unlocked_667ac921e1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    function_id: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_667ac921e11d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, function_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::mji::MJIManager {
  /// source-name: IsItemLocked
  /// Generated native callable for IsItemLocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_item_locked_e72267cb03<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e72267cb030f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, item_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::mji::MJIManager {
  /// source-name: IsPouchItemLocked
  /// Generated native callable for IsPouchItemLocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_pouch_item_locked_7b355f4416<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    item_id: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_7b355f4416c2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, item_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::mji::MJIManager {
  /// source-name: IsRecipeUnlocked
  /// Generated native callable for IsRecipeUnlocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_recipe_unlocked_196aae04ee<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    recipe_id: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_196aae04ee55>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, recipe_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::mji::MJIManager {
  /// source-name: RequestDemandFull
  /// Generated native callable for RequestDemandFull.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn request_demand_full_49663a3138<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_49663a3138f8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::mji::MJIManager {
  /// source-name: RequestFavorData
  /// Generated native callable for RequestFavorData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn request_favor_data_368ab60c94<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_368ab60c94cb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::mji::MJIManager {
  /// source-name: ScheduleCraft
  /// Generated native callable for ScheduleCraft.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn schedule_craft_47f5777405<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    craft_object_id: u16,
    starting_hour: u8,
    cycle: u8,
    workshop: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_47f577740551>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u16, u8, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_receiver, craft_object_id, starting_hour, cycle, workshop)
      });
    }
  }
}