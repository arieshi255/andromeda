// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct EnemyListNumberArray {
  pub __storage: [u8; 212]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnemyListNumberArray {
  #[doc = "source-name: EnemyCount"]
  pub const ENEMY_COUNT_OFFSET: usize = 4;
  #[doc = "source-name: EnemyCount"]
  pub unsafe fn enemy_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENEMY_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: EnemyCount"]
  pub unsafe fn set_enemy_count(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENEMY_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnemyListNumberArray {
  #[doc = "source-name: TargetEntityId"]
  pub const TARGET_ENTITY_ID_OFFSET: usize = 8;
  #[doc = "source-name: TargetEntityId"]
  pub unsafe fn target_entity_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: TargetEntityId"]
  pub unsafe fn set_target_entity_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TARGET_ENTITY_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnemyListNumberArray {
  #[doc = "source-name: Unk0"]
  pub const UNK0_OFFSET: usize = 0;
  #[doc = "source-name: Unk0"]
  pub unsafe fn unk0(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK0_OFFSET).cast())
  }
  #[doc = "source-name: Unk0"]
  pub unsafe fn set_unk0(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnemyListNumberArray {
  #[doc = "source-name: Unk4"]
  pub const UNK4_OFFSET: usize = 16;
  #[doc = "source-name: Unk4"]
  pub unsafe fn unk4(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK4_OFFSET).cast())
  }
  #[doc = "source-name: Unk4"]
  pub unsafe fn set_unk4(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnemyListNumberArray {
  #[doc = "source-name: UnkEntityId"]
  pub const UNK_ENTITY_ID_OFFSET: usize = 12;
  #[doc = "source-name: UnkEntityId"]
  pub unsafe fn unk_entity_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: UnkEntityId"]
  pub unsafe fn set_unk_entity_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_ENTITY_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnemyListNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 53] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 53]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnemyListNumberArray {
  #[doc = "source-name: _enemies"]
  pub const _ENEMIES_OFFSET: usize = 20;
  #[doc = "source-name: _enemies"]
  pub unsafe fn _enemies(
    &self
  ) -> [crate::native::client::ui::arrays::enemy_list_number_array_members::EnemyListEnemyNumberArray; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ENEMIES_OFFSET).cast())
  }
  #[doc = "source-name: _enemies"]
  pub unsafe fn set__enemies(
    &mut self,
    value: [crate::native::client::ui::arrays::enemy_list_number_array_members::EnemyListEnemyNumberArray; 8]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ENEMIES_OFFSET).cast(), value);
  }
}
