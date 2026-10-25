// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MissionRank(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionRank {
  #[doc = "source-name: Bronze"]
  pub const BRONZE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionRank {
  #[doc = "source-name: Failed"]
  pub const FAILED: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionRank {
  #[doc = "source-name: Gold"]
  pub const GOLD: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionRank {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionRank {
  #[doc = "source-name: Silver"]
  pub const SILVER: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionRank {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WKSJobState {
  pub __storage: [u8; 328]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSJobState {
  #[doc = "source-name: BonusMasterMissionUnitId"]
  pub const BONUS_MASTER_MISSION_UNIT_ID_OFFSET: usize = 320;
  #[doc = "source-name: BonusMasterMissionUnitId"]
  pub unsafe fn bonus_master_mission_unit_id(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::BONUS_MASTER_MISSION_UNIT_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: BonusMasterMissionUnitId"]
  pub unsafe fn set_bonus_master_mission_unit_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BONUS_MASTER_MISSION_UNIT_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSJobState {
  #[doc = "source-name: CriticalMissionData"]
  pub const CRITICAL_MISSION_DATA_OFFSET: usize = 264;
  #[doc = "source-name: CriticalMissionData"]
  pub unsafe fn critical_mission_data(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CRITICAL_MISSION_DATA_OFFSET).cast())
  }
  #[doc = "source-name: CriticalMissionData"]
  pub unsafe fn set_critical_mission_data(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CRITICAL_MISSION_DATA_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSJobState {
  #[doc = "source-name: CriticalMissionTimestamp"]
  pub const CRITICAL_MISSION_TIMESTAMP_OFFSET: usize = 264;
  #[doc = "source-name: CriticalMissionTimestamp"]
  pub unsafe fn critical_mission_timestamp(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CRITICAL_MISSION_TIMESTAMP_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CriticalMissionTimestamp"]
  pub unsafe fn set_critical_mission_timestamp(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CRITICAL_MISSION_TIMESTAMP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSJobState {
  #[doc = "source-name: CriticalMissions"]
  pub const CRITICAL_MISSIONS_OFFSET: usize = 240;
  #[doc = "source-name: CriticalMissions"]
  pub unsafe fn critical_missions(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_wks_wksmanager_wksmissionstate {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CRITICAL_MISSIONS_OFFSET).cast())
  }
  #[doc = "source-name: CriticalMissions"]
  pub unsafe fn set_critical_missions(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_wks_wksmanager_wksmissionstate
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CRITICAL_MISSIONS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSJobState {
  #[doc = "source-name: ExtraBasicMission"]
  pub const EXTRA_BASIC_MISSION_OFFSET: usize = 176;
  #[doc = "source-name: ExtraBasicMission"]
  pub unsafe fn extra_basic_mission(&self) -> crate::native::client::game::wks::wks_manager_members::WKSMissionState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXTRA_BASIC_MISSION_OFFSET).cast())
  }
  #[doc = "source-name: ExtraBasicMission"]
  pub unsafe fn set_extra_basic_mission(
    &mut self,
    value: crate::native::client::game::wks::wks_manager_members::WKSMissionState
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXTRA_BASIC_MISSION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSJobState {
  #[doc = "source-name: ProvisionalMissions"]
  pub const PROVISIONAL_MISSIONS_OFFSET: usize = 216;
  #[doc = "source-name: ProvisionalMissions"]
  pub unsafe fn provisional_missions(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_wks_wksmanager_wksmissionstate {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROVISIONAL_MISSIONS_OFFSET).cast())
  }
  #[doc = "source-name: ProvisionalMissions"]
  pub unsafe fn set_provisional_missions(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_wks_wksmanager_wksmissionstate
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PROVISIONAL_MISSIONS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSJobState {
  #[doc = "source-name: SequentialMissions"]
  pub const SEQUENTIAL_MISSIONS_OFFSET: usize = 192;
  #[doc = "source-name: SequentialMissions"]
  pub unsafe fn sequential_missions(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_wks_wksmanager_wksmissionstate {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEQUENTIAL_MISSIONS_OFFSET).cast())
  }
  #[doc = "source-name: SequentialMissions"]
  pub unsafe fn set_sequential_missions(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_wks_wksmanager_wksmissionstate
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SEQUENTIAL_MISSIONS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSJobState {
  #[doc = "source-name: _masterMissions"]
  pub const _MASTER_MISSIONS_OFFSET: usize = 272;
  #[doc = "source-name: _masterMissions"]
  pub unsafe fn _master_missions(
    &self
  ) -> [crate::native::client::game::wks::wks_manager_members::WKSMasterMissionState; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MASTER_MISSIONS_OFFSET).cast())
  }
  #[doc = "source-name: _masterMissions"]
  pub unsafe fn set__master_missions(
    &mut self,
    value: [crate::native::client::game::wks::wks_manager_members::WKSMasterMissionState; 3]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_MASTER_MISSIONS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSJobState {
  #[doc = "source-name: _missionClasses"]
  pub const _MISSION_CLASSES_OFFSET: usize = 0;
  #[doc = "source-name: _missionClasses"]
  pub unsafe fn _mission_classes(
    &self
  ) -> [crate::native::client::game::wks::wks_manager_members::WKSMissionClassState; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MISSION_CLASSES_OFFSET).cast())
  }
  #[doc = "source-name: _missionClasses"]
  pub unsafe fn set__mission_classes(
    &mut self,
    value: [crate::native::client::game::wks::wks_manager_members::WKSMissionClassState; 4]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_MISSION_CLASSES_OFFSET).cast(),
      value
    );
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct WKSMasterMissionState {
  #[doc = "source-name: WKSMissionState"]
  pub wks_mission_state: crate::native::client::game::wks::wks_manager_members::WKSMissionState,
  #[doc = "source-name: UnkC"]
  pub unk_c: u32
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSMasterMissionState {
  #[doc = "source-name: WKSMissionState.Condition"]
  pub const BASE_WKS_MISSION_STATE_CONDITION_OFFSET: usize = 10;
  #[doc = "source-name: WKSMissionState.Condition"]
  pub unsafe fn base_wks_mission_state_condition_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_WKS_MISSION_STATE_CONDITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSMasterMissionState {
  #[doc = "source-name: WKSMissionState.MissionFlag"]
  pub const BASE_WKS_MISSION_STATE_MISSION_FLAG_OFFSET: usize = 4;
  #[doc = "source-name: WKSMissionState.MissionFlag"]
  pub unsafe fn base_wks_mission_state_mission_flag_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_WKS_MISSION_STATE_MISSION_FLAG_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSMasterMissionState {
  #[doc = "source-name: WKSMissionState.MissionUnitId"]
  pub const BASE_WKS_MISSION_STATE_MISSION_UNIT_ID_OFFSET: usize = 0;
  #[doc = "source-name: WKSMissionState.MissionUnitId"]
  pub unsafe fn base_wks_mission_state_mission_unit_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_WKS_MISSION_STATE_MISSION_UNIT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSMasterMissionState {
  #[doc = "source-name: WKSMissionState.Unk8"]
  pub const BASE_WKS_MISSION_STATE_UNK8_OFFSET: usize = 8;
  #[doc = "source-name: WKSMissionState.Unk8"]
  pub unsafe fn base_wks_mission_state_unk8_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_WKS_MISSION_STATE_UNK8_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSMasterMissionState {
  #[doc = "source-name: WKSMissionState.Unk9"]
  pub const BASE_WKS_MISSION_STATE_UNK9_OFFSET: usize = 9;
  #[doc = "source-name: WKSMissionState.Unk9"]
  pub unsafe fn base_wks_mission_state_unk9_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_WKS_MISSION_STATE_UNK9_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct WKSMissionClassState {
  pub __storage: [u8; 44]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSMissionClassState {
  #[doc = "source-name: Unk24"]
  pub const UNK24_OFFSET: usize = 36;
  #[doc = "source-name: Unk24"]
  pub unsafe fn unk24(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK24_OFFSET).cast())
  }
  #[doc = "source-name: Unk24"]
  pub unsafe fn set_unk24(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK24_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSMissionClassState {
  #[doc = "source-name: Unk26"]
  pub const UNK26_OFFSET: usize = 38;
  #[doc = "source-name: Unk26"]
  pub unsafe fn unk26(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK26_OFFSET).cast())
  }
  #[doc = "source-name: Unk26"]
  pub unsafe fn set_unk26(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK26_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSMissionClassState {
  #[doc = "source-name: _missions"]
  pub const _MISSIONS_OFFSET: usize = 0;
  #[doc = "source-name: _missions"]
  pub unsafe fn _missions(&self) -> [crate::native::client::game::wks::wks_manager_members::WKSMissionState; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MISSIONS_OFFSET).cast())
  }
  #[doc = "source-name: _missions"]
  pub unsafe fn set__missions(
    &mut self,
    value: [crate::native::client::game::wks::wks_manager_members::WKSMissionState; 3]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_MISSIONS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct WKSMissionState {
  #[doc = "source-name: MissionUnitId"]
  pub mission_unit_id: u16,
  pub __pad_0: [u8; 2],
  #[doc = "source-name: MissionFlag"]
  pub mission_flag: u32,
  #[doc = "source-name: Unk8"]
  pub unk8: u8,
  #[doc = "source-name: Unk9"]
  pub unk9: u8,
  #[doc = "source-name: Condition"]
  pub condition: u8,
  pub __tail: [u8; 1]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct WKSState {
  pub __storage: [u8; 4232]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: CollectedIndividual"]
  pub const COLLECTED_INDIVIDUAL_OFFSET: usize = 3656;
  #[doc = "source-name: CollectedIndividual"]
  pub unsafe fn collected_individual(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLLECTED_INDIVIDUAL_OFFSET).cast())
  }
  #[doc = "source-name: CollectedIndividual"]
  pub unsafe fn set_collected_individual(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::COLLECTED_INDIVIDUAL_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: CollectedTotal"]
  pub const COLLECTED_TOTAL_OFFSET: usize = 3654;
  #[doc = "source-name: CollectedTotal"]
  pub unsafe fn collected_total(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLLECTED_TOTAL_OFFSET).cast())
  }
  #[doc = "source-name: CollectedTotal"]
  pub unsafe fn set_collected_total(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COLLECTED_TOTAL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: ConsecutiveGoldCount"]
  pub const CONSECUTIVE_GOLD_COUNT_OFFSET: usize = 3696;
  #[doc = "source-name: ConsecutiveGoldCount"]
  pub unsafe fn consecutive_gold_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONSECUTIVE_GOLD_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ConsecutiveGoldCount"]
  pub unsafe fn set_consecutive_gold_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONSECUTIVE_GOLD_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: CurrentFateControlRowId"]
  pub const CURRENT_FATE_CONTROL_ROW_ID_OFFSET: usize = 16;
  #[doc = "source-name: CurrentFateControlRowId"]
  pub unsafe fn current_fate_control_row_id(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_FATE_CONTROL_ROW_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentFateControlRowId"]
  pub unsafe fn set_current_fate_control_row_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_FATE_CONTROL_ROW_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: CurrentFateId"]
  pub const CURRENT_FATE_ID_OFFSET: usize = 18;
  #[doc = "source-name: CurrentFateId"]
  pub unsafe fn current_fate_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_FATE_ID_OFFSET).cast())
  }
  #[doc = "source-name: CurrentFateId"]
  pub unsafe fn set_current_fate_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_FATE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: CurrentMission"]
  pub const CURRENT_MISSION_OFFSET: usize = 3632;
  #[doc = "source-name: CurrentMission"]
  pub unsafe fn current_mission(&self) -> crate::native::client::game::wks::wks_mission_module_members::MissionState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_MISSION_OFFSET).cast())
  }
  #[doc = "source-name: CurrentMission"]
  pub unsafe fn set_current_mission(
    &mut self,
    value: crate::native::client::game::wks::wks_mission_module_members::MissionState
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_MISSION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: CurrentMissionUnitRowId"]
  pub const CURRENT_MISSION_UNIT_ROW_ID_OFFSET: usize = 3632;
  #[doc = "source-name: CurrentMissionUnitRowId"]
  pub unsafe fn current_mission_unit_row_id(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CURRENT_MISSION_UNIT_ROW_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CurrentMissionUnitRowId"]
  pub unsafe fn set_current_mission_unit_row_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_MISSION_UNIT_ROW_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: CurrentPlanetIndex"]
  pub const CURRENT_PLANET_INDEX_OFFSET: usize = 21;
  #[doc = "source-name: CurrentPlanetIndex"]
  pub unsafe fn current_planet_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_PLANET_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: CurrentPlanetIndex"]
  pub unsafe fn set_current_planet_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CURRENT_PLANET_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: CurrentRank"]
  pub const CURRENT_RANK_OFFSET: usize = 3648;
  #[doc = "source-name: CurrentRank"]
  pub unsafe fn current_rank(&self) -> crate::native::client::game::wks::wks_manager_members::MissionRank {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_RANK_OFFSET).cast())
  }
  #[doc = "source-name: CurrentRank"]
  pub unsafe fn set_current_rank(&mut self, value: crate::native::client::game::wks::wks_manager_members::MissionRank) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENT_RANK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: CurrentScore"]
  pub const CURRENT_SCORE_OFFSET: usize = 3644;
  #[doc = "source-name: CurrentScore"]
  pub unsafe fn current_score(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_SCORE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentScore"]
  pub unsafe fn set_current_score(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_SCORE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: DevGrade"]
  pub const DEV_GRADE_OFFSET: usize = 10;
  #[doc = "source-name: DevGrade"]
  pub unsafe fn dev_grade(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEV_GRADE_OFFSET).cast())
  }
  #[doc = "source-name: DevGrade"]
  pub unsafe fn set_dev_grade(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DEV_GRADE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: FishingBait"]
  pub const FISHING_BAIT_OFFSET: usize = 3700;
  #[doc = "source-name: FishingBait"]
  pub unsafe fn fishing_bait(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FISHING_BAIT_OFFSET).cast())
  }
  #[doc = "source-name: FishingBait"]
  pub unsafe fn set_fishing_bait(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FISHING_BAIT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: LatestPlanetIndex"]
  pub const LATEST_PLANET_INDEX_OFFSET: usize = 22;
  #[doc = "source-name: LatestPlanetIndex"]
  pub unsafe fn latest_planet_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LATEST_PLANET_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: LatestPlanetIndex"]
  pub unsafe fn set_latest_planet_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LATEST_PLANET_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: ProjectState"]
  pub const PROJECT_STATE_OFFSET: usize = 4;
  #[doc = "source-name: ProjectState"]
  pub unsafe fn project_state(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROJECT_STATE_OFFSET).cast())
  }
  #[doc = "source-name: ProjectState"]
  pub unsafe fn set_project_state(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PROJECT_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: ProjectTimestamp"]
  pub const PROJECT_TIMESTAMP_OFFSET: usize = 12;
  #[doc = "source-name: ProjectTimestamp"]
  pub unsafe fn project_timestamp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PROJECT_TIMESTAMP_OFFSET).cast())
  }
  #[doc = "source-name: ProjectTimestamp"]
  pub unsafe fn set_project_timestamp(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PROJECT_TIMESTAMP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: Unk00"]
  pub const UNK00_OFFSET: usize = 0;
  #[doc = "source-name: Unk00"]
  pub unsafe fn unk00(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK00_OFFSET).cast())
  }
  #[doc = "source-name: Unk00"]
  pub unsafe fn set_unk00(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK00_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: Unk01"]
  pub const UNK01_OFFSET: usize = 1;
  #[doc = "source-name: Unk01"]
  pub unsafe fn unk01(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK01_OFFSET).cast())
  }
  #[doc = "source-name: Unk01"]
  pub unsafe fn set_unk01(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK01_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: Unk08"]
  pub const UNK08_OFFSET: usize = 8;
  #[doc = "source-name: Unk08"]
  pub unsafe fn unk08(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK08_OFFSET).cast())
  }
  #[doc = "source-name: Unk08"]
  pub unsafe fn set_unk08(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK08_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: Unk14"]
  pub const UNK14_OFFSET: usize = 20;
  #[doc = "source-name: Unk14"]
  pub unsafe fn unk14(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK14_OFFSET).cast())
  }
  #[doc = "source-name: Unk14"]
  pub unsafe fn set_unk14(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK14_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: _jobStates"]
  pub const _JOB_STATES_OFFSET: usize = 24;
  #[doc = "source-name: _jobStates"]
  pub unsafe fn _job_states(&self) -> [crate::native::client::game::wks::wks_manager_members::WKSJobState; 11] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_JOB_STATES_OFFSET).cast())
  }
  #[doc = "source-name: _jobStates"]
  pub unsafe fn set__job_states(
    &mut self,
    value: [crate::native::client::game::wks::wks_manager_members::WKSJobState; 11]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_JOB_STATES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: _missionCompletionFlags"]
  pub const _MISSION_COMPLETION_FLAGS_OFFSET: usize = 3713;
  #[doc = "source-name: _missionCompletionFlags"]
  pub unsafe fn _mission_completion_flags(&self) -> [u8; 213] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_MISSION_COMPLETION_FLAGS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _missionCompletionFlags"]
  pub unsafe fn set__mission_completion_flags(&mut self, value: [u8; 213]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_MISSION_COMPLETION_FLAGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: _missionGoldFlags"]
  pub const _MISSION_GOLD_FLAGS_OFFSET: usize = 3926;
  #[doc = "source-name: _missionGoldFlags"]
  pub unsafe fn _mission_gold_flags(&self) -> [u8; 213] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_MISSION_GOLD_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: _missionGoldFlags"]
  pub unsafe fn set__mission_gold_flags(&mut self, value: [u8; 213]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_MISSION_GOLD_FLAGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WKSState {
  #[doc = "source-name: _scores"]
  pub const _SCORES_OFFSET: usize = 4140;
  #[doc = "source-name: _scores"]
  pub unsafe fn _scores(&self) -> [i32; 11] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SCORES_OFFSET).cast())
  }
  #[doc = "source-name: _scores"]
  pub unsafe fn set__scores(&mut self, value: [i32; 11]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_SCORES_OFFSET).cast(), value);
  }
}
