// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct BuddyNumberArray {
  pub __storage: [u8; 40]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BuddyNumberArray {
  #[doc = "source-name: AvailableCombatPoints"]
  pub const AVAILABLE_COMBAT_POINTS_OFFSET: usize = 24;
  #[doc = "source-name: AvailableCombatPoints"]
  pub unsafe fn available_combat_points(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AVAILABLE_COMBAT_POINTS_OFFSET).cast())
  }
  #[doc = "source-name: AvailableCombatPoints"]
  pub unsafe fn set_available_combat_points(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AVAILABLE_COMBAT_POINTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BuddyNumberArray {
  #[doc = "source-name: BuddyRank"]
  pub const BUDDY_RANK_OFFSET: usize = 32;
  #[doc = "source-name: BuddyRank"]
  pub unsafe fn buddy_rank(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BUDDY_RANK_OFFSET).cast())
  }
  #[doc = "source-name: BuddyRank"]
  pub unsafe fn set_buddy_rank(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BUDDY_RANK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BuddyNumberArray {
  #[doc = "source-name: CurrentExp"]
  pub const CURRENT_EXP_OFFSET: usize = 0;
  #[doc = "source-name: CurrentExp"]
  pub unsafe fn current_exp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_EXP_OFFSET).cast())
  }
  #[doc = "source-name: CurrentExp"]
  pub unsafe fn set_current_exp(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENT_EXP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BuddyNumberArray {
  #[doc = "source-name: CurrentHP"]
  pub const CURRENT_HP_OFFSET: usize = 8;
  #[doc = "source-name: CurrentHP"]
  pub unsafe fn current_hp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_HP_OFFSET).cast())
  }
  #[doc = "source-name: CurrentHP"]
  pub unsafe fn set_current_hp(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENT_HP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BuddyNumberArray {
  #[doc = "source-name: MaxExp"]
  pub const MAX_EXP_OFFSET: usize = 4;
  #[doc = "source-name: MaxExp"]
  pub unsafe fn max_exp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_EXP_OFFSET).cast())
  }
  #[doc = "source-name: MaxExp"]
  pub unsafe fn set_max_exp(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_EXP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BuddyNumberArray {
  #[doc = "source-name: MaxHP"]
  pub const MAX_HP_OFFSET: usize = 12;
  #[doc = "source-name: MaxHP"]
  pub unsafe fn max_hp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_HP_OFFSET).cast())
  }
  #[doc = "source-name: MaxHP"]
  pub unsafe fn set_max_hp(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_HP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BuddyNumberArray {
  #[doc = "source-name: MaxSummonTime"]
  pub const MAX_SUMMON_TIME_OFFSET: usize = 20;
  #[doc = "source-name: MaxSummonTime"]
  pub unsafe fn max_summon_time(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_SUMMON_TIME_OFFSET).cast())
  }
  #[doc = "source-name: MaxSummonTime"]
  pub unsafe fn set_max_summon_time(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAX_SUMMON_TIME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BuddyNumberArray {
  #[doc = "source-name: RemaningSummonTime"]
  pub const REMANING_SUMMON_TIME_OFFSET: usize = 16;
  #[doc = "source-name: RemaningSummonTime"]
  pub unsafe fn remaning_summon_time(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REMANING_SUMMON_TIME_OFFSET).cast())
  }
  #[doc = "source-name: RemaningSummonTime"]
  pub unsafe fn set_remaning_summon_time(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REMANING_SUMMON_TIME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BuddyNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 10]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
