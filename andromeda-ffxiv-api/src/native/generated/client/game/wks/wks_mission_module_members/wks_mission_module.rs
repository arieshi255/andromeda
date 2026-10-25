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
#[repr(C, align(4))]
pub struct MissionState {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionState {
  #[doc = "source-name: CollectedIndividual"]
  pub const COLLECTED_INDIVIDUAL_OFFSET: usize = 24;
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
impl MissionState {
  #[doc = "source-name: CollectedTotal"]
  pub const COLLECTED_TOTAL_OFFSET: usize = 22;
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
impl MissionState {
  #[doc = "source-name: MissionUnitRowId"]
  pub const MISSION_UNIT_ROW_ID_OFFSET: usize = 0;
  #[doc = "source-name: MissionUnitRowId"]
  pub unsafe fn mission_unit_row_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MISSION_UNIT_ROW_ID_OFFSET).cast())
  }
  #[doc = "source-name: MissionUnitRowId"]
  pub unsafe fn set_mission_unit_row_id(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MISSION_UNIT_ROW_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionState {
  #[doc = "source-name: Rank"]
  pub const RANK_OFFSET: usize = 16;
  #[doc = "source-name: Rank"]
  pub unsafe fn rank(&self) -> crate::native::client::game::wks::wks_mission_module_members::MissionRank {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RANK_OFFSET).cast())
  }
  #[doc = "source-name: Rank"]
  pub unsafe fn set_rank(&mut self, value: crate::native::client::game::wks::wks_mission_module_members::MissionRank) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RANK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionState {
  #[doc = "source-name: Score"]
  pub const SCORE_OFFSET: usize = 12;
  #[doc = "source-name: Score"]
  pub unsafe fn score(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCORE_OFFSET).cast())
  }
  #[doc = "source-name: Score"]
  pub unsafe fn set_score(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCORE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionState {
  #[doc = "source-name: ScoreUInt"]
  pub const SCORE_U_INT_OFFSET: usize = 12;
  #[doc = "source-name: ScoreUInt"]
  pub unsafe fn score_u_int(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCORE_U_INT_OFFSET).cast())
  }
  #[doc = "source-name: ScoreUInt"]
  pub unsafe fn set_score_u_int(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCORE_U_INT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MissionState {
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
