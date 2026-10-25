// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BuddyStringArray {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BuddyStringArray {
  #[doc = "source-name: AvailableCombatPoints"]
  pub const AVAILABLE_COMBAT_POINTS_OFFSET: usize = 48;
  #[doc = "source-name: AvailableCombatPoints"]
  pub unsafe fn available_combat_points(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AVAILABLE_COMBAT_POINTS_OFFSET).cast())
  }
  #[doc = "source-name: AvailableCombatPoints"]
  pub unsafe fn set_available_combat_points(&mut self, value: *const core::ffi::c_char) {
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
impl BuddyStringArray {
  #[doc = "source-name: BuddyName"]
  pub const BUDDY_NAME_OFFSET: usize = 0;
  #[doc = "source-name: BuddyName"]
  pub unsafe fn buddy_name(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BUDDY_NAME_OFFSET).cast())
  }
  #[doc = "source-name: BuddyName"]
  pub unsafe fn set_buddy_name(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BUDDY_NAME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BuddyStringArray {
  #[doc = "source-name: CurrentHP"]
  pub const CURRENT_HP_OFFSET: usize = 16;
  #[doc = "source-name: CurrentHP"]
  pub unsafe fn current_hp(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_HP_OFFSET).cast())
  }
  #[doc = "source-name: CurrentHP"]
  pub unsafe fn set_current_hp(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENT_HP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BuddyStringArray {
  #[doc = "source-name: Exp"]
  pub const EXP_OFFSET: usize = 56;
  #[doc = "source-name: Exp"]
  pub unsafe fn exp(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXP_OFFSET).cast())
  }
  #[doc = "source-name: Exp"]
  pub unsafe fn set_exp(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EXP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BuddyStringArray {
  #[doc = "source-name: MaxHP"]
  pub const MAX_HP_OFFSET: usize = 24;
  #[doc = "source-name: MaxHP"]
  pub unsafe fn max_hp(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_HP_OFFSET).cast())
  }
  #[doc = "source-name: MaxHP"]
  pub unsafe fn set_max_hp(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_HP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BuddyStringArray {
  #[doc = "source-name: MaxSummonTime"]
  pub const MAX_SUMMON_TIME_OFFSET: usize = 40;
  #[doc = "source-name: MaxSummonTime"]
  pub unsafe fn max_summon_time(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_SUMMON_TIME_OFFSET).cast())
  }
  #[doc = "source-name: MaxSummonTime"]
  pub unsafe fn set_max_summon_time(&mut self, value: *const core::ffi::c_char) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAX_SUMMON_TIME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BuddyStringArray {
  #[doc = "source-name: RemaningSummonTime"]
  pub const REMANING_SUMMON_TIME_OFFSET: usize = 32;
  #[doc = "source-name: RemaningSummonTime"]
  pub unsafe fn remaning_summon_time(&self) -> *const core::ffi::c_char {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REMANING_SUMMON_TIME_OFFSET).cast())
  }
  #[doc = "source-name: RemaningSummonTime"]
  pub unsafe fn set_remaning_summon_time(&mut self, value: *const core::ffi::c_char) {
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
impl BuddyStringArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [*const core::ffi::c_char; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [*const core::ffi::c_char; 8]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
