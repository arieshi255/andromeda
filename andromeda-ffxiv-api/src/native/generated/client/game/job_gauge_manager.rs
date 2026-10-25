// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct JobGaugeManager {
  pub __storage: [u8; 96]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Astrologian"]
  pub const ASTROLOGIAN_OFFSET: usize = 8;
  #[doc = "source-name: Astrologian"]
  pub unsafe fn astrologian(&self) -> crate::native::client::game::gauge::AstrologianGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ASTROLOGIAN_OFFSET).cast())
  }
  #[doc = "source-name: Astrologian"]
  pub unsafe fn set_astrologian(&mut self, value: crate::native::client::game::gauge::AstrologianGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ASTROLOGIAN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Bard"]
  pub const BARD_OFFSET: usize = 8;
  #[doc = "source-name: Bard"]
  pub unsafe fn bard(&self) -> crate::native::client::game::gauge::BardGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BARD_OFFSET).cast())
  }
  #[doc = "source-name: Bard"]
  pub unsafe fn set_bard(&mut self, value: crate::native::client::game::gauge::BardGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BARD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Beastmaster"]
  pub const BEASTMASTER_OFFSET: usize = 8;
  #[doc = "source-name: Beastmaster"]
  pub unsafe fn beastmaster(&self) -> crate::native::client::game::gauge::BeastmasterGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BEASTMASTER_OFFSET).cast())
  }
  #[doc = "source-name: Beastmaster"]
  pub unsafe fn set_beastmaster(&mut self, value: crate::native::client::game::gauge::BeastmasterGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BEASTMASTER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: BlackMage"]
  pub const BLACK_MAGE_OFFSET: usize = 8;
  #[doc = "source-name: BlackMage"]
  pub unsafe fn black_mage(&self) -> crate::native::client::game::gauge::BlackMageGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BLACK_MAGE_OFFSET).cast())
  }
  #[doc = "source-name: BlackMage"]
  pub unsafe fn set_black_mage(&mut self, value: crate::native::client::game::gauge::BlackMageGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BLACK_MAGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: ClassJobId"]
  pub const CLASS_JOB_ID_OFFSET: usize = 88;
  #[doc = "source-name: ClassJobId"]
  pub unsafe fn class_job_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_JOB_ID_OFFSET).cast())
  }
  #[doc = "source-name: ClassJobId"]
  pub unsafe fn set_class_job_id(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CLASS_JOB_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: CurrentGauge"]
  pub const CURRENT_GAUGE_OFFSET: usize = 0;
  #[doc = "source-name: CurrentGauge"]
  pub unsafe fn current_gauge(&self) -> *mut crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentGauge"]
  pub unsafe fn set_current_gauge(&mut self, value: *mut crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_GAUGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Dancer"]
  pub const DANCER_OFFSET: usize = 8;
  #[doc = "source-name: Dancer"]
  pub unsafe fn dancer(&self) -> crate::native::client::game::gauge::DancerGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DANCER_OFFSET).cast())
  }
  #[doc = "source-name: Dancer"]
  pub unsafe fn set_dancer(&mut self, value: crate::native::client::game::gauge::DancerGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DANCER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: DarkKnight"]
  pub const DARK_KNIGHT_OFFSET: usize = 8;
  #[doc = "source-name: DarkKnight"]
  pub unsafe fn dark_knight(&self) -> crate::native::client::game::gauge::DarkKnightGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DARK_KNIGHT_OFFSET).cast())
  }
  #[doc = "source-name: DarkKnight"]
  pub unsafe fn set_dark_knight(&mut self, value: crate::native::client::game::gauge::DarkKnightGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DARK_KNIGHT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Dragoon"]
  pub const DRAGOON_OFFSET: usize = 8;
  #[doc = "source-name: Dragoon"]
  pub unsafe fn dragoon(&self) -> crate::native::client::game::gauge::DragoonGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAGOON_OFFSET).cast())
  }
  #[doc = "source-name: Dragoon"]
  pub unsafe fn set_dragoon(&mut self, value: crate::native::client::game::gauge::DragoonGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAGOON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: EmptyGauge"]
  pub const EMPTY_GAUGE_OFFSET: usize = 8;
  #[doc = "source-name: EmptyGauge"]
  pub unsafe fn empty_gauge(&self) -> crate::native::client::game::gauge::JobGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EMPTY_GAUGE_OFFSET).cast())
  }
  #[doc = "source-name: EmptyGauge"]
  pub unsafe fn set_empty_gauge(&mut self, value: crate::native::client::game::gauge::JobGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EMPTY_GAUGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Gunbreaker"]
  pub const GUNBREAKER_OFFSET: usize = 8;
  #[doc = "source-name: Gunbreaker"]
  pub unsafe fn gunbreaker(&self) -> crate::native::client::game::gauge::GunbreakerGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GUNBREAKER_OFFSET).cast())
  }
  #[doc = "source-name: Gunbreaker"]
  pub unsafe fn set_gunbreaker(&mut self, value: crate::native::client::game::gauge::GunbreakerGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GUNBREAKER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Machinist"]
  pub const MACHINIST_OFFSET: usize = 8;
  #[doc = "source-name: Machinist"]
  pub unsafe fn machinist(&self) -> crate::native::client::game::gauge::MachinistGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MACHINIST_OFFSET).cast())
  }
  #[doc = "source-name: Machinist"]
  pub unsafe fn set_machinist(&mut self, value: crate::native::client::game::gauge::MachinistGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MACHINIST_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Monk"]
  pub const MONK_OFFSET: usize = 8;
  #[doc = "source-name: Monk"]
  pub unsafe fn monk(&self) -> crate::native::client::game::gauge::MonkGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MONK_OFFSET).cast())
  }
  #[doc = "source-name: Monk"]
  pub unsafe fn set_monk(&mut self, value: crate::native::client::game::gauge::MonkGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MONK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Ninja"]
  pub const NINJA_OFFSET: usize = 8;
  #[doc = "source-name: Ninja"]
  pub unsafe fn ninja(&self) -> crate::native::client::game::gauge::NinjaGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NINJA_OFFSET).cast())
  }
  #[doc = "source-name: Ninja"]
  pub unsafe fn set_ninja(&mut self, value: crate::native::client::game::gauge::NinjaGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NINJA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Paladin"]
  pub const PALADIN_OFFSET: usize = 8;
  #[doc = "source-name: Paladin"]
  pub unsafe fn paladin(&self) -> crate::native::client::game::gauge::PaladinGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PALADIN_OFFSET).cast())
  }
  #[doc = "source-name: Paladin"]
  pub unsafe fn set_paladin(&mut self, value: crate::native::client::game::gauge::PaladinGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PALADIN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Pictomancer"]
  pub const PICTOMANCER_OFFSET: usize = 8;
  #[doc = "source-name: Pictomancer"]
  pub unsafe fn pictomancer(&self) -> crate::native::client::game::gauge::PictomancerGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PICTOMANCER_OFFSET).cast())
  }
  #[doc = "source-name: Pictomancer"]
  pub unsafe fn set_pictomancer(&mut self, value: crate::native::client::game::gauge::PictomancerGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::PICTOMANCER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Reaper"]
  pub const REAPER_OFFSET: usize = 8;
  #[doc = "source-name: Reaper"]
  pub unsafe fn reaper(&self) -> crate::native::client::game::gauge::ReaperGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REAPER_OFFSET).cast())
  }
  #[doc = "source-name: Reaper"]
  pub unsafe fn set_reaper(&mut self, value: crate::native::client::game::gauge::ReaperGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::REAPER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: RedMage"]
  pub const RED_MAGE_OFFSET: usize = 8;
  #[doc = "source-name: RedMage"]
  pub unsafe fn red_mage(&self) -> crate::native::client::game::gauge::RedMageGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RED_MAGE_OFFSET).cast())
  }
  #[doc = "source-name: RedMage"]
  pub unsafe fn set_red_mage(&mut self, value: crate::native::client::game::gauge::RedMageGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RED_MAGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Sage"]
  pub const SAGE_OFFSET: usize = 8;
  #[doc = "source-name: Sage"]
  pub unsafe fn sage(&self) -> crate::native::client::game::gauge::SageGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SAGE_OFFSET).cast())
  }
  #[doc = "source-name: Sage"]
  pub unsafe fn set_sage(&mut self, value: crate::native::client::game::gauge::SageGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SAGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Samurai"]
  pub const SAMURAI_OFFSET: usize = 8;
  #[doc = "source-name: Samurai"]
  pub unsafe fn samurai(&self) -> crate::native::client::game::gauge::SamuraiGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SAMURAI_OFFSET).cast())
  }
  #[doc = "source-name: Samurai"]
  pub unsafe fn set_samurai(&mut self, value: crate::native::client::game::gauge::SamuraiGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SAMURAI_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Scholar"]
  pub const SCHOLAR_OFFSET: usize = 8;
  #[doc = "source-name: Scholar"]
  pub unsafe fn scholar(&self) -> crate::native::client::game::gauge::ScholarGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCHOLAR_OFFSET).cast())
  }
  #[doc = "source-name: Scholar"]
  pub unsafe fn set_scholar(&mut self, value: crate::native::client::game::gauge::ScholarGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCHOLAR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Summoner"]
  pub const SUMMONER_OFFSET: usize = 8;
  #[doc = "source-name: Summoner"]
  pub unsafe fn summoner(&self) -> crate::native::client::game::gauge::SummonerGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SUMMONER_OFFSET).cast())
  }
  #[doc = "source-name: Summoner"]
  pub unsafe fn set_summoner(&mut self, value: crate::native::client::game::gauge::SummonerGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SUMMONER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Viper"]
  pub const VIPER_OFFSET: usize = 8;
  #[doc = "source-name: Viper"]
  pub unsafe fn viper(&self) -> crate::native::client::game::gauge::ViperGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIPER_OFFSET).cast())
  }
  #[doc = "source-name: Viper"]
  pub unsafe fn set_viper(&mut self, value: crate::native::client::game::gauge::ViperGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VIPER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: Warrior"]
  pub const WARRIOR_OFFSET: usize = 8;
  #[doc = "source-name: Warrior"]
  pub unsafe fn warrior(&self) -> crate::native::client::game::gauge::WarriorGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WARRIOR_OFFSET).cast())
  }
  #[doc = "source-name: Warrior"]
  pub unsafe fn set_warrior(&mut self, value: crate::native::client::game::gauge::WarriorGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WARRIOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobGaugeManager {
  #[doc = "source-name: WhiteMage"]
  pub const WHITE_MAGE_OFFSET: usize = 8;
  #[doc = "source-name: WhiteMage"]
  pub unsafe fn white_mage(&self) -> crate::native::client::game::gauge::WhiteMageGauge {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WHITE_MAGE_OFFSET).cast())
  }
  #[doc = "source-name: WhiteMage"]
  pub unsafe fn set_white_mage(&mut self, value: crate::native::client::game::gauge::WhiteMageGauge) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WHITE_MAGE_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::JobGaugeManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_0932a31e2d<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_0932a31e2d1c>()?;
    __andromeda_prepared.revalidate(context)
  }
}