// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SageGauge {
  #[doc = "source-name: Eukrasia"]
  pub const EUKRASIA_OFFSET: usize = 12;
  #[doc = "source-name: Eukrasia"]
  pub unsafe fn eukrasia(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EUKRASIA_OFFSET).cast())
  }
  #[doc = "source-name: Eukrasia"]
  pub unsafe fn set_eukrasia(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EUKRASIA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SageGauge {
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
impl SageGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::sage_gauge_members::SageGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::sage_gauge_members::SageGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SageGauge {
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
pub struct SamuraiGauge {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SamuraiGauge {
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
impl SamuraiGauge {
  #[doc = "source-name: Kaeshi"]
  pub const KAESHI_OFFSET: usize = 10;
  #[doc = "source-name: Kaeshi"]
  pub unsafe fn kaeshi(&self) -> crate::native::client::game::gauge::KaeshiAction {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::KAESHI_OFFSET).cast())
  }
  #[doc = "source-name: Kaeshi"]
  pub unsafe fn set_kaeshi(&mut self, value: crate::native::client::game::gauge::KaeshiAction) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::KAESHI_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SamuraiGauge {
  #[doc = "source-name: Kenki"]
  pub const KENKI_OFFSET: usize = 11;
  #[doc = "source-name: Kenki"]
  pub unsafe fn kenki(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::KENKI_OFFSET).cast())
  }
  #[doc = "source-name: Kenki"]
  pub unsafe fn set_kenki(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::KENKI_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SamuraiGauge {
  #[doc = "source-name: MeditationStacks"]
  pub const MEDITATION_STACKS_OFFSET: usize = 12;
  #[doc = "source-name: MeditationStacks"]
  pub unsafe fn meditation_stacks(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MEDITATION_STACKS_OFFSET).cast())
  }
  #[doc = "source-name: MeditationStacks"]
  pub unsafe fn set_meditation_stacks(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MEDITATION_STACKS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SamuraiGauge {
  #[doc = "source-name: SenFlags"]
  pub const SEN_FLAGS_OFFSET: usize = 13;
  #[doc = "source-name: SenFlags"]
  pub unsafe fn sen_flags(&self) -> crate::native::client::game::gauge::SenFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEN_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: SenFlags"]
  pub unsafe fn set_sen_flags(&mut self, value: crate::native::client::game::gauge::SenFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SEN_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SamuraiGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::samurai_gauge_members::SamuraiGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::samurai_gauge_members::SamuraiGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SamuraiGauge {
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
pub struct ScholarGauge {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScholarGauge {
  #[doc = "source-name: Aetherflow"]
  pub const AETHERFLOW_OFFSET: usize = 8;
  #[doc = "source-name: Aetherflow"]
  pub unsafe fn aetherflow(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AETHERFLOW_OFFSET).cast())
  }
  #[doc = "source-name: Aetherflow"]
  pub unsafe fn set_aetherflow(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::AETHERFLOW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScholarGauge {
  #[doc = "source-name: DismissedFairy"]
  pub const DISMISSED_FAIRY_OFFSET: usize = 12;
  #[doc = "source-name: DismissedFairy"]
  pub unsafe fn dismissed_fairy(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DISMISSED_FAIRY_OFFSET).cast())
  }
  #[doc = "source-name: DismissedFairy"]
  pub unsafe fn set_dismissed_fairy(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DISMISSED_FAIRY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScholarGauge {
  #[doc = "source-name: FairyGauge"]
  pub const FAIRY_GAUGE_OFFSET: usize = 9;
  #[doc = "source-name: FairyGauge"]
  pub unsafe fn fairy_gauge(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FAIRY_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: FairyGauge"]
  pub unsafe fn set_fairy_gauge(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FAIRY_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScholarGauge {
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
impl ScholarGauge {
  #[doc = "source-name: SeraphTimer"]
  pub const SERAPH_TIMER_OFFSET: usize = 10;
  #[doc = "source-name: SeraphTimer"]
  pub unsafe fn seraph_timer(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SERAPH_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: SeraphTimer"]
  pub unsafe fn set_seraph_timer(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SERAPH_TIMER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScholarGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::scholar_gauge_members::ScholarGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::scholar_gauge_members::ScholarGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScholarGauge {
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
pub struct SummonerGauge {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SummonerGauge {
  #[doc = "source-name: AetherFlags"]
  pub const AETHER_FLAGS_OFFSET: usize = 15;
  #[doc = "source-name: AetherFlags"]
  pub unsafe fn aether_flags(&self) -> crate::native::client::game::gauge::AetherFlags {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AETHER_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: AetherFlags"]
  pub unsafe fn set_aether_flags(&mut self, value: crate::native::client::game::gauge::AetherFlags) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::AETHER_FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SummonerGauge {
  #[doc = "source-name: Attunement"]
  pub const ATTUNEMENT_OFFSET: usize = 14;
  #[doc = "source-name: Attunement"]
  pub unsafe fn attunement(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTUNEMENT_OFFSET).cast())
  }
  #[doc = "source-name: Attunement"]
  pub unsafe fn set_attunement(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATTUNEMENT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SummonerGauge {
  #[doc = "source-name: AttunementTimer"]
  pub const ATTUNEMENT_TIMER_OFFSET: usize = 10;
  #[doc = "source-name: AttunementTimer"]
  pub unsafe fn attunement_timer(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTUNEMENT_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: AttunementTimer"]
  pub unsafe fn set_attunement_timer(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATTUNEMENT_TIMER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SummonerGauge {
  #[doc = "source-name: BitFieldE"]
  pub const BIT_FIELD_E_OFFSET: usize = 14;
  #[doc = "source-name: BitFieldE"]
  pub unsafe fn bit_field_e(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BIT_FIELD_E_OFFSET).cast())
  }
  #[doc = "source-name: BitFieldE"]
  pub unsafe fn set_bit_field_e(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BIT_FIELD_E_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SummonerGauge {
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
impl SummonerGauge {
  #[doc = "source-name: ReturnSummon"]
  pub const RETURN_SUMMON_OFFSET: usize = 12;
  #[doc = "source-name: ReturnSummon"]
  pub unsafe fn return_summon(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RETURN_SUMMON_OFFSET).cast())
  }
  #[doc = "source-name: ReturnSummon"]
  pub unsafe fn set_return_summon(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RETURN_SUMMON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SummonerGauge {
  #[doc = "source-name: ReturnSummonGlam"]
  pub const RETURN_SUMMON_GLAM_OFFSET: usize = 13;
  #[doc = "source-name: ReturnSummonGlam"]
  pub unsafe fn return_summon_glam(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RETURN_SUMMON_GLAM_OFFSET).cast())
  }
  #[doc = "source-name: ReturnSummonGlam"]
  pub unsafe fn set_return_summon_glam(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RETURN_SUMMON_GLAM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SummonerGauge {
  #[doc = "source-name: SummonTimer"]
  pub const SUMMON_TIMER_OFFSET: usize = 8;
  #[doc = "source-name: SummonTimer"]
  pub unsafe fn summon_timer(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUMMON_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: SummonTimer"]
  pub unsafe fn set_summon_timer(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SUMMON_TIMER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SummonerGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::summoner_gauge_members::SummonerGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::summoner_gauge_members::SummonerGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SummonerGauge {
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
pub struct ViperGauge {
  pub __storage: [u8; 24]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ViperGauge {
  #[doc = "source-name: AnguineTribute"]
  pub const ANGUINE_TRIBUTE_OFFSET: usize = 9;
  #[doc = "source-name: AnguineTribute"]
  pub unsafe fn anguine_tribute(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANGUINE_TRIBUTE_OFFSET).cast())
  }
  #[doc = "source-name: AnguineTribute"]
  pub unsafe fn set_anguine_tribute(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ANGUINE_TRIBUTE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ViperGauge {
  #[doc = "source-name: DreadCombo"]
  pub const DREAD_COMBO_OFFSET: usize = 11;
  #[doc = "source-name: DreadCombo"]
  pub unsafe fn dread_combo(&self) -> crate::native::client::game::gauge::DreadCombo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DREAD_COMBO_OFFSET).cast())
  }
  #[doc = "source-name: DreadCombo"]
  pub unsafe fn set_dread_combo(&mut self, value: crate::native::client::game::gauge::DreadCombo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DREAD_COMBO_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ViperGauge {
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
impl ViperGauge {
  #[doc = "source-name: RattlingCoilStacks"]
  pub const RATTLING_COIL_STACKS_OFFSET: usize = 8;
  #[doc = "source-name: RattlingCoilStacks"]
  pub unsafe fn rattling_coil_stacks(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RATTLING_COIL_STACKS_OFFSET).cast())
  }
  #[doc = "source-name: RattlingCoilStacks"]
  pub unsafe fn set_rattling_coil_stacks(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::RATTLING_COIL_STACKS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ViperGauge {
  #[doc = "source-name: ReawakenedTimer"]
  pub const REAWAKENED_TIMER_OFFSET: usize = 14;
  #[doc = "source-name: ReawakenedTimer"]
  pub unsafe fn reawakened_timer(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REAWAKENED_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: ReawakenedTimer"]
  pub unsafe fn set_reawakened_timer(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REAWAKENED_TIMER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ViperGauge {
  #[doc = "source-name: SerpentComboState"]
  pub const SERPENT_COMBO_STATE_OFFSET: usize = 16;
  #[doc = "source-name: SerpentComboState"]
  pub unsafe fn serpent_combo_state(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SERPENT_COMBO_STATE_OFFSET).cast())
  }
  #[doc = "source-name: SerpentComboState"]
  pub unsafe fn set_serpent_combo_state(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SERPENT_COMBO_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ViperGauge {
  #[doc = "source-name: SerpentOffering"]
  pub const SERPENT_OFFERING_OFFSET: usize = 10;
  #[doc = "source-name: SerpentOffering"]
  pub unsafe fn serpent_offering(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SERPENT_OFFERING_OFFSET).cast())
  }
  #[doc = "source-name: SerpentOffering"]
  pub unsafe fn set_serpent_offering(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SERPENT_OFFERING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ViperGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::viper_gauge_members::ViperGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::viper_gauge_members::ViperGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ViperGauge {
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
pub struct WarriorGauge {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarriorGauge {
  #[doc = "source-name: BeastGauge"]
  pub const BEAST_GAUGE_OFFSET: usize = 8;
  #[doc = "source-name: BeastGauge"]
  pub unsafe fn beast_gauge(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BEAST_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: BeastGauge"]
  pub unsafe fn set_beast_gauge(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BEAST_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarriorGauge {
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
impl WarriorGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::warrior_gauge_members::WarriorGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::warrior_gauge_members::WarriorGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarriorGauge {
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
pub struct WhiteMageGauge {
  pub __storage: [u8; 16]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WhiteMageGauge {
  #[doc = "source-name: BloodLily"]
  pub const BLOOD_LILY_OFFSET: usize = 13;
  #[doc = "source-name: BloodLily"]
  pub unsafe fn blood_lily(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BLOOD_LILY_OFFSET).cast())
  }
  #[doc = "source-name: BloodLily"]
  pub unsafe fn set_blood_lily(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BLOOD_LILY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WhiteMageGauge {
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
impl WhiteMageGauge {
  #[doc = "source-name: Lily"]
  pub const LILY_OFFSET: usize = 12;
  #[doc = "source-name: Lily"]
  pub unsafe fn lily(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LILY_OFFSET).cast())
  }
  #[doc = "source-name: Lily"]
  pub unsafe fn set_lily(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LILY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WhiteMageGauge {
  #[doc = "source-name: LilyTimer"]
  pub const LILY_TIMER_OFFSET: usize = 10;
  #[doc = "source-name: LilyTimer"]
  pub unsafe fn lily_timer(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LILY_TIMER_OFFSET).cast())
  }
  #[doc = "source-name: LilyTimer"]
  pub unsafe fn set_lily_timer(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LILY_TIMER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WhiteMageGauge {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gauge::white_mage_gauge_members::WhiteMageGaugeVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gauge::white_mage_gauge_members::WhiteMageGaugeVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WhiteMageGauge {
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
impl crate::native::client::game::gauge::JobGauge {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_8fac6c78e6<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::client::game::gauge::JobGauge, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8fac6c78e6cb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8
      ) -> *mut crate::native::client::game::gauge::JobGauge =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}