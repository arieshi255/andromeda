// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct HudNumberArray {
  pub __storage: [u8; 652]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: ChainCount"]
  pub const CHAIN_COUNT_OFFSET: usize = 648;
  #[doc = "source-name: ChainCount"]
  pub unsafe fn chain_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHAIN_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ChainCount"]
  pub unsafe fn set_chain_count(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHAIN_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: CurrentCp"]
  pub const CURRENT_CP_OFFSET: usize = 24;
  #[doc = "source-name: CurrentCp"]
  pub unsafe fn current_cp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_CP_OFFSET).cast())
  }
  #[doc = "source-name: CurrentCp"]
  pub unsafe fn set_current_cp(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENT_CP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: CurrentExp"]
  pub const CURRENT_EXP_OFFSET: usize = 64;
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
impl HudNumberArray {
  #[doc = "source-name: CurrentGp"]
  pub const CURRENT_GP_OFFSET: usize = 32;
  #[doc = "source-name: CurrentGp"]
  pub unsafe fn current_gp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_GP_OFFSET).cast())
  }
  #[doc = "source-name: CurrentGp"]
  pub unsafe fn set_current_gp(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENT_GP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: CurrentHealth"]
  pub const CURRENT_HEALTH_OFFSET: usize = 0;
  #[doc = "source-name: CurrentHealth"]
  pub unsafe fn current_health(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_HEALTH_OFFSET).cast())
  }
  #[doc = "source-name: CurrentHealth"]
  pub unsafe fn set_current_health(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_HEALTH_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: CurrentJobIconId"]
  pub const CURRENT_JOB_ICON_ID_OFFSET: usize = 112;
  #[doc = "source-name: CurrentJobIconId"]
  pub unsafe fn current_job_icon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_JOB_ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: CurrentJobIconId"]
  pub unsafe fn set_current_job_icon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_JOB_ICON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: CurrentJobId"]
  pub const CURRENT_JOB_ID_OFFSET: usize = 104;
  #[doc = "source-name: CurrentJobId"]
  pub unsafe fn current_job_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_JOB_ID_OFFSET).cast())
  }
  #[doc = "source-name: CurrentJobId"]
  pub unsafe fn set_current_job_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_JOB_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: CurrentJobId2"]
  pub const CURRENT_JOB_ID2_OFFSET: usize = 108;
  #[doc = "source-name: CurrentJobId2"]
  pub unsafe fn current_job_id2(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_JOB_ID2_OFFSET).cast())
  }
  #[doc = "source-name: CurrentJobId2"]
  pub unsafe fn set_current_job_id2(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_JOB_ID2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: CurrentLevel"]
  pub const CURRENT_LEVEL_OFFSET: usize = 96;
  #[doc = "source-name: CurrentLevel"]
  pub unsafe fn current_level(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: CurrentLevel"]
  pub unsafe fn set_current_level(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_LEVEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: CurrentLevel2"]
  pub const CURRENT_LEVEL2_OFFSET: usize = 100;
  #[doc = "source-name: CurrentLevel2"]
  pub unsafe fn current_level2(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_LEVEL2_OFFSET).cast())
  }
  #[doc = "source-name: CurrentLevel2"]
  pub unsafe fn set_current_level2(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_LEVEL2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: CurrentMana"]
  pub const CURRENT_MANA_OFFSET: usize = 8;
  #[doc = "source-name: CurrentMana"]
  pub unsafe fn current_mana(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_MANA_OFFSET).cast())
  }
  #[doc = "source-name: CurrentMana"]
  pub unsafe fn set_current_mana(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENT_MANA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: CurrentMana2"]
  pub const CURRENT_MANA2_OFFSET: usize = 40;
  #[doc = "source-name: CurrentMana2"]
  pub unsafe fn current_mana2(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_MANA2_OFFSET).cast())
  }
  #[doc = "source-name: CurrentMana2"]
  pub unsafe fn set_current_mana2(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_MANA2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: CurrentTp"]
  pub const CURRENT_TP_OFFSET: usize = 16;
  #[doc = "source-name: CurrentTp"]
  pub unsafe fn current_tp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_TP_OFFSET).cast())
  }
  #[doc = "source-name: CurrentTp"]
  pub unsafe fn set_current_tp(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENT_TP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: ExpGaugeFillPercent"]
  pub const EXP_GAUGE_FILL_PERCENT_OFFSET: usize = 68;
  #[doc = "source-name: ExpGaugeFillPercent"]
  pub unsafe fn exp_gauge_fill_percent(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXP_GAUGE_FILL_PERCENT_OFFSET).cast())
  }
  #[doc = "source-name: ExpGaugeFillPercent"]
  pub unsafe fn set_exp_gauge_fill_percent(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXP_GAUGE_FILL_PERCENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: GrandCompanyIconId"]
  pub const GRAND_COMPANY_ICON_ID_OFFSET: usize = 640;
  #[doc = "source-name: GrandCompanyIconId"]
  pub unsafe fn grand_company_icon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRAND_COMPANY_ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: GrandCompanyIconId"]
  pub unsafe fn set_grand_company_icon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GRAND_COMPANY_ICON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: GrandCompanyRankIconId"]
  pub const GRAND_COMPANY_RANK_ICON_ID_OFFSET: usize = 644;
  #[doc = "source-name: GrandCompanyRankIconId"]
  pub unsafe fn grand_company_rank_icon_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::GRAND_COMPANY_RANK_ICON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: GrandCompanyRankIconId"]
  pub unsafe fn set_grand_company_rank_icon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GRAND_COMPANY_RANK_ICON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: JobType"]
  pub const JOB_TYPE_OFFSET: usize = 116;
  #[doc = "source-name: JobType"]
  pub unsafe fn job_type(&self) -> crate::native::client::ui::arrays::hud_number_array_members::HudJobType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: JobType"]
  pub unsafe fn set_job_type(
    &mut self,
    value: crate::native::client::ui::arrays::hud_number_array_members::HudJobType
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: JobType2"]
  pub const JOB_TYPE2_OFFSET: usize = 120;
  #[doc = "source-name: JobType2"]
  pub unsafe fn job_type2(&self) -> crate::native::client::ui::arrays::hud_number_array_members::HudJobType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_TYPE2_OFFSET).cast())
  }
  #[doc = "source-name: JobType2"]
  pub unsafe fn set_job_type2(
    &mut self,
    value: crate::native::client::ui::arrays::hud_number_array_members::HudJobType
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_TYPE2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: MaxCp"]
  pub const MAX_CP_OFFSET: usize = 28;
  #[doc = "source-name: MaxCp"]
  pub unsafe fn max_cp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_CP_OFFSET).cast())
  }
  #[doc = "source-name: MaxCp"]
  pub unsafe fn set_max_cp(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_CP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: MaxExp"]
  pub const MAX_EXP_OFFSET: usize = 72;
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
impl HudNumberArray {
  #[doc = "source-name: MaxGp"]
  pub const MAX_GP_OFFSET: usize = 36;
  #[doc = "source-name: MaxGp"]
  pub unsafe fn max_gp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_GP_OFFSET).cast())
  }
  #[doc = "source-name: MaxGp"]
  pub unsafe fn set_max_gp(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_GP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: MaxHealth"]
  pub const MAX_HEALTH_OFFSET: usize = 4;
  #[doc = "source-name: MaxHealth"]
  pub unsafe fn max_health(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_HEALTH_OFFSET).cast())
  }
  #[doc = "source-name: MaxHealth"]
  pub unsafe fn set_max_health(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_HEALTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: MaxMana"]
  pub const MAX_MANA_OFFSET: usize = 12;
  #[doc = "source-name: MaxMana"]
  pub unsafe fn max_mana(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_MANA_OFFSET).cast())
  }
  #[doc = "source-name: MaxMana"]
  pub unsafe fn set_max_mana(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_MANA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: MaxMana2"]
  pub const MAX_MANA2_OFFSET: usize = 44;
  #[doc = "source-name: MaxMana2"]
  pub unsafe fn max_mana2(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_MANA2_OFFSET).cast())
  }
  #[doc = "source-name: MaxMana2"]
  pub unsafe fn set_max_mana2(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_MANA2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: MaxTp"]
  pub const MAX_TP_OFFSET: usize = 20;
  #[doc = "source-name: MaxTp"]
  pub unsafe fn max_tp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_TP_OFFSET).cast())
  }
  #[doc = "source-name: MaxTp"]
  pub unsafe fn set_max_tp(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAX_TP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: PlayerEntityId"]
  pub const PLAYER_ENTITY_ID_OFFSET: usize = 60;
  #[doc = "source-name: PlayerEntityId"]
  pub unsafe fn player_entity_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PLAYER_ENTITY_ID_OFFSET).cast())
  }
  #[doc = "source-name: PlayerEntityId"]
  pub unsafe fn set_player_entity_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PLAYER_ENTITY_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: RestedExpGaugeFillPercent"]
  pub const RESTED_EXP_GAUGE_FILL_PERCENT_OFFSET: usize = 80;
  #[doc = "source-name: RestedExpGaugeFillPercent"]
  pub unsafe fn rested_exp_gauge_fill_percent(&self) -> i32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::RESTED_EXP_GAUGE_FILL_PERCENT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: RestedExpGaugeFillPercent"]
  pub unsafe fn set_rested_exp_gauge_fill_percent(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RESTED_EXP_GAUGE_FILL_PERCENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: ShowCombatAreaIndicator"]
  pub const SHOW_COMBAT_AREA_INDICATOR_OFFSET: usize = 88;
  #[doc = "source-name: ShowCombatAreaIndicator"]
  pub unsafe fn show_combat_area_indicator(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SHOW_COMBAT_AREA_INDICATOR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ShowCombatAreaIndicator"]
  pub unsafe fn set_show_combat_area_indicator(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOW_COMBAT_AREA_INDICATOR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: ShowExpBar"]
  pub const SHOW_EXP_BAR_OFFSET: usize = 92;
  #[doc = "source-name: ShowExpBar"]
  pub unsafe fn show_exp_bar(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHOW_EXP_BAR_OFFSET).cast())
  }
  #[doc = "source-name: ShowExpBar"]
  pub unsafe fn set_show_exp_bar(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHOW_EXP_BAR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: ShowRestedAreaIndicator"]
  pub const SHOW_RESTED_AREA_INDICATOR_OFFSET: usize = 84;
  #[doc = "source-name: ShowRestedAreaIndicator"]
  pub unsafe fn show_rested_area_indicator(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SHOW_RESTED_AREA_INDICATOR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ShowRestedAreaIndicator"]
  pub unsafe fn set_show_rested_area_indicator(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOW_RESTED_AREA_INDICATOR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: StatusElementLayout"]
  pub const STATUS_ELEMENT_LAYOUT_OFFSET: usize = 124;
  #[doc = "source-name: StatusElementLayout"]
  pub unsafe fn status_element_layout(
    &self
  ) -> crate::native::client::ui::arrays::hud_number_array_members::HudStatusElementLayout {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATUS_ELEMENT_LAYOUT_OFFSET).cast())
  }
  #[doc = "source-name: StatusElementLayout"]
  pub unsafe fn set_status_element_layout(
    &mut self,
    value: crate::native::client::ui::arrays::hud_number_array_members::HudStatusElementLayout
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::STATUS_ELEMENT_LAYOUT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: TotalRestedExp"]
  pub const TOTAL_RESTED_EXP_OFFSET: usize = 76;
  #[doc = "source-name: TotalRestedExp"]
  pub unsafe fn total_rested_exp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOTAL_RESTED_EXP_OFFSET).cast())
  }
  #[doc = "source-name: TotalRestedExp"]
  pub unsafe fn set_total_rested_exp(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TOTAL_RESTED_EXP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: Unk12"]
  pub const UNK12_OFFSET: usize = 48;
  #[doc = "source-name: Unk12"]
  pub unsafe fn unk12(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK12_OFFSET).cast())
  }
  #[doc = "source-name: Unk12"]
  pub unsafe fn set_unk12(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK12_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: Unk13"]
  pub const UNK13_OFFSET: usize = 52;
  #[doc = "source-name: Unk13"]
  pub unsafe fn unk13(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK13_OFFSET).cast())
  }
  #[doc = "source-name: Unk13"]
  pub unsafe fn set_unk13(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK13_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: Unk14"]
  pub const UNK14_OFFSET: usize = 56;
  #[doc = "source-name: Unk14"]
  pub unsafe fn unk14(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK14_OFFSET).cast())
  }
  #[doc = "source-name: Unk14"]
  pub unsafe fn set_unk14(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK14_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: _comboStatusIndexes"]
  pub const _COMBO_STATUS_INDEXES_OFFSET: usize = 368;
  #[doc = "source-name: _comboStatusIndexes"]
  pub unsafe fn _combo_status_indexes(&self) -> [i32; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_COMBO_STATUS_INDEXES_OFFSET).cast())
  }
  #[doc = "source-name: _comboStatusIndexes"]
  pub unsafe fn set__combo_status_indexes(&mut self, value: [i32; 8]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_COMBO_STATUS_INDEXES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: _data"]
  pub const _DATA_OFFSET: usize = 0;
  #[doc = "source-name: _data"]
  pub unsafe fn _data(&self) -> [i32; 163] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _data"]
  pub unsafe fn set__data(&mut self, value: [i32; 163]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: _negativeStatusIndexes"]
  pub const _NEGATIVE_STATUS_INDEXES_OFFSET: usize = 208;
  #[doc = "source-name: _negativeStatusIndexes"]
  pub unsafe fn _negative_status_indexes(&self) -> [i32; 20] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_NEGATIVE_STATUS_INDEXES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _negativeStatusIndexes"]
  pub unsafe fn set__negative_status_indexes(&mut self, value: [i32; 20]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_NEGATIVE_STATUS_INDEXES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: _otherStatusIndexes"]
  pub const _OTHER_STATUS_INDEXES_OFFSET: usize = 288;
  #[doc = "source-name: _otherStatusIndexes"]
  pub unsafe fn _other_status_indexes(&self) -> [i32; 20] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_OTHER_STATUS_INDEXES_OFFSET).cast())
  }
  #[doc = "source-name: _otherStatusIndexes"]
  pub unsafe fn set__other_status_indexes(&mut self, value: [i32; 20]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_OTHER_STATUS_INDEXES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: _positiveStatusIndexes"]
  pub const _POSITIVE_STATUS_INDEXES_OFFSET: usize = 128;
  #[doc = "source-name: _positiveStatusIndexes"]
  pub unsafe fn _positive_status_indexes(&self) -> [i32; 20] {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_POSITIVE_STATUS_INDEXES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _positiveStatusIndexes"]
  pub unsafe fn set__positive_status_indexes(&mut self, value: [i32; 20]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_POSITIVE_STATUS_INDEXES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: _statusDispellables"]
  pub const _STATUS_DISPELLABLES_OFFSET: usize = 520;
  #[doc = "source-name: _statusDispellables"]
  pub unsafe fn _status_dispellables(&self) -> [u8; 30] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_STATUS_DISPELLABLES_OFFSET).cast())
  }
  #[doc = "source-name: _statusDispellables"]
  pub unsafe fn set__status_dispellables(&mut self, value: [u8; 30]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_STATUS_DISPELLABLES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HudNumberArray {
  #[doc = "source-name: _statusIconIds"]
  pub const _STATUS_ICON_IDS_OFFSET: usize = 400;
  #[doc = "source-name: _statusIconIds"]
  pub unsafe fn _status_icon_ids(&self) -> [u32; 30] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_STATUS_ICON_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _statusIconIds"]
  pub unsafe fn set__status_icon_ids(&mut self, value: [u32; 30]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_STATUS_ICON_IDS_OFFSET).cast(),
      value
    );
  }
}
