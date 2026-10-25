// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Language(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Language {
  #[doc = "source-name: English"]
  pub const ENGLISH: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Language {
  #[doc = "source-name: French"]
  pub const FRENCH: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Language {
  #[doc = "source-name: German"]
  pub const GERMAN: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Language {
  #[doc = "source-name: Japanese"]
  pub const JAPANESE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Language {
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
pub struct QueueFlags(pub u64);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: GreedOnly"]
  pub const GREED_ONLY: Self = Self(2048);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: InProgressParty"]
  pub const IN_PROGRESS_PARTY: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: InitiatedByPartyMember"]
  pub const INITIATED_BY_PARTY_MEMBER: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: IsExplorer"]
  pub const IS_EXPLORER: Self = Self(4294967296);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: IsSynced"]
  pub const IS_SYNCED: Self = Self(2097152);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: LimitedLevelingRoulette"]
  pub const LIMITED_LEVELING_ROULETTE: Self = Self(4194304);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Lootmaster"]
  pub const LOOTMASTER: Self = Self(65536);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: MinIlvl"]
  pub const MIN_ILVL: Self = Self(16384);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: ReqsDisabled"]
  pub const REQS_DISABLED: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: RequestJoinPartyInProgress"]
  pub const REQUEST_JOIN_PARTY_IN_PROGRESS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: SilenceEcho"]
  pub const SILENCE_ECHO: Self = Self(268435456);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk0"]
  pub const UNK0: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk10"]
  pub const UNK10: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk12"]
  pub const UNK12: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk15"]
  pub const UNK15: Self = Self(32768);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk17"]
  pub const UNK17: Self = Self(131072);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk18"]
  pub const UNK18: Self = Self(262144);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk19"]
  pub const UNK19: Self = Self(524288);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk20"]
  pub const UNK20: Self = Self(1048576);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk23"]
  pub const UNK23: Self = Self(8388608);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk24"]
  pub const UNK24: Self = Self(16777216);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk25"]
  pub const UNK25: Self = Self(33554432);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk26"]
  pub const UNK26: Self = Self(67108864);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk27"]
  pub const UNK27: Self = Self(134217728);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk29"]
  pub const UNK29: Self = Self(536870912);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk30"]
  pub const UNK30: Self = Self(1073741824);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk31"]
  pub const UNK31: Self = Self(2147483648);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk4"]
  pub const UNK4: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk5"]
  pub const UNK5: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk6"]
  pub const UNK6: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk8"]
  pub const UNK8: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unk9"]
  pub const UNK9: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  #[doc = "source-name: Unrestricted"]
  pub const UNRESTRICTED: Self = Self(8192);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QueueFlags {
  pub const fn from_raw(value: u64) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u64 {
    self.0
  }
}
