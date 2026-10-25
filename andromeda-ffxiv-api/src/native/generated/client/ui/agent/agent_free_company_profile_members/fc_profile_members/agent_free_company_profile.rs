// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ActiveType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActiveType {
  #[doc = "source-name: Always"]
  pub const ALWAYS: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActiveType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActiveType {
  #[doc = "source-name: Weekdays"]
  pub const WEEKDAYS: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActiveType {
  #[doc = "source-name: Weekends"]
  pub const WEEKENDS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ActiveType {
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
pub struct FocusType(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FocusType {
  #[doc = "source-name: Casual"]
  pub const CASUAL: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FocusType {
  #[doc = "source-name: Dungeons"]
  pub const DUNGEONS: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FocusType {
  #[doc = "source-name: GuildHeist"]
  pub const GUILD_HEIST: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FocusType {
  #[doc = "source-name: Hardcore"]
  pub const HARDCORE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FocusType {
  #[doc = "source-name: Leveling"]
  pub const LEVELING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FocusType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FocusType {
  #[doc = "source-name: PvP"]
  pub const PV_P: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FocusType {
  #[doc = "source-name: Raids"]
  pub const RAIDS: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FocusType {
  #[doc = "source-name: RolePlaying"]
  pub const ROLE_PLAYING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FocusType {
  #[doc = "source-name: Trials"]
  pub const TRIALS: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FocusType {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RecruitmentType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecruitmentType {
  #[doc = "source-name: Closed"]
  pub const CLOSED: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecruitmentType {
  #[doc = "source-name: Open"]
  pub const OPEN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RecruitmentType {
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
pub struct SeekingType(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SeekingType {
  #[doc = "source-name: Crafter"]
  pub const CRAFTER: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SeekingType {
  #[doc = "source-name: Dps"]
  pub const DPS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SeekingType {
  #[doc = "source-name: Gatherer"]
  pub const GATHERER: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SeekingType {
  #[doc = "source-name: Healer"]
  pub const HEALER: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SeekingType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SeekingType {
  #[doc = "source-name: Tank"]
  pub const TANK: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SeekingType {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}
