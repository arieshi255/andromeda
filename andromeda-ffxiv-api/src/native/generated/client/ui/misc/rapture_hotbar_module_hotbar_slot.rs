// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct HotbarSlotApparentActionMode(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HotbarSlotApparentActionMode {
  #[doc = "source-name: AdjustedAction"]
  pub const ADJUSTED_ACTION: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HotbarSlotApparentActionMode {
  #[doc = "source-name: BgcArmyAction"]
  pub const BGC_ARMY_ACTION: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HotbarSlotApparentActionMode {
  #[doc = "source-name: GeneralActionAdjusted"]
  pub const GENERAL_ACTION_ADJUSTED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HotbarSlotApparentActionMode {
  #[doc = "source-name: GeneralActionDutyOrPhantom"]
  pub const GENERAL_ACTION_DUTY_OR_PHANTOM: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HotbarSlotApparentActionMode {
  #[doc = "source-name: GeneralActionPhantom"]
  pub const GENERAL_ACTION_PHANTOM: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HotbarSlotApparentActionMode {
  #[doc = "source-name: LostFindsItem"]
  pub const LOST_FINDS_ITEM: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HotbarSlotApparentActionMode {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(255);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HotbarSlotApparentActionMode {
  #[doc = "source-name: PvPCombo"]
  pub const PV_P_COMBO: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HotbarSlotApparentActionMode {
  #[doc = "source-name: SkipActionResolution"]
  pub const SKIP_ACTION_RESOLUTION: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HotbarSlotApparentActionMode {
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
pub struct SlotCostType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotCostType {
  #[doc = "source-name: Ceruleum"]
  pub const CERULEUM: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotCostType {
  #[doc = "source-name: Crafting"]
  pub const CRAFTING: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotCostType {
  #[doc = "source-name: Default"]
  pub const DEFAULT: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotCostType {
  #[doc = "source-name: Gathering"]
  pub const GATHERING: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotCostType {
  #[doc = "source-name: Health"]
  pub const HEALTH: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotCostType {
  #[doc = "source-name: JobGauge"]
  pub const JOB_GAUGE: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotCostType {
  #[doc = "source-name: Magic"]
  pub const MAGIC: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotCostType {
  #[doc = "source-name: Tactical"]
  pub const TACTICAL: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotCostType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
