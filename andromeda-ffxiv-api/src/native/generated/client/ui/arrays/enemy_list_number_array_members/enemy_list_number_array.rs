// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct EnemyListEnemyNumberArray {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnemyListEnemyNumberArray {
  #[doc = "source-name: ActiveInList"]
  pub const ACTIVE_IN_LIST_OFFSET: usize = 16;
  #[doc = "source-name: ActiveInList"]
  pub unsafe fn active_in_list(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_IN_LIST_OFFSET).cast())
  }
  #[doc = "source-name: ActiveInList"]
  pub unsafe fn set_active_in_list(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTIVE_IN_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnemyListEnemyNumberArray {
  #[doc = "source-name: CastPercent"]
  pub const CAST_PERCENT_OFFSET: usize = 8;
  #[doc = "source-name: CastPercent"]
  pub unsafe fn cast_percent(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAST_PERCENT_OFFSET).cast())
  }
  #[doc = "source-name: CastPercent"]
  pub unsafe fn set_cast_percent(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CAST_PERCENT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnemyListEnemyNumberArray {
  #[doc = "source-name: EntityId"]
  pub const ENTITY_ID_OFFSET: usize = 12;
  #[doc = "source-name: EntityId"]
  pub unsafe fn entity_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: EntityId"]
  pub unsafe fn set_entity_id(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENTITY_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnemyListEnemyNumberArray {
  #[doc = "source-name: LockedInList"]
  pub const LOCKED_IN_LIST_OFFSET: usize = 20;
  #[doc = "source-name: LockedInList"]
  pub unsafe fn locked_in_list(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOCKED_IN_LIST_OFFSET).cast())
  }
  #[doc = "source-name: LockedInList"]
  pub unsafe fn set_locked_in_list(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOCKED_IN_LIST_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnemyListEnemyNumberArray {
  #[doc = "source-name: MaxHPPercent"]
  pub const MAX_HP_PERCENT_OFFSET: usize = 4;
  #[doc = "source-name: MaxHPPercent"]
  pub unsafe fn max_hp_percent(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_HP_PERCENT_OFFSET).cast())
  }
  #[doc = "source-name: MaxHPPercent"]
  pub unsafe fn set_max_hp_percent(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAX_HP_PERCENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnemyListEnemyNumberArray {
  #[doc = "source-name: RemainingHPPercent"]
  pub const REMAINING_HP_PERCENT_OFFSET: usize = 0;
  #[doc = "source-name: RemainingHPPercent"]
  pub unsafe fn remaining_hp_percent(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REMAINING_HP_PERCENT_OFFSET).cast())
  }
  #[doc = "source-name: RemainingHPPercent"]
  pub unsafe fn set_remaining_hp_percent(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REMAINING_HP_PERCENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnemyListEnemyNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 6] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 6]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
