// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ActionBarSlotNumberArray {
  pub __storage: [u8; 68]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: ActionId"]
  pub const ACTION_ID_OFFSET: usize = 12;
  #[doc = "source-name: ActionId"]
  pub unsafe fn action_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTION_ID_OFFSET).cast())
  }
  #[doc = "source-name: ActionId"]
  pub unsafe fn set_action_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ACTION_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: ActionType"]
  pub const ACTION_TYPE_OFFSET: usize = 0;
  #[doc = "source-name: ActionType"]
  pub unsafe fn action_type(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTION_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: ActionType"]
  pub unsafe fn set_action_type(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ACTION_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: ChargesCooldownPercent"]
  pub const CHARGES_COOLDOWN_PERCENT_OFFSET: usize = 36;
  #[doc = "source-name: ChargesCooldownPercent"]
  pub unsafe fn charges_cooldown_percent(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CHARGES_COOLDOWN_PERCENT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ChargesCooldownPercent"]
  pub unsafe fn set_charges_cooldown_percent(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARGES_COOLDOWN_PERCENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: CostType"]
  pub const COST_TYPE_OFFSET: usize = 4;
  #[doc = "source-name: CostType"]
  pub unsafe fn cost_type(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COST_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: CostType"]
  pub unsafe fn set_cost_type(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COST_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: CurrentCharges"]
  pub const CURRENT_CHARGES_OFFSET: usize = 52;
  #[doc = "source-name: CurrentCharges"]
  pub unsafe fn current_charges(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_CHARGES_OFFSET).cast())
  }
  #[doc = "source-name: CurrentCharges"]
  pub unsafe fn set_current_charges(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_CHARGES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: DisplayDot"]
  pub const DISPLAY_DOT_OFFSET: usize = 48;
  #[doc = "source-name: DisplayDot"]
  pub unsafe fn display_dot(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISPLAY_DOT_OFFSET).cast())
  }
  #[doc = "source-name: DisplayDot"]
  pub unsafe fn set_display_dot(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DISPLAY_DOT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: Executable"]
  pub const EXECUTABLE_OFFSET: usize = 20;
  #[doc = "source-name: Executable"]
  pub unsafe fn executable(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXECUTABLE_OFFSET).cast())
  }
  #[doc = "source-name: Executable"]
  pub unsafe fn set_executable(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EXECUTABLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: Executable2"]
  pub const EXECUTABLE2_OFFSET: usize = 24;
  #[doc = "source-name: Executable2"]
  pub unsafe fn executable2(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXECUTABLE2_OFFSET).cast())
  }
  #[doc = "source-name: Executable2"]
  pub unsafe fn set_executable2(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EXECUTABLE2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: GlobalCoolDownPercentage"]
  pub const GLOBAL_COOL_DOWN_PERCENTAGE_OFFSET: usize = 32;
  #[doc = "source-name: GlobalCoolDownPercentage"]
  pub unsafe fn global_cool_down_percentage(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::GLOBAL_COOL_DOWN_PERCENTAGE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: GlobalCoolDownPercentage"]
  pub unsafe fn set_global_cool_down_percentage(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GLOBAL_COOL_DOWN_PERCENTAGE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: Glows"]
  pub const GLOWS_OFFSET: usize = 56;
  #[doc = "source-name: Glows"]
  pub unsafe fn glows(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GLOWS_OFFSET).cast())
  }
  #[doc = "source-name: Glows"]
  pub unsafe fn set_glows(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GLOWS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: IconId"]
  pub const ICON_ID_OFFSET: usize = 16;
  #[doc = "source-name: IconId"]
  pub unsafe fn icon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: IconId"]
  pub unsafe fn set_icon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ICON_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: InRange"]
  pub const IN_RANGE_OFFSET: usize = 64;
  #[doc = "source-name: InRange"]
  pub unsafe fn in_range(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IN_RANGE_OFFSET).cast())
  }
  #[doc = "source-name: InRange"]
  pub unsafe fn set_in_range(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IN_RANGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: ManaCost"]
  pub const MANA_COST_OFFSET: usize = 40;
  #[doc = "source-name: ManaCost"]
  pub unsafe fn mana_cost(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MANA_COST_OFFSET).cast())
  }
  #[doc = "source-name: ManaCost"]
  pub unsafe fn set_mana_cost(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MANA_COST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: MaxCharges"]
  pub const MAX_CHARGES_OFFSET: usize = 28;
  #[doc = "source-name: MaxCharges"]
  pub unsafe fn max_charges(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_CHARGES_OFFSET).cast())
  }
  #[doc = "source-name: MaxCharges"]
  pub unsafe fn set_max_charges(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_CHARGES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: Pulses"]
  pub const PULSES_OFFSET: usize = 60;
  #[doc = "source-name: Pulses"]
  pub unsafe fn pulses(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PULSES_OFFSET).cast())
  }
  #[doc = "source-name: Pulses"]
  pub unsafe fn set_pulses(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PULSES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: RechargeTime"]
  pub const RECHARGE_TIME_OFFSET: usize = 40;
  #[doc = "source-name: RechargeTime"]
  pub unsafe fn recharge_time(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECHARGE_TIME_OFFSET).cast())
  }
  #[doc = "source-name: RechargeTime"]
  pub unsafe fn set_recharge_time(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RECHARGE_TIME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 0;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(
    &self
  ) -> crate::native::client::ui::misc::rapture_hotbar_module_members::hotbar_ui_intermediate_members::SlotType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(
    &mut self,
    value: crate::native::client::ui::misc::rapture_hotbar_module_members::hotbar_ui_intermediate_members::SlotType
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActionBarSlotNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 17] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 17]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
