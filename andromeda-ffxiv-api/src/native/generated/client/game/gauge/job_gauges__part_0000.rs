// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AstrologianGauge {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianGauge {
  #[doc = "source-name: Cards"]
  pub const CARDS_OFFSET: usize = 8;
  #[doc = "source-name: Cards"]
  pub unsafe fn cards(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CARDS_OFFSET).cast())
  }
  #[doc = "source-name: Cards"]
  pub unsafe fn set_cards(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CARDS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianGauge {
  #[doc = "source-name: CardsBacking"]
  pub const CARDS_BACKING_OFFSET: usize = 8;
  #[doc = "source-name: CardsBacking"]
  pub unsafe fn cards_backing(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CARDS_BACKING_OFFSET).cast())
  }
  #[doc = "source-name: CardsBacking"]
  pub unsafe fn set_cards_backing(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CARDS_BACKING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianGauge {
  #[doc = "source-name: CurrentDraw"]
  pub const CURRENT_DRAW_OFFSET: usize = 10;
  #[doc = "source-name: CurrentDraw"]
  pub unsafe fn current_draw(&self) -> crate::native::client::game::gauge::AstrologianDraw {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_DRAW_OFFSET).cast())
  }
  #[doc = "source-name: CurrentDraw"]
  pub unsafe fn set_current_draw(&mut self, value: crate::native::client::game::gauge::AstrologianDraw) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CURRENT_DRAW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianGauge {
  #[doc = "source-name: JobGauge"]
  pub const JOB_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge"]
  pub unsafe fn job_gauge(&self) -> crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: JobGauge"]
  pub unsafe fn set_job_gauge(&mut self, value: crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::astrologian_gauge_members::AstrologianGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::astrologian_gauge_members::AstrologianGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianGauge {
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub const BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub unsafe fn base_job_gauge_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BardGauge {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BardGauge {
  #[doc = "source-name: JobGauge"]
  pub const JOB_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge"]
  pub unsafe fn job_gauge(&self) -> crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: JobGauge"]
  pub unsafe fn set_job_gauge(&mut self, value: crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BardGauge {
  #[doc = "source-name: RadiantFinaleCoda"]
  pub const RADIANT_FINALE_CODA_OFFSET: usize = 14;
  #[doc = "source-name: RadiantFinaleCoda"]
  pub unsafe fn radiant_finale_coda(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RADIANT_FINALE_CODA_OFFSET).cast())
  }
  #[doc = "source-name: RadiantFinaleCoda"]
  pub unsafe fn set_radiant_finale_coda(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RADIANT_FINALE_CODA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BardGauge {
  #[doc = "source-name: Repertoire"]
  pub const REPERTOIRE_OFFSET: usize = 12;
  #[doc = "source-name: Repertoire"]
  pub unsafe fn repertoire(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REPERTOIRE_OFFSET).cast())
  }
  #[doc = "source-name: Repertoire"]
  pub unsafe fn set_repertoire(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::REPERTOIRE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BardGauge {
  #[doc = "source-name: SongFlags"]
  pub const SONG_FLAGS_OFFSET: usize = 15;
  #[doc = "source-name: SongFlags"]
  pub unsafe fn song_flags(&self) -> crate::native::client::game::gauge::SongFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SONG_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: SongFlags"]
  pub unsafe fn set_song_flags(&mut self, value: crate::native::client::game::gauge::SongFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SONG_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BardGauge {
  #[doc = "source-name: SongTimer"]
  pub const SONG_TIMER_OFFSET: usize = 8;
  #[doc = "source-name: SongTimer"]
  pub unsafe fn song_timer(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SONG_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: SongTimer"]
  pub unsafe fn set_song_timer(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SONG_TIMER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BardGauge {
  #[doc = "source-name: SoulVoice"]
  pub const SOUL_VOICE_OFFSET: usize = 13;
  #[doc = "source-name: SoulVoice"]
  pub unsafe fn soul_voice(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOUL_VOICE_OFFSET).cast())
  }
  #[doc = "source-name: SoulVoice"]
  pub unsafe fn set_soul_voice(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SOUL_VOICE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BardGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::bard_gauge_members::BardGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::bard_gauge_members::BardGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BardGauge {
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub const BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub unsafe fn base_job_gauge_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BeastmasterGauge {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterGauge {
  #[doc = "source-name: ActiveBattlehorn"]
  pub const ACTIVE_BATTLEHORN_OFFSET: usize = 11;
  #[doc = "source-name: ActiveBattlehorn"]
  pub unsafe fn active_battlehorn(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACTIVE_BATTLEHORN_OFFSET).cast())
  }
  #[doc = "source-name: ActiveBattlehorn"]
  pub unsafe fn set_active_battlehorn(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACTIVE_BATTLEHORN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterGauge {
  #[doc = "source-name: ChainCount"]
  pub const CHAIN_COUNT_OFFSET: usize = 14;
  #[doc = "source-name: ChainCount"]
  pub unsafe fn chain_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHAIN_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ChainCount"]
  pub unsafe fn set_chain_count(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHAIN_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterGauge {
  #[doc = "source-name: CurrentAffinity"]
  pub const CURRENT_AFFINITY_OFFSET: usize = 13;
  #[doc = "source-name: CurrentAffinity"]
  pub unsafe fn current_affinity(&self) -> crate::native::client::game::gauge::BeastmasterAffinity {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_AFFINITY_OFFSET).cast())
  }
  #[doc = "source-name: CurrentAffinity"]
  pub unsafe fn set_current_affinity(&mut self, value: crate::native::client::game::gauge::BeastmasterAffinity) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_AFFINITY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterGauge {
  #[doc = "source-name: InstinctState"]
  pub const INSTINCT_STATE_OFFSET: usize = 16;
  #[doc = "source-name: InstinctState"]
  pub unsafe fn instinct_state(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INSTINCT_STATE_OFFSET).cast())
  }
  #[doc = "source-name: InstinctState"]
  pub unsafe fn set_instinct_state(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INSTINCT_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterGauge {
  #[doc = "source-name: InstinctualComboState"]
  pub const INSTINCTUAL_COMBO_STATE_OFFSET: usize = 12;
  #[doc = "source-name: InstinctualComboState"]
  pub unsafe fn instinctual_combo_state(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INSTINCTUAL_COMBO_STATE_OFFSET).cast())
  }
  #[doc = "source-name: InstinctualComboState"]
  pub unsafe fn set_instinctual_combo_state(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INSTINCTUAL_COMBO_STATE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterGauge {
  #[doc = "source-name: JobGauge"]
  pub const JOB_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge"]
  pub unsafe fn job_gauge(&self) -> crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: JobGauge"]
  pub unsafe fn set_job_gauge(&mut self, value: crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterGauge {
  #[doc = "source-name: KinshipState"]
  pub const KINSHIP_STATE_OFFSET: usize = 15;
  #[doc = "source-name: KinshipState"]
  pub unsafe fn kinship_state(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::KINSHIP_STATE_OFFSET).cast())
  }
  #[doc = "source-name: KinshipState"]
  pub unsafe fn set_kinship_state(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::KINSHIP_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterGauge {
  #[doc = "source-name: PetTPAtLastUse"]
  pub const PET_TP_AT_LAST_USE_OFFSET: usize = 10;
  #[doc = "source-name: PetTPAtLastUse"]
  pub unsafe fn pet_tp_at_last_use(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PET_TP_AT_LAST_USE_OFFSET).cast())
  }
  #[doc = "source-name: PetTPAtLastUse"]
  pub unsafe fn set_pet_tp_at_last_use(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PET_TP_AT_LAST_USE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterGauge {
  #[doc = "source-name: PetTPGauge"]
  pub const PET_TP_GAUGE_OFFSET: usize = 9;
  #[doc = "source-name: PetTPGauge"]
  pub unsafe fn pet_tp_gauge(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PET_TP_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: PetTPGauge"]
  pub unsafe fn set_pet_tp_gauge(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PET_TP_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterGauge {
  #[doc = "source-name: TPGauge"]
  pub const TP_GAUGE_OFFSET: usize = 8;
  #[doc = "source-name: TPGauge"]
  pub unsafe fn tp_gauge(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TP_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: TPGauge"]
  pub unsafe fn set_tp_gauge(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TP_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::beastmaster_gauge_members::BeastmasterGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::beastmaster_gauge_members::BeastmasterGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterGauge {
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub const BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub unsafe fn base_job_gauge_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BlackMageGauge {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlackMageGauge {
  #[doc = "source-name: BitFieldD"]
  pub const BIT_FIELD_D_OFFSET: usize = 13;
  #[doc = "source-name: BitFieldD"]
  pub unsafe fn bit_field_d(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BIT_FIELD_D_OFFSET).cast())
  }
  #[doc = "source-name: BitFieldD"]
  pub unsafe fn set_bit_field_d(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BIT_FIELD_D_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlackMageGauge {
  #[doc = "source-name: ElementStance"]
  pub const ELEMENT_STANCE_OFFSET: usize = 10;
  #[doc = "source-name: ElementStance"]
  pub unsafe fn element_stance(&self) -> i8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ELEMENT_STANCE_OFFSET).cast())
  }
  #[doc = "source-name: ElementStance"]
  pub unsafe fn set_element_stance(&mut self, value: i8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ELEMENT_STANCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlackMageGauge {
  #[doc = "source-name: EnochianFlags"]
  pub const ENOCHIAN_FLAGS_OFFSET: usize = 13;
  #[doc = "source-name: EnochianFlags"]
  pub unsafe fn enochian_flags(&self) -> crate::native::client::game::gauge::EnochianFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENOCHIAN_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: EnochianFlags"]
  pub unsafe fn set_enochian_flags(&mut self, value: crate::native::client::game::gauge::EnochianFlags) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ENOCHIAN_FLAGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlackMageGauge {
  #[doc = "source-name: EnochianTimer"]
  pub const ENOCHIAN_TIMER_OFFSET: usize = 8;
  #[doc = "source-name: EnochianTimer"]
  pub unsafe fn enochian_timer(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENOCHIAN_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: EnochianTimer"]
  pub unsafe fn set_enochian_timer(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ENOCHIAN_TIMER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlackMageGauge {
  #[doc = "source-name: JobGauge"]
  pub const JOB_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge"]
  pub unsafe fn job_gauge(&self) -> crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: JobGauge"]
  pub unsafe fn set_job_gauge(&mut self, value: crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlackMageGauge {
  #[doc = "source-name: PolyglotStacks"]
  pub const POLYGLOT_STACKS_OFFSET: usize = 12;
  #[doc = "source-name: PolyglotStacks"]
  pub unsafe fn polyglot_stacks(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POLYGLOT_STACKS_OFFSET).cast())
  }
  #[doc = "source-name: PolyglotStacks"]
  pub unsafe fn set_polyglot_stacks(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::POLYGLOT_STACKS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlackMageGauge {
  #[doc = "source-name: UmbralHearts"]
  pub const UMBRAL_HEARTS_OFFSET: usize = 11;
  #[doc = "source-name: UmbralHearts"]
  pub unsafe fn umbral_hearts(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UMBRAL_HEARTS_OFFSET).cast())
  }
  #[doc = "source-name: UmbralHearts"]
  pub unsafe fn set_umbral_hearts(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UMBRAL_HEARTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlackMageGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::black_mage_gauge_members::BlackMageGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::black_mage_gauge_members::BlackMageGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BlackMageGauge {
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub const BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub unsafe fn base_job_gauge_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DancerGauge {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DancerGauge {
  #[doc = "source-name: Esprit"]
  pub const ESPRIT_OFFSET: usize = 9;
  #[doc = "source-name: Esprit"]
  pub unsafe fn esprit(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ESPRIT_OFFSET).cast())
  }
  #[doc = "source-name: Esprit"]
  pub unsafe fn set_esprit(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ESPRIT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DancerGauge {
  #[doc = "source-name: Feathers"]
  pub const FEATHERS_OFFSET: usize = 8;
  #[doc = "source-name: Feathers"]
  pub unsafe fn feathers(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FEATHERS_OFFSET).cast())
  }
  #[doc = "source-name: Feathers"]
  pub unsafe fn set_feathers(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FEATHERS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DancerGauge {
  #[doc = "source-name: JobGauge"]
  pub const JOB_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge"]
  pub unsafe fn job_gauge(&self) -> crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: JobGauge"]
  pub unsafe fn set_job_gauge(&mut self, value: crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DancerGauge {
  #[doc = "source-name: StepIndex"]
  pub const STEP_INDEX_OFFSET: usize = 14;
  #[doc = "source-name: StepIndex"]
  pub unsafe fn step_index(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STEP_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: StepIndex"]
  pub unsafe fn set_step_index(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STEP_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DancerGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::dancer_gauge_members::DancerGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::dancer_gauge_members::DancerGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DancerGauge {
  #[doc = "source-name: _danceSteps"]
  pub const _DANCE_STEPS_OFFSET: usize = 10;
  #[doc = "source-name: _danceSteps"]
  pub unsafe fn _dance_steps(&self) -> [u8; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_DANCE_STEPS_OFFSET).cast())
  }
  #[doc = "source-name: _danceSteps"]
  pub unsafe fn set__dance_steps(&mut self, value: [u8; 4]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_DANCE_STEPS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DancerGauge {
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub const BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub unsafe fn base_job_gauge_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DarkKnightGauge {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DarkKnightGauge {
  #[doc = "source-name: Blood"]
  pub const BLOOD_OFFSET: usize = 8;
  #[doc = "source-name: Blood"]
  pub unsafe fn blood(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BLOOD_OFFSET).cast())
  }
  #[doc = "source-name: Blood"]
  pub unsafe fn set_blood(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BLOOD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DarkKnightGauge {
  #[doc = "source-name: DarkArtsState"]
  pub const DARK_ARTS_STATE_OFFSET: usize = 9;
  #[doc = "source-name: DarkArtsState"]
  pub unsafe fn dark_arts_state(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DARK_ARTS_STATE_OFFSET).cast())
  }
  #[doc = "source-name: DarkArtsState"]
  pub unsafe fn set_dark_arts_state(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DARK_ARTS_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DarkKnightGauge {
  #[doc = "source-name: DarksideTimer"]
  pub const DARKSIDE_TIMER_OFFSET: usize = 10;
  #[doc = "source-name: DarksideTimer"]
  pub unsafe fn darkside_timer(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DARKSIDE_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: DarksideTimer"]
  pub unsafe fn set_darkside_timer(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DARKSIDE_TIMER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DarkKnightGauge {
  #[doc = "source-name: DeliriumStep"]
  pub const DELIRIUM_STEP_OFFSET: usize = 16;
  #[doc = "source-name: DeliriumStep"]
  pub unsafe fn delirium_step(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DELIRIUM_STEP_OFFSET).cast())
  }
  #[doc = "source-name: DeliriumStep"]
  pub unsafe fn set_delirium_step(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DELIRIUM_STEP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DarkKnightGauge {
  #[doc = "source-name: JobGauge"]
  pub const JOB_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge"]
  pub unsafe fn job_gauge(&self) -> crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: JobGauge"]
  pub unsafe fn set_job_gauge(&mut self, value: crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DarkKnightGauge {
  #[doc = "source-name: ShadowTimer"]
  pub const SHADOW_TIMER_OFFSET: usize = 12;
  #[doc = "source-name: ShadowTimer"]
  pub unsafe fn shadow_timer(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHADOW_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: ShadowTimer"]
  pub unsafe fn set_shadow_timer(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHADOW_TIMER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DarkKnightGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::dark_knight_gauge_members::DarkKnightGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::dark_knight_gauge_members::DarkKnightGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DarkKnightGauge {
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub const BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub unsafe fn base_job_gauge_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DragoonGauge {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragoonGauge {
  #[doc = "source-name: EyeCount"]
  pub const EYE_COUNT_OFFSET: usize = 11;
  #[doc = "source-name: EyeCount"]
  pub unsafe fn eye_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EYE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: EyeCount"]
  pub unsafe fn set_eye_count(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EYE_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragoonGauge {
  #[doc = "source-name: FirstmindsFocusCount"]
  pub const FIRSTMINDS_FOCUS_COUNT_OFFSET: usize = 12;
  #[doc = "source-name: FirstmindsFocusCount"]
  pub unsafe fn firstminds_focus_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FIRSTMINDS_FOCUS_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: FirstmindsFocusCount"]
  pub unsafe fn set_firstminds_focus_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::FIRSTMINDS_FOCUS_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragoonGauge {
  #[doc = "source-name: JobGauge"]
  pub const JOB_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge"]
  pub unsafe fn job_gauge(&self) -> crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: JobGauge"]
  pub unsafe fn set_job_gauge(&mut self, value: crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragoonGauge {
  #[doc = "source-name: LotdState"]
  pub const LOTD_STATE_OFFSET: usize = 10;
  #[doc = "source-name: LotdState"]
  pub unsafe fn lotd_state(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOTD_STATE_OFFSET).cast())
  }
  #[doc = "source-name: LotdState"]
  pub unsafe fn set_lotd_state(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOTD_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragoonGauge {
  #[doc = "source-name: LotdTimer"]
  pub const LOTD_TIMER_OFFSET: usize = 8;
  #[doc = "source-name: LotdTimer"]
  pub unsafe fn lotd_timer(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOTD_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: LotdTimer"]
  pub unsafe fn set_lotd_timer(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOTD_TIMER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragoonGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::dragoon_gauge_members::DragoonGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::dragoon_gauge_members::DragoonGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DragoonGauge {
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub const BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub unsafe fn base_job_gauge_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GunbreakerGauge {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GunbreakerGauge {
  #[doc = "source-name: Ammo"]
  pub const AMMO_OFFSET: usize = 8;
  #[doc = "source-name: Ammo"]
  pub unsafe fn ammo(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AMMO_OFFSET).cast())
  }
  #[doc = "source-name: Ammo"]
  pub unsafe fn set_ammo(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::AMMO_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GunbreakerGauge {
  #[doc = "source-name: AmmoComboStep"]
  pub const AMMO_COMBO_STEP_OFFSET: usize = 12;
  #[doc = "source-name: AmmoComboStep"]
  pub unsafe fn ammo_combo_step(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AMMO_COMBO_STEP_OFFSET).cast())
  }
  #[doc = "source-name: AmmoComboStep"]
  pub unsafe fn set_ammo_combo_step(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AMMO_COMBO_STEP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GunbreakerGauge {
  #[doc = "source-name: JobGauge"]
  pub const JOB_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge"]
  pub unsafe fn job_gauge(&self) -> crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: JobGauge"]
  pub unsafe fn set_job_gauge(&mut self, value: crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GunbreakerGauge {
  #[doc = "source-name: MaxTimerDuration"]
  pub const MAX_TIMER_DURATION_OFFSET: usize = 10;
  #[doc = "source-name: MaxTimerDuration"]
  pub unsafe fn max_timer_duration(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_TIMER_DURATION_OFFSET).cast())
  }
  #[doc = "source-name: MaxTimerDuration"]
  pub unsafe fn set_max_timer_duration(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAX_TIMER_DURATION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GunbreakerGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::gunbreaker_gauge_members::GunbreakerGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::gunbreaker_gauge_members::GunbreakerGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GunbreakerGauge {
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub const BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub unsafe fn base_job_gauge_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct JobGauge {
  #[doc = "source-name: VirtualTable"]
  pub virtual_table: *mut crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MachinistGauge {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MachinistGauge {
  #[doc = "source-name: Battery"]
  pub const BATTERY_OFFSET: usize = 13;
  #[doc = "source-name: Battery"]
  pub unsafe fn battery(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BATTERY_OFFSET).cast())
  }
  #[doc = "source-name: Battery"]
  pub unsafe fn set_battery(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BATTERY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MachinistGauge {
  #[doc = "source-name: Heat"]
  pub const HEAT_OFFSET: usize = 12;
  #[doc = "source-name: Heat"]
  pub unsafe fn heat(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HEAT_OFFSET).cast())
  }
  #[doc = "source-name: Heat"]
  pub unsafe fn set_heat(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HEAT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MachinistGauge {
  #[doc = "source-name: JobGauge"]
  pub const JOB_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge"]
  pub unsafe fn job_gauge(&self) -> crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: JobGauge"]
  pub unsafe fn set_job_gauge(&mut self, value: crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MachinistGauge {
  #[doc = "source-name: LastSummonBatteryPower"]
  pub const LAST_SUMMON_BATTERY_POWER_OFFSET: usize = 14;
  #[doc = "source-name: LastSummonBatteryPower"]
  pub unsafe fn last_summon_battery_power(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LAST_SUMMON_BATTERY_POWER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LastSummonBatteryPower"]
  pub unsafe fn set_last_summon_battery_power(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LAST_SUMMON_BATTERY_POWER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MachinistGauge {
  #[doc = "source-name: OverheatTimeRemaining"]
  pub const OVERHEAT_TIME_REMAINING_OFFSET: usize = 8;
  #[doc = "source-name: OverheatTimeRemaining"]
  pub unsafe fn overheat_time_remaining(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OVERHEAT_TIME_REMAINING_OFFSET).cast())
  }
  #[doc = "source-name: OverheatTimeRemaining"]
  pub unsafe fn set_overheat_time_remaining(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::OVERHEAT_TIME_REMAINING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MachinistGauge {
  #[doc = "source-name: SummonTimeRemaining"]
  pub const SUMMON_TIME_REMAINING_OFFSET: usize = 10;
  #[doc = "source-name: SummonTimeRemaining"]
  pub unsafe fn summon_time_remaining(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUMMON_TIME_REMAINING_OFFSET).cast())
  }
  #[doc = "source-name: SummonTimeRemaining"]
  pub unsafe fn set_summon_time_remaining(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SUMMON_TIME_REMAINING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MachinistGauge {
  #[doc = "source-name: TimerActive"]
  pub const TIMER_ACTIVE_OFFSET: usize = 15;
  #[doc = "source-name: TimerActive"]
  pub unsafe fn timer_active(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIMER_ACTIVE_OFFSET).cast())
  }
  #[doc = "source-name: TimerActive"]
  pub unsafe fn set_timer_active(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TIMER_ACTIVE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MachinistGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::machinist_gauge_members::MachinistGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::machinist_gauge_members::MachinistGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MachinistGauge {
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub const BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub unsafe fn base_job_gauge_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MonkGauge {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MonkGauge {
  #[doc = "source-name: BeastChakra1"]
  pub const BEAST_CHAKRA1_OFFSET: usize = 9;
  #[doc = "source-name: BeastChakra1"]
  pub unsafe fn beast_chakra1(&self) -> crate::native::client::game::gauge::BeastChakraType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BEAST_CHAKRA1_OFFSET).cast())
  }
  #[doc = "source-name: BeastChakra1"]
  pub unsafe fn set_beast_chakra1(&mut self, value: crate::native::client::game::gauge::BeastChakraType) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BEAST_CHAKRA1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MonkGauge {
  #[doc = "source-name: BeastChakra2"]
  pub const BEAST_CHAKRA2_OFFSET: usize = 10;
  #[doc = "source-name: BeastChakra2"]
  pub unsafe fn beast_chakra2(&self) -> crate::native::client::game::gauge::BeastChakraType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BEAST_CHAKRA2_OFFSET).cast())
  }
  #[doc = "source-name: BeastChakra2"]
  pub unsafe fn set_beast_chakra2(&mut self, value: crate::native::client::game::gauge::BeastChakraType) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BEAST_CHAKRA2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MonkGauge {
  #[doc = "source-name: BeastChakra3"]
  pub const BEAST_CHAKRA3_OFFSET: usize = 11;
  #[doc = "source-name: BeastChakra3"]
  pub unsafe fn beast_chakra3(&self) -> crate::native::client::game::gauge::BeastChakraType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BEAST_CHAKRA3_OFFSET).cast())
  }
  #[doc = "source-name: BeastChakra3"]
  pub unsafe fn set_beast_chakra3(&mut self, value: crate::native::client::game::gauge::BeastChakraType) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BEAST_CHAKRA3_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MonkGauge {
  #[doc = "source-name: BeastChakraStacks"]
  pub const BEAST_CHAKRA_STACKS_OFFSET: usize = 12;
  #[doc = "source-name: BeastChakraStacks"]
  pub unsafe fn beast_chakra_stacks(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BEAST_CHAKRA_STACKS_OFFSET).cast())
  }
  #[doc = "source-name: BeastChakraStacks"]
  pub unsafe fn set_beast_chakra_stacks(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BEAST_CHAKRA_STACKS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MonkGauge {
  #[doc = "source-name: BlitzTimeRemaining"]
  pub const BLITZ_TIME_REMAINING_OFFSET: usize = 14;
  #[doc = "source-name: BlitzTimeRemaining"]
  pub unsafe fn blitz_time_remaining(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BLITZ_TIME_REMAINING_OFFSET).cast())
  }
  #[doc = "source-name: BlitzTimeRemaining"]
  pub unsafe fn set_blitz_time_remaining(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BLITZ_TIME_REMAINING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MonkGauge {
  #[doc = "source-name: Chakra"]
  pub const CHAKRA_OFFSET: usize = 8;
  #[doc = "source-name: Chakra"]
  pub unsafe fn chakra(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHAKRA_OFFSET).cast())
  }
  #[doc = "source-name: Chakra"]
  pub unsafe fn set_chakra(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHAKRA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MonkGauge {
  #[doc = "source-name: JobGauge"]
  pub const JOB_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge"]
  pub unsafe fn job_gauge(&self) -> crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: JobGauge"]
  pub unsafe fn set_job_gauge(&mut self, value: crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MonkGauge {
  #[doc = "source-name: Nadi"]
  pub const NADI_OFFSET: usize = 13;
  #[doc = "source-name: Nadi"]
  pub unsafe fn nadi(&self) -> crate::native::client::game::gauge::NadiFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NADI_OFFSET).cast())
  }
  #[doc = "source-name: Nadi"]
  pub unsafe fn set_nadi(&mut self, value: crate::native::client::game::gauge::NadiFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NADI_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MonkGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::monk_gauge_members::MonkGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::monk_gauge_members::MonkGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MonkGauge {
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub const BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub unsafe fn base_job_gauge_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct NinjaGauge {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NinjaGauge {
  #[doc = "source-name: JobGauge"]
  pub const JOB_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge"]
  pub unsafe fn job_gauge(&self) -> crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: JobGauge"]
  pub unsafe fn set_job_gauge(&mut self, value: crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NinjaGauge {
  #[doc = "source-name: Kazematoi"]
  pub const KAZEMATOI_OFFSET: usize = 10;
  #[doc = "source-name: Kazematoi"]
  pub unsafe fn kazematoi(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::KAZEMATOI_OFFSET).cast())
  }
  #[doc = "source-name: Kazematoi"]
  pub unsafe fn set_kazematoi(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::KAZEMATOI_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NinjaGauge {
  #[doc = "source-name: Ninki"]
  pub const NINKI_OFFSET: usize = 8;
  #[doc = "source-name: Ninki"]
  pub unsafe fn ninki(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NINKI_OFFSET).cast())
  }
  #[doc = "source-name: Ninki"]
  pub unsafe fn set_ninki(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NINKI_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NinjaGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::ninja_gauge_members::NinjaGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::ninja_gauge_members::NinjaGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NinjaGauge {
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub const BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub unsafe fn base_job_gauge_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PaladinGauge {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PaladinGauge {
  #[doc = "source-name: ConfiteorComboStep"]
  pub const CONFITEOR_COMBO_STEP_OFFSET: usize = 12;
  #[doc = "source-name: ConfiteorComboStep"]
  pub unsafe fn confiteor_combo_step(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONFITEOR_COMBO_STEP_OFFSET).cast())
  }
  #[doc = "source-name: ConfiteorComboStep"]
  pub unsafe fn set_confiteor_combo_step(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONFITEOR_COMBO_STEP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PaladinGauge {
  #[doc = "source-name: ConfiteorComboTimer"]
  pub const CONFITEOR_COMBO_TIMER_OFFSET: usize = 10;
  #[doc = "source-name: ConfiteorComboTimer"]
  pub unsafe fn confiteor_combo_timer(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONFITEOR_COMBO_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: ConfiteorComboTimer"]
  pub unsafe fn set_confiteor_combo_timer(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONFITEOR_COMBO_TIMER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PaladinGauge {
  #[doc = "source-name: JobGauge"]
  pub const JOB_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge"]
  pub unsafe fn job_gauge(&self) -> crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: JobGauge"]
  pub unsafe fn set_job_gauge(&mut self, value: crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PaladinGauge {
  #[doc = "source-name: OathGauge"]
  pub const OATH_GAUGE_OFFSET: usize = 8;
  #[doc = "source-name: OathGauge"]
  pub unsafe fn oath_gauge(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OATH_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: OathGauge"]
  pub unsafe fn set_oath_gauge(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OATH_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PaladinGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::paladin_gauge_members::PaladinGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::paladin_gauge_members::PaladinGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PaladinGauge {
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub const BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub unsafe fn base_job_gauge_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PictomancerGauge {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PictomancerGauge {
  #[doc = "source-name: CanvasFlags"]
  pub const CANVAS_FLAGS_OFFSET: usize = 11;
  #[doc = "source-name: CanvasFlags"]
  pub unsafe fn canvas_flags(&self) -> crate::native::client::game::gauge::CanvasFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CANVAS_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: CanvasFlags"]
  pub unsafe fn set_canvas_flags(&mut self, value: crate::native::client::game::gauge::CanvasFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CANVAS_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PictomancerGauge {
  #[doc = "source-name: CreatureFlags"]
  pub const CREATURE_FLAGS_OFFSET: usize = 12;
  #[doc = "source-name: CreatureFlags"]
  pub unsafe fn creature_flags(&self) -> crate::native::client::game::gauge::CreatureFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CREATURE_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: CreatureFlags"]
  pub unsafe fn set_creature_flags(&mut self, value: crate::native::client::game::gauge::CreatureFlags) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CREATURE_FLAGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PictomancerGauge {
  #[doc = "source-name: JobGauge"]
  pub const JOB_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge"]
  pub unsafe fn job_gauge(&self) -> crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: JobGauge"]
  pub unsafe fn set_job_gauge(&mut self, value: crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PictomancerGauge {
  #[doc = "source-name: Paint"]
  pub const PAINT_OFFSET: usize = 10;
  #[doc = "source-name: Paint"]
  pub unsafe fn paint(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PAINT_OFFSET).cast())
  }
  #[doc = "source-name: Paint"]
  pub unsafe fn set_paint(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PAINT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PictomancerGauge {
  #[doc = "source-name: PalleteGauge"]
  pub const PALLETE_GAUGE_OFFSET: usize = 8;
  #[doc = "source-name: PalleteGauge"]
  pub unsafe fn pallete_gauge(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PALLETE_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: PalleteGauge"]
  pub unsafe fn set_pallete_gauge(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PALLETE_GAUGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PictomancerGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::pictomancer_gauge_members::PictomancerGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::pictomancer_gauge_members::PictomancerGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PictomancerGauge {
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub const BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub unsafe fn base_job_gauge_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ReaperGauge {
  pub __storage: [u8; 48]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ReaperGauge {
  #[doc = "source-name: EnshroudedTimeRemaining"]
  pub const ENSHROUDED_TIME_REMAINING_OFFSET: usize = 10;
  #[doc = "source-name: EnshroudedTimeRemaining"]
  pub unsafe fn enshrouded_time_remaining(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ENSHROUDED_TIME_REMAINING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: EnshroudedTimeRemaining"]
  pub unsafe fn set_enshrouded_time_remaining(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ENSHROUDED_TIME_REMAINING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ReaperGauge {
  #[doc = "source-name: JobGauge"]
  pub const JOB_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge"]
  pub unsafe fn job_gauge(&self) -> crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: JobGauge"]
  pub unsafe fn set_job_gauge(&mut self, value: crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ReaperGauge {
  #[doc = "source-name: LemureShroud"]
  pub const LEMURE_SHROUD_OFFSET: usize = 12;
  #[doc = "source-name: LemureShroud"]
  pub unsafe fn lemure_shroud(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEMURE_SHROUD_OFFSET).cast())
  }
  #[doc = "source-name: LemureShroud"]
  pub unsafe fn set_lemure_shroud(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LEMURE_SHROUD_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ReaperGauge {
  #[doc = "source-name: Shroud"]
  pub const SHROUD_OFFSET: usize = 9;
  #[doc = "source-name: Shroud"]
  pub unsafe fn shroud(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHROUD_OFFSET).cast())
  }
  #[doc = "source-name: Shroud"]
  pub unsafe fn set_shroud(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHROUD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ReaperGauge {
  #[doc = "source-name: Soul"]
  pub const SOUL_OFFSET: usize = 8;
  #[doc = "source-name: Soul"]
  pub unsafe fn soul(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOUL_OFFSET).cast())
  }
  #[doc = "source-name: Soul"]
  pub unsafe fn set_soul(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SOUL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ReaperGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::reaper_gauge_members::ReaperGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::reaper_gauge_members::ReaperGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ReaperGauge {
  #[doc = "source-name: VoidShroud"]
  pub const VOID_SHROUD_OFFSET: usize = 13;
  #[doc = "source-name: VoidShroud"]
  pub unsafe fn void_shroud(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VOID_SHROUD_OFFSET).cast())
  }
  #[doc = "source-name: VoidShroud"]
  pub unsafe fn set_void_shroud(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VOID_SHROUD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ReaperGauge {
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub const BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub unsafe fn base_job_gauge_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RedMageGauge {
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RedMageGauge {
  #[doc = "source-name: BlackMana"]
  pub const BLACK_MANA_OFFSET: usize = 9;
  #[doc = "source-name: BlackMana"]
  pub unsafe fn black_mana(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BLACK_MANA_OFFSET).cast())
  }
  #[doc = "source-name: BlackMana"]
  pub unsafe fn set_black_mana(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BLACK_MANA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RedMageGauge {
  #[doc = "source-name: JobGauge"]
  pub const JOB_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge"]
  pub unsafe fn job_gauge(&self) -> crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: JobGauge"]
  pub unsafe fn set_job_gauge(&mut self, value: crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RedMageGauge {
  #[doc = "source-name: ManaStacks"]
  pub const MANA_STACKS_OFFSET: usize = 10;
  #[doc = "source-name: ManaStacks"]
  pub unsafe fn mana_stacks(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MANA_STACKS_OFFSET).cast())
  }
  #[doc = "source-name: ManaStacks"]
  pub unsafe fn set_mana_stacks(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MANA_STACKS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RedMageGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::red_mage_gauge_members::RedMageGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::red_mage_gauge_members::RedMageGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RedMageGauge {
  #[doc = "source-name: WhiteMana"]
  pub const WHITE_MANA_OFFSET: usize = 8;
  #[doc = "source-name: WhiteMana"]
  pub unsafe fn white_mana(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WHITE_MANA_OFFSET).cast())
  }
  #[doc = "source-name: WhiteMana"]
  pub unsafe fn set_white_mana(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WHITE_MANA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RedMageGauge {
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub const BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: JobGauge.VirtualTable"]
  pub unsafe fn base_job_gauge_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::gauge::job_gauge_members::JobGaugeVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_GAUGE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SageGauge {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SageGauge {
  #[doc = "source-name: Addersgall"]
  pub const ADDERSGALL_OFFSET: usize = 10;
  #[doc = "source-name: Addersgall"]
  pub unsafe fn addersgall(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDERSGALL_OFFSET).cast())
  }
  #[doc = "source-name: Addersgall"]
  pub unsafe fn set_addersgall(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADDERSGALL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SageGauge {
  #[doc = "source-name: AddersgallTimer"]
  pub const ADDERSGALL_TIMER_OFFSET: usize = 8;
  #[doc = "source-name: AddersgallTimer"]
  pub unsafe fn addersgall_timer(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDERSGALL_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: AddersgallTimer"]
  pub unsafe fn set_addersgall_timer(&mut self, value: i16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADDERSGALL_TIMER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SageGauge {
  #[doc = "source-name: Addersting"]
  pub const ADDERSTING_OFFSET: usize = 11;
  #[doc = "source-name: Addersting"]
  pub unsafe fn addersting(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDERSTING_OFFSET).cast())
  }
  #[doc = "source-name: Addersting"]
  pub unsafe fn set_addersting(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADDERSTING_OFFSET).cast(), value);
  }
}
