// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CopyFlags(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CopyFlags {
  #[doc = "source-name: ClassJob"]
  pub const CLASS_JOB: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CopyFlags {
  #[doc = "source-name: Companion"]
  pub const COMPANION: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CopyFlags {
  #[doc = "source-name: LastAnimation"]
  pub const LAST_ANIMATION: Self = Self(32768);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CopyFlags {
  #[doc = "source-name: Mode"]
  pub const MODE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CopyFlags {
  #[doc = "source-name: Mount"]
  pub const MOUNT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CopyFlags {
  #[doc = "source-name: Name"]
  pub const NAME: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CopyFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CopyFlags {
  #[doc = "source-name: Ornament"]
  pub const ORNAMENT: Self = Self(4194304);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CopyFlags {
  #[doc = "source-name: Position"]
  pub const POSITION: Self = Self(65536);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CopyFlags {
  #[doc = "source-name: Target"]
  pub const TARGET: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CopyFlags {
  #[doc = "source-name: UseSecondaryCharaId"]
  pub const USE_SECONDARY_CHARA_ID: Self = Self(2097152);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CopyFlags {
  #[doc = "source-name: WeaponHiding"]
  pub const WEAPON_HIDING: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CopyFlags {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}
