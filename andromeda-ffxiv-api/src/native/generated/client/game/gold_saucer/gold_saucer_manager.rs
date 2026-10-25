// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GoldSaucerFlag(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerFlag {
  #[doc = "source-name: ChocoboRaceAllOpen"]
  pub const CHOCOBO_RACE_ALL_OPEN: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerFlag {
  #[doc = "source-name: ChocoboRaceTutorialClear"]
  pub const CHOCOBO_RACE_TUTORIAL_CLEAR: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerFlag {
  #[doc = "source-name: Unk0"]
  pub const UNK0: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerFlag {
  #[doc = "source-name: Unk2"]
  pub const UNK2: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerFlag {
  #[doc = "source-name: Unk3"]
  pub const UNK3: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerFlag {
  #[doc = "source-name: Unk4"]
  pub const UNK4: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerFlag {
  #[doc = "source-name: Unk6"]
  pub const UNK6: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerFlag {
  #[doc = "source-name: Unk7"]
  pub const UNK7: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GoldSaucerFlag {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GoldSaucerManager {
  pub __pad_0: [u8; 40],
  #[doc = "source-name: CurrentGFateDirector"]
  pub current_g_fate_director: *mut crate::native::client::game::gold_saucer::GFateDirector,
  pub __pad_1: [u8; 32],
  #[doc = "source-name: WeeklyLotOffsetTime"]
  pub weekly_lot_offset_time: u32,
  pub __pad_2: [u8; 4],
  #[doc = "source-name: Flags"]
  pub flags: crate::native::client::game::gold_saucer::GoldSaucerFlag,
  pub __tail: [u8; 15]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::gold_saucer::GoldSaucerManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_0935874952<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_09358749528b>()?;
    __andromeda_prepared.revalidate(context)
  }
}