// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct RewardsContainer {
  pub __storage: [u8; 1992]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardsContainer {
  #[doc = "source-name: ContentRewards"]
  pub const CONTENT_REWARDS_OFFSET: usize = 0;
  #[doc = "source-name: ContentRewards"]
  pub unsafe fn content_rewards(
    &self
  ) -> crate::native::client::ui::agent::agent_contents_finder_interface_members::RewardsData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_REWARDS_OFFSET).cast())
  }
  #[doc = "source-name: ContentRewards"]
  pub unsafe fn set_content_rewards(
    &mut self,
    value: crate::native::client::ui::agent::agent_contents_finder_interface_members::RewardsData
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTENT_REWARDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardsContainer {
  #[doc = "source-name: ContentRouletteRoleBonusRewards"]
  pub const CONTENT_ROULETTE_ROLE_BONUS_REWARDS_OFFSET: usize = 904;
  #[doc = "source-name: ContentRouletteRoleBonusRewards"]
  pub unsafe fn content_roulette_role_bonus_rewards(
    &self
  ) -> crate::native::client::ui::agent::agent_contents_finder_interface_members::RewardsData {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTENT_ROULETTE_ROLE_BONUS_REWARDS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContentRouletteRoleBonusRewards"]
  pub unsafe fn set_content_roulette_role_bonus_rewards(
    &mut self,
    value: crate::native::client::ui::agent::agent_contents_finder_interface_members::RewardsData
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTENT_ROULETTE_ROLE_BONUS_REWARDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardsContainer {
  #[doc = "source-name: UnkItems3"]
  pub const UNK_ITEMS3_OFFSET: usize = 1448;
  #[doc = "source-name: UnkItems3"]
  pub unsafe fn unk_items3(
    &self
  ) -> crate::native::client::ui::agent::agent_contents_finder_interface_members::RewardsData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_ITEMS3_OFFSET).cast())
  }
  #[doc = "source-name: UnkItems3"]
  pub unsafe fn set_unk_items3(
    &mut self,
    value: crate::native::client::ui::agent::agent_contents_finder_interface_members::RewardsData
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_ITEMS3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardsContainer {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 544;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(&self) -> [crate::native::client::game::InventoryItem; 5] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(&mut self, value: [crate::native::client::game::InventoryItem; 5]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct RewardsData {
  pub __storage: [u8; 544]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardsData {
  #[doc = "source-name: CurrencyA"]
  pub const CURRENCY_A_OFFSET: usize = 516;
  #[doc = "source-name: CurrencyA"]
  pub unsafe fn currency_a(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENCY_A_OFFSET).cast())
  }
  #[doc = "source-name: CurrencyA"]
  pub unsafe fn set_currency_a(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENCY_A_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardsData {
  #[doc = "source-name: CurrencyB"]
  pub const CURRENCY_B_OFFSET: usize = 520;
  #[doc = "source-name: CurrencyB"]
  pub unsafe fn currency_b(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENCY_B_OFFSET).cast())
  }
  #[doc = "source-name: CurrencyB"]
  pub unsafe fn set_currency_b(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENCY_B_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardsData {
  #[doc = "source-name: CurrencyC"]
  pub const CURRENCY_C_OFFSET: usize = 524;
  #[doc = "source-name: CurrencyC"]
  pub unsafe fn currency_c(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENCY_C_OFFSET).cast())
  }
  #[doc = "source-name: CurrencyC"]
  pub unsafe fn set_currency_c(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENCY_C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardsData {
  #[doc = "source-name: Experience"]
  pub const EXPERIENCE_OFFSET: usize = 504;
  #[doc = "source-name: Experience"]
  pub unsafe fn experience(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXPERIENCE_OFFSET).cast())
  }
  #[doc = "source-name: Experience"]
  pub unsafe fn set_experience(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EXPERIENCE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardsData {
  #[doc = "source-name: Gil"]
  pub const GIL_OFFSET: usize = 508;
  #[doc = "source-name: Gil"]
  pub unsafe fn gil(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GIL_OFFSET).cast())
  }
  #[doc = "source-name: Gil"]
  pub unsafe fn set_gil(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GIL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardsData {
  #[doc = "source-name: GrandCompanySeals"]
  pub const GRAND_COMPANY_SEALS_OFFSET: usize = 512;
  #[doc = "source-name: GrandCompanySeals"]
  pub unsafe fn grand_company_seals(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRAND_COMPANY_SEALS_OFFSET).cast())
  }
  #[doc = "source-name: GrandCompanySeals"]
  pub unsafe fn set_grand_company_seals(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GRAND_COMPANY_SEALS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardsData {
  #[doc = "source-name: LimitedTimeBonus"]
  pub const LIMITED_TIME_BONUS_OFFSET: usize = 540;
  #[doc = "source-name: LimitedTimeBonus"]
  pub unsafe fn limited_time_bonus(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LIMITED_TIME_BONUS_OFFSET).cast())
  }
  #[doc = "source-name: LimitedTimeBonus"]
  pub unsafe fn set_limited_time_bonus(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LIMITED_TIME_BONUS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardsData {
  #[doc = "source-name: PvPExp"]
  pub const PV_P_EXP_OFFSET: usize = 528;
  #[doc = "source-name: PvPExp"]
  pub unsafe fn pv_p_exp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PV_P_EXP_OFFSET).cast())
  }
  #[doc = "source-name: PvPExp"]
  pub unsafe fn set_pv_p_exp(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PV_P_EXP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardsData {
  #[doc = "source-name: SeriesExp"]
  pub const SERIES_EXP_OFFSET: usize = 532;
  #[doc = "source-name: SeriesExp"]
  pub unsafe fn series_exp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SERIES_EXP_OFFSET).cast())
  }
  #[doc = "source-name: SeriesExp"]
  pub unsafe fn set_series_exp(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SERIES_EXP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardsData {
  #[doc = "source-name: WolfMarks"]
  pub const WOLF_MARKS_OFFSET: usize = 536;
  #[doc = "source-name: WolfMarks"]
  pub unsafe fn wolf_marks(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WOLF_MARKS_OFFSET).cast())
  }
  #[doc = "source-name: WolfMarks"]
  pub unsafe fn set_wolf_marks(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WOLF_MARKS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RewardsData {
  #[doc = "source-name: _items"]
  pub const _ITEMS_OFFSET: usize = 0;
  #[doc = "source-name: _items"]
  pub unsafe fn _items(&self) -> [crate::native::client::game::InventoryItem; 7] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: _items"]
  pub unsafe fn set__items(&mut self, value: [crate::native::client::game::InventoryItem; 7]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ITEMS_OFFSET).cast(), value);
  }
}
