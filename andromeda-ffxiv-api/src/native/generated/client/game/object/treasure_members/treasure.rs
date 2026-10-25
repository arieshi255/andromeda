// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TreasureFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureFlags {
  #[doc = "source-name: FadedOut"]
  pub const FADED_OUT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureFlags {
  #[doc = "source-name: Opened"]
  pub const OPENED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureFlags {
  #[doc = "source-name: Unk4"]
  pub const UNK4: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureFlags {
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
pub struct TreasureKind(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureKind {
  #[doc = "source-name: DungeonRaid"]
  pub const DUNGEON_RAID: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureKind {
  #[doc = "source-name: Levequest"]
  pub const LEVEQUEST: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureKind {
  #[doc = "source-name: PersonalLoot"]
  pub const PERSONAL_LOOT: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureKind {
  #[doc = "source-name: TreasureHunt"]
  pub const TREASURE_HUNT: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureKind {
  #[doc = "source-name: Unk3"]
  pub const UNK3: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureKind {
  #[doc = "source-name: Unknown"]
  pub const UNKNOWN: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureKind {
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
pub struct TreasureState(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureState {
  #[doc = "source-name: FadedOut"]
  pub const FADED_OUT: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureState {
  #[doc = "source-name: FadingOut"]
  pub const FADING_OUT: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureState {
  #[doc = "source-name: Opened"]
  pub const OPENED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureState {
  #[doc = "source-name: Opening"]
  pub const OPENING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureState {
  #[doc = "source-name: Unk3"]
  pub const UNK3: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureState {
  #[doc = "source-name: Unopened"]
  pub const UNOPENED: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TreasureState {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
