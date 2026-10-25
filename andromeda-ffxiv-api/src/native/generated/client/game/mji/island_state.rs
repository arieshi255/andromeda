// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct IslandState {
  #[doc = "source-name: CanEditIsland"]
  pub can_edit_island: u8,
  #[doc = "source-name: CurrentRank"]
  pub current_rank: u8,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: CurrentXP"]
  pub current_xp: u32,
  #[doc = "source-name: CurrentProgress"]
  pub current_progress: u8,
  #[doc = "source-name: VillageDevelopmentLevel"]
  pub village_development_level: u8,
  #[doc = "source-name: PathsGlamourId"]
  pub paths_glamour_id: u8,
  #[doc = "source-name: GroundsGlamourId"]
  pub grounds_glamour_id: u8,
  #[doc = "source-name: SlopesGlamourId"]
  pub slopes_glamour_id: u8,
  #[doc = "source-name: _unlockedKeyItems"]
  pub _unlocked_key_items: [u8; 3],
  #[doc = "source-name: _unlockedRecipes"]
  pub _unlocked_recipes: [u8; 3],
  pub __pad_1: [u8; 1],
  #[doc = "source-name: _lockedPouchItems"]
  pub _locked_pouch_items: [u8; 109],
  #[doc = "source-name: Farm"]
  pub farm: crate::native::client::game::mji::MJIFarmPasture,
  #[doc = "source-name: Pasture"]
  pub pasture: crate::native::client::game::mji::MJIFarmPasture,
  #[doc = "source-name: PastureUnderCare"]
  pub pasture_under_care: u8,
  #[doc = "source-name: PastureDailyCareFee"]
  pub pasture_daily_care_fee: u16,
  #[doc = "source-name: FarmDailyCareFee"]
  pub farm_daily_care_fee: u16,
  #[doc = "source-name: _landmarkHoursToCompletion"]
  pub _landmark_hours_to_completion: [u8; 5],
  #[doc = "source-name: _landmarkIds"]
  pub _landmark_ids: [u8; 5],
  #[doc = "source-name: _landmarkUnderConstruction"]
  pub _landmark_under_construction: [u8; 5],
  #[doc = "source-name: _landmarkRotation"]
  pub _landmark_rotation: [u8; 5],
  pub __pad_2: [u8; 6],
  #[doc = "source-name: Workshops"]
  pub workshops: crate::native::client::game::mji::MJIWorkshops,
  pub __pad_3: [u8; 4],
  #[doc = "source-name: Granaries"]
  pub granaries: crate::native::client::game::mji::MJIGranaries,
  pub __pad_4: [u8; 6],
  #[doc = "source-name: CabinLevel"]
  pub cabin_level: u8,
  #[doc = "source-name: CabinGlamour"]
  pub cabin_glamour: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct MJIFarmPasture {
  #[doc = "source-name: Level"]
  pub level: u8,
  #[doc = "source-name: HoursToCompletion"]
  pub hours_to_completion: u8,
  #[doc = "source-name: UnderConstruction"]
  pub under_construction: u8,
  #[doc = "source-name: EligibleForCare"]
  pub eligible_for_care: u8
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct MJIGranaries {
  pub __storage: [u8; 18]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIGranaries {
  #[doc = "source-name: BuildingLevel"]
  pub const BUILDING_LEVEL_OFFSET: usize = 6;
  #[doc = "source-name: BuildingLevel"]
  pub unsafe fn building_level(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BUILDING_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: BuildingLevel"]
  pub unsafe fn set_building_level(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BUILDING_LEVEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIGranaries {
  #[doc = "source-name: GlamourLevel"]
  pub const GLAMOUR_LEVEL_OFFSET: usize = 2;
  #[doc = "source-name: GlamourLevel"]
  pub unsafe fn glamour_level(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GLAMOUR_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: GlamourLevel"]
  pub unsafe fn set_glamour_level(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GLAMOUR_LEVEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIGranaries {
  #[doc = "source-name: HoursToCompletion"]
  pub const HOURS_TO_COMPLETION_OFFSET: usize = 4;
  #[doc = "source-name: HoursToCompletion"]
  pub unsafe fn hours_to_completion(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOURS_TO_COMPLETION_OFFSET).cast())
  }
  #[doc = "source-name: HoursToCompletion"]
  pub unsafe fn set_hours_to_completion(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HOURS_TO_COMPLETION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIGranaries {
  #[doc = "source-name: PlaceId"]
  pub const PLACE_ID_OFFSET: usize = 0;
  #[doc = "source-name: PlaceId"]
  pub unsafe fn place_id(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLACE_ID_OFFSET).cast())
  }
  #[doc = "source-name: PlaceId"]
  pub unsafe fn set_place_id(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PLACE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIGranaries {
  #[doc = "source-name: UnderConstruction"]
  pub const UNDER_CONSTRUCTION_OFFSET: usize = 8;
  #[doc = "source-name: UnderConstruction"]
  pub unsafe fn under_construction(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNDER_CONSTRUCTION_OFFSET).cast())
  }
  #[doc = "source-name: UnderConstruction"]
  pub unsafe fn set_under_construction(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNDER_CONSTRUCTION_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct MJIWorkshops {
  pub __storage: [u8; 28]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIWorkshops {
  #[doc = "source-name: BuildingLevel"]
  pub const BUILDING_LEVEL_OFFSET: usize = 12;
  #[doc = "source-name: BuildingLevel"]
  pub unsafe fn building_level(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BUILDING_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: BuildingLevel"]
  pub unsafe fn set_building_level(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BUILDING_LEVEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIWorkshops {
  #[doc = "source-name: GlamourLevel"]
  pub const GLAMOUR_LEVEL_OFFSET: usize = 4;
  #[doc = "source-name: GlamourLevel"]
  pub unsafe fn glamour_level(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GLAMOUR_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: GlamourLevel"]
  pub unsafe fn set_glamour_level(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GLAMOUR_LEVEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIWorkshops {
  #[doc = "source-name: HoursToCompletion"]
  pub const HOURS_TO_COMPLETION_OFFSET: usize = 8;
  #[doc = "source-name: HoursToCompletion"]
  pub unsafe fn hours_to_completion(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOURS_TO_COMPLETION_OFFSET).cast())
  }
  #[doc = "source-name: HoursToCompletion"]
  pub unsafe fn set_hours_to_completion(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HOURS_TO_COMPLETION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIWorkshops {
  #[doc = "source-name: PlaceId"]
  pub const PLACE_ID_OFFSET: usize = 0;
  #[doc = "source-name: PlaceId"]
  pub unsafe fn place_id(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLACE_ID_OFFSET).cast())
  }
  #[doc = "source-name: PlaceId"]
  pub unsafe fn set_place_id(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PLACE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MJIWorkshops {
  #[doc = "source-name: UnderConstruction"]
  pub const UNDER_CONSTRUCTION_OFFSET: usize = 16;
  #[doc = "source-name: UnderConstruction"]
  pub unsafe fn under_construction(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNDER_CONSTRUCTION_OFFSET).cast())
  }
  #[doc = "source-name: UnderConstruction"]
  pub unsafe fn set_under_construction(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNDER_CONSTRUCTION_OFFSET).cast(),
      value
    );
  }
}
