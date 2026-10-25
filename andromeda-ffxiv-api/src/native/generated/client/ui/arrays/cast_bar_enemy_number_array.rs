// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct CastBarEnemyNumberArray {
  pub __storage: [u8; 168]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarEnemyNumberArray {
  #[doc = "source-name: Active"]
  pub const ACTIVE_OFFSET: usize = 0;
  #[doc = "source-name: Active"]
  pub unsafe fn active(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_OFFSET).cast())
  }
  #[doc = "source-name: Active"]
  pub unsafe fn set_active(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ACTIVE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarEnemyNumberArray {
  #[doc = "source-name: CastBarCount"]
  pub const CAST_BAR_COUNT_OFFSET: usize = 4;
  #[doc = "source-name: CastBarCount"]
  pub unsafe fn cast_bar_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAST_BAR_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: CastBarCount"]
  pub unsafe fn set_cast_bar_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CAST_BAR_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarEnemyNumberArray {
  #[doc = "source-name: _castBarData"]
  pub const _CAST_BAR_DATA_OFFSET: usize = 8;
  #[doc = "source-name: _castBarData"]
  pub unsafe fn _cast_bar_data(
    &self
  ) -> [crate::native::client::ui::arrays::cast_bar_enemy_number_array_members::CastBarArrayData; 10] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CAST_BAR_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _castBarData"]
  pub unsafe fn set__cast_bar_data(
    &mut self,
    value: [crate::native::client::ui::arrays::cast_bar_enemy_number_array_members::CastBarArrayData; 10]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CAST_BAR_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastBarEnemyNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 42] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 42]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
