// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct HousingWorkshopAirshipData {
  pub __storage: [u8; 10488]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingWorkshopAirshipData {
  #[doc = "source-name: ActiveAirshipId"]
  pub const ACTIVE_AIRSHIP_ID_OFFSET: usize = 1904;
  #[doc = "source-name: ActiveAirshipId"]
  pub unsafe fn active_airship_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_AIRSHIP_ID_OFFSET).cast())
  }
  #[doc = "source-name: ActiveAirshipId"]
  pub unsafe fn set_active_airship_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTIVE_AIRSHIP_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingWorkshopAirshipData {
  #[doc = "source-name: AirshipCount"]
  pub const AIRSHIP_COUNT_OFFSET: usize = 1905;
  #[doc = "source-name: AirshipCount"]
  pub unsafe fn airship_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AIRSHIP_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: AirshipCount"]
  pub unsafe fn set_airship_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AIRSHIP_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingWorkshopAirshipData {
  #[doc = "source-name: _airshipLogs"]
  pub const _AIRSHIP_LOGS_OFFSET: usize = 1912;
  #[doc = "source-name: _airshipLogs"]
  pub unsafe fn _airship_logs(&self) -> [crate::native::client::system::string::Utf8String; 82] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_AIRSHIP_LOGS_OFFSET).cast())
  }
  #[doc = "source-name: _airshipLogs"]
  pub unsafe fn set__airship_logs(&mut self, value: [crate::native::client::system::string::Utf8String; 82]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_AIRSHIP_LOGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingWorkshopAirshipData {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [crate::native::client::game::HousingWorkshopAirshipSubData; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [crate::native::client::game::HousingWorkshopAirshipSubData; 4]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct HousingWorkshopAirshipGathered {
  #[doc = "source-name: ExpGained"]
  pub exp_gained: u32,
  pub __pad_0: [u8; 8],
  #[doc = "source-name: ItemIdPrimary"]
  pub item_id_primary: u32,
  #[doc = "source-name: ItemIdAdditional"]
  pub item_id_additional: u32,
  #[doc = "source-name: ItemCountPrimary"]
  pub item_count_primary: u16,
  #[doc = "source-name: ItemCountAdditional"]
  pub item_count_additional: u16,
  #[doc = "source-name: Unk1Primary"]
  pub unk1_primary: u32,
  #[doc = "source-name: Unk1Additional"]
  pub unk1_additional: u32,
  #[doc = "source-name: Unk2Primary"]
  pub unk2_primary: u32,
  #[doc = "source-name: Unk2Additional"]
  pub unk2_additional: u32,
  #[doc = "source-name: Unk3Primary"]
  pub unk3_primary: u32,
  #[doc = "source-name: Unk3Additional"]
  pub unk3_additional: u32,
  pub __pad_1: [u8; 2],
  #[doc = "source-name: AirshipItemValidPrimary"]
  pub airship_item_valid_primary: u8,
  #[doc = "source-name: AirshipItemValidAdditional"]
  pub airship_item_valid_additional: u8,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HousingWorkshopAirshipSubData {
  pub __pad_0: [u8; 4],
  #[doc = "source-name: RegisterTime"]
  pub register_time: u32,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: RankId"]
  pub rank_id: u8,
  pub __pad_2: [u8; 3],
  #[doc = "source-name: ReturnTime"]
  pub return_time: u32,
  #[doc = "source-name: CurrentExp"]
  pub current_exp: u32,
  #[doc = "source-name: NextLevelExp"]
  pub next_level_exp: u32,
  pub __pad_3: [u8; 4],
  #[doc = "source-name: HullId"]
  pub hull_id: u16,
  #[doc = "source-name: SternId"]
  pub stern_id: u16,
  #[doc = "source-name: BowId"]
  pub bow_id: u16,
  #[doc = "source-name: BridgeId"]
  pub bridge_id: u16,
  #[doc = "source-name: Surveillance"]
  pub surveillance: u16,
  #[doc = "source-name: Retrieval"]
  pub retrieval: u16,
  #[doc = "source-name: Speed"]
  pub speed: u16,
  #[doc = "source-name: Range"]
  pub range: u16,
  #[doc = "source-name: Favor"]
  pub favor: u16,
  pub __pad_4: [u8; 5],
  #[doc = "source-name: _name"]
  pub _name: [u8; 20],
  pub __pad_5: [u8; 9],
  #[doc = "source-name: _gatheredData"]
  pub _gathered_data: [crate::native::client::game::HousingWorkshopAirshipGathered; 5],
  pub __pad_6: [u8; 52],
  #[doc = "source-name: Log"]
  pub log: *mut crate::native::client::system::string::Utf8String,
  pub __tail: [u8; 24]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct HousingWorkshopSubmarineGathered {
  #[doc = "source-name: Point"]
  pub point: u8,
  #[doc = "source-name: PointRating"]
  pub point_rating: crate::native::client::game::SubmarineRating,
  #[doc = "source-name: UnlockedPoint"]
  pub unlocked_point: u8,
  #[doc = "source-name: FirstExploration"]
  pub first_exploration: u8,
  #[doc = "source-name: AdditionalSubmarineUnlocked"]
  pub additional_submarine_unlocked: u8,
  #[doc = "source-name: DoubleDip"]
  pub double_dip: u8,
  #[doc = "source-name: UnknownUshort"]
  pub unknown_ushort: u16,
  #[doc = "source-name: FavorLine"]
  pub favor_line: u32,
  #[doc = "source-name: ExpGained"]
  pub exp_gained: u32,
  #[doc = "source-name: ItemIdPrimary"]
  pub item_id_primary: u32,
  #[doc = "source-name: ItemIdAdditional"]
  pub item_id_additional: u32,
  #[doc = "source-name: ItemCountPrimary"]
  pub item_count_primary: u16,
  #[doc = "source-name: ItemCountAdditional"]
  pub item_count_additional: u16,
  #[doc = "source-name: ItemHQPrimary"]
  pub item_hq_primary: u8,
  #[doc = "source-name: ItemHQAdditional"]
  pub item_hq_additional: u8,
  #[doc = "source-name: UnknownPrimary"]
  pub unknown_primary: u8,
  #[doc = "source-name: UnknownAdditional"]
  pub unknown_additional: u8,
  #[doc = "source-name: SurveyLinePrimary"]
  pub survey_line_primary: u32,
  #[doc = "source-name: SurveyLineAdditional"]
  pub survey_line_additional: u32,
  #[doc = "source-name: YieldLinePrimary"]
  pub yield_line_primary: u32,
  #[doc = "source-name: YieldLineAdditional"]
  pub yield_line_additional: u32,
  #[doc = "source-name: DiscoveredLinePrimary"]
  pub discovered_line_primary: u32,
  #[doc = "source-name: DiscoveredLineAdditional"]
  pub discovered_line_additional: u32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct HousingWorkshopSubmersibleData {
  pub __storage: [u8; 36672]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingWorkshopSubmersibleData {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [crate::native::client::game::HousingWorkshopSubmersibleSubData; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [crate::native::client::game::HousingWorkshopSubmersibleSubData; 4]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingWorkshopSubmersibleData {
  #[doc = "source-name: _dataPointers"]
  pub const _DATA_POINTERS_OFFSET: usize = 35968;
  #[doc = "source-name: _dataPointers"]
  pub unsafe fn _data_pointers(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_housingworkshopsubmersiblesubdata; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_POINTERS_OFFSET).cast())
  }
  #[doc = "source-name: _dataPointers"]
  pub unsafe fn set__data_pointers(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_game_housingworkshopsubmersiblesubdata; 5]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_DATA_POINTERS_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct HousingWorkshopSubmersibleSubData {
  #[doc = "source-name: Parent"]
  pub parent: *mut crate::native::client::game::HousingWorkshopSubmersibleData,
  pub __pad_0: [u8; 6],
  #[doc = "source-name: RankId"]
  pub rank_id: u8,
  pub __pad_1: [u8; 1],
  #[doc = "source-name: RegisterTime"]
  pub register_time: u32,
  #[doc = "source-name: ReturnTime"]
  pub return_time: u32,
  #[doc = "source-name: CurrentExp"]
  pub current_exp: u32,
  #[doc = "source-name: NextLevelExp"]
  pub next_level_exp: u32,
  pub __pad_2: [u8; 2],
  #[doc = "source-name: _name"]
  pub _name: [u8; 20],
  pub __pad_3: [u8; 4],
  #[doc = "source-name: HullId"]
  pub hull_id: u16,
  #[doc = "source-name: SternId"]
  pub stern_id: u16,
  #[doc = "source-name: BowId"]
  pub bow_id: u16,
  #[doc = "source-name: BridgeId"]
  pub bridge_id: u16,
  #[doc = "source-name: _currentExplorationPoints"]
  pub _current_exploration_points: [u8; 5],
  pub __pad_4: [u8; 3],
  #[doc = "source-name: SurveillanceBase"]
  pub surveillance_base: u16,
  #[doc = "source-name: RetrievalBase"]
  pub retrieval_base: u16,
  #[doc = "source-name: SpeedBase"]
  pub speed_base: u16,
  #[doc = "source-name: RangeBase"]
  pub range_base: u16,
  #[doc = "source-name: FavorBase"]
  pub favor_base: u16,
  #[doc = "source-name: SurveillanceBonus"]
  pub surveillance_bonus: u16,
  #[doc = "source-name: RetrievalBonus"]
  pub retrieval_bonus: u16,
  #[doc = "source-name: SpeedBonus"]
  pub speed_bonus: u16,
  #[doc = "source-name: RangeBonus"]
  pub range_bonus: u16,
  #[doc = "source-name: FavorBonus"]
  pub favor_bonus: u16,
  pub __pad_5: [u8; 2],
  #[doc = "source-name: SubmarineRating"]
  pub submarine_rating: crate::native::client::game::SubmarineRating,
  pub __pad_6: [u8; 1],
  #[doc = "source-name: LogSpeed"]
  pub log_speed: u16,
  #[doc = "source-name: _gatheredData"]
  pub _gathered_data: [crate::native::client::game::HousingWorkshopSubmarineGathered; 5],
  pub __pad_7: [u8; 52],
  #[doc = "source-name: _logs"]
  pub _logs: [crate::native::client::system::string::Utf8String; 82],
  pub __tail: [u8; 32]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SubmarineRating(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SubmarineRating {
  #[doc = "source-name: A"]
  pub const A: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SubmarineRating {
  #[doc = "source-name: B"]
  pub const B: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SubmarineRating {
  #[doc = "source-name: C"]
  pub const C: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SubmarineRating {
  #[doc = "source-name: S"]
  pub const S: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SubmarineRating {
  #[doc = "source-name: SS"]
  pub const SS: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SubmarineRating {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WorkshopTerritory {
  pub __storage: [u8; 47312]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopTerritory {
  #[doc = "source-name: Airship"]
  pub const AIRSHIP_OFFSET: usize = 104;
  #[doc = "source-name: Airship"]
  pub unsafe fn airship(&self) -> crate::native::client::game::HousingWorkshopAirshipData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AIRSHIP_OFFSET).cast())
  }
  #[doc = "source-name: Airship"]
  pub unsafe fn set_airship(&mut self, value: crate::native::client::game::HousingWorkshopAirshipData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::AIRSHIP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopTerritory {
  #[doc = "source-name: HouseId"]
  pub const HOUSE_ID_OFFSET: usize = 47280;
  #[doc = "source-name: HouseId"]
  pub unsafe fn house_id(&self) -> crate::native::client::game::HouseId {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOUSE_ID_OFFSET).cast())
  }
  #[doc = "source-name: HouseId"]
  pub unsafe fn set_house_id(&mut self, value: crate::native::client::game::HouseId) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HOUSE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopTerritory {
  #[doc = "source-name: HousingTerritory"]
  pub const HOUSING_TERRITORY_OFFSET: usize = 0;
  #[doc = "source-name: HousingTerritory"]
  pub unsafe fn housing_territory(&self) -> crate::native::client::game::HousingTerritory {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOUSING_TERRITORY_OFFSET).cast())
  }
  #[doc = "source-name: HousingTerritory"]
  pub unsafe fn set_housing_territory(&mut self, value: crate::native::client::game::HousingTerritory) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HOUSING_TERRITORY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopTerritory {
  #[doc = "source-name: Submersible"]
  pub const SUBMERSIBLE_OFFSET: usize = 10592;
  #[doc = "source-name: Submersible"]
  pub unsafe fn submersible(&self) -> crate::native::client::game::HousingWorkshopSubmersibleData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUBMERSIBLE_OFFSET).cast())
  }
  #[doc = "source-name: Submersible"]
  pub unsafe fn set_submersible(&mut self, value: crate::native::client::game::HousingWorkshopSubmersibleData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SUBMERSIBLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopTerritory {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::workshop_territory_members::WorkshopTerritoryVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::workshop_territory_members::WorkshopTerritoryVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopTerritory {
  #[doc = "source-name: HousingTerritory.VirtualTable"]
  pub const BASE_HOUSING_TERRITORY_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: HousingTerritory.VirtualTable"]
  pub unsafe fn base_housing_territory_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::housing_territory_members::HousingTerritoryVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_HOUSING_TERRITORY_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
