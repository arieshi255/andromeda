// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ActionBarNumberArray {
  pub __storage: [u8; 22256]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarNumberArray {
  #[doc = "source-name: DisplayPetBar"]
  pub const DISPLAY_PET_BAR_OFFSET: usize = 21928;
  #[doc = "source-name: DisplayPetBar"]
  pub unsafe fn display_pet_bar(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISPLAY_PET_BAR_OFFSET).cast())
  }
  #[doc = "source-name: DisplayPetBar"]
  pub unsafe fn set_display_pet_bar(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DISPLAY_PET_BAR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarNumberArray {
  #[doc = "source-name: HotBarLocked"]
  pub const HOT_BAR_LOCKED_OFFSET: usize = 0;
  #[doc = "source-name: HotBarLocked"]
  pub unsafe fn hot_bar_locked(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOT_BAR_LOCKED_OFFSET).cast())
  }
  #[doc = "source-name: HotBarLocked"]
  pub unsafe fn set_hot_bar_locked(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HOT_BAR_LOCKED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarNumberArray {
  #[doc = "source-name: PulseDotForBar"]
  pub const PULSE_DOT_FOR_BAR_OFFSET: usize = 21892;
  #[doc = "source-name: PulseDotForBar"]
  pub unsafe fn pulse_dot_for_bar(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PULSE_DOT_FOR_BAR_OFFSET).cast())
  }
  #[doc = "source-name: PulseDotForBar"]
  pub unsafe fn set_pulse_dot_for_bar(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PULSE_DOT_FOR_BAR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarNumberArray {
  #[doc = "source-name: PulseDotForSlot"]
  pub const PULSE_DOT_FOR_SLOT_OFFSET: usize = 21896;
  #[doc = "source-name: PulseDotForSlot"]
  pub unsafe fn pulse_dot_for_slot(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PULSE_DOT_FOR_SLOT_OFFSET).cast())
  }
  #[doc = "source-name: PulseDotForSlot"]
  pub unsafe fn set_pulse_dot_for_slot(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PULSE_DOT_FOR_SLOT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarNumberArray {
  #[doc = "source-name: _bars"]
  pub const _BARS_OFFSET: usize = 60;
  #[doc = "source-name: _bars"]
  pub unsafe fn _bars(
    &self
  ) -> [crate::native::client::ui::arrays::action_bar_number_array_members::ActionBarBarNumberArray; 20] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_BARS_OFFSET).cast())
  }
  #[doc = "source-name: _bars"]
  pub unsafe fn set__bars(
    &mut self,
    value: [crate::native::client::ui::arrays::action_bar_number_array_members::ActionBarBarNumberArray; 20]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_BARS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 5564] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 5564]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
