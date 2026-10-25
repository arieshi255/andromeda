// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CastTimeProc(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  #[doc = "source-name: Abridged"]
  pub const ABRIDGED: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  #[doc = "source-name: Acceleration"]
  pub const ACCELERATION: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  #[doc = "source-name: DemiBahamut"]
  pub const DEMI_BAHAMUT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  #[doc = "source-name: DemiPhoenix"]
  pub const DEMI_PHOENIX: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  #[doc = "source-name: DivineMight"]
  pub const DIVINE_MIGHT: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  #[doc = "source-name: Dualcast"]
  pub const DUALCAST: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  #[doc = "source-name: EnhancedHarpe"]
  pub const ENHANCED_HARPE: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  #[doc = "source-name: Firestarter"]
  pub const FIRESTARTER: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  #[doc = "source-name: Lightspeed"]
  pub const LIGHTSPEED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  #[doc = "source-name: MotifOutOfCombat"]
  pub const MOTIF_OUT_OF_COMBAT: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  #[doc = "source-name: RainbowBright"]
  pub const RAINBOW_BRIGHT: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  #[doc = "source-name: Requiescat"]
  pub const REQUIESCAT: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  #[doc = "source-name: SoulsowOutOfCombat"]
  pub const SOULSOW_OUT_OF_COMBAT: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  #[doc = "source-name: Swiftcast"]
  pub const SWIFTCAST: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  #[doc = "source-name: Triplecast"]
  pub const TRIPLECAST: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CastTimeProc {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TargetCategory(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetCategory {
  #[doc = "source-name: Alliance"]
  pub const ALLIANCE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetCategory {
  #[doc = "source-name: Enemy"]
  pub const ENEMY: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetCategory {
  #[doc = "source-name: Friendly"]
  pub const FRIENDLY: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetCategory {
  #[doc = "source-name: OwnPet"]
  pub const OWN_PET: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetCategory {
  #[doc = "source-name: Party"]
  pub const PARTY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetCategory {
  #[doc = "source-name: PartyPet"]
  pub const PARTY_PET: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetCategory {
  #[doc = "source-name: Self"]
  pub const SELF_: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetCategory {
  #[doc = "source-name: UnkPVP"]
  pub const UNK_PVP: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TargetCategory {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct UseActionMode(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UseActionMode {
  #[doc = "source-name: Combo"]
  pub const COMBO: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UseActionMode {
  #[doc = "source-name: Macro"]
  pub const MACRO: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UseActionMode {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UseActionMode {
  #[doc = "source-name: Queue"]
  pub const QUEUE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UseActionMode {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
