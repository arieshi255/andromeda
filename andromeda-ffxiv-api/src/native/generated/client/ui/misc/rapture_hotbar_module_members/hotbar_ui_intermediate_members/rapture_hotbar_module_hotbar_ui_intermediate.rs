// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SlotType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: Action"]
  pub const ACTION: Self = Self(48);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: BgcArmyAction"]
  pub const BGC_ARMY_ACTION: Self = Self(72);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: BuddyAction"]
  pub const BUDDY_ACTION: Self = Self(58);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: ChocoboRaceAbility"]
  pub const CHOCOBO_RACE_ABILITY: Self = Self(66);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: ChocoboRaceItem"]
  pub const CHOCOBO_RACE_ITEM: Self = Self(67);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: Companion"]
  pub const COMPANION: Self = Self(60);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: CraftAction"]
  pub const CRAFT_ACTION: Self = Self(56);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: Crystal"]
  pub const CRYSTAL: Self = Self(54);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: Emote"]
  pub const EMOTE: Self = Self(49);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: EventItem"]
  pub const EVENT_ITEM: Self = Self(52);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: ExtraCommand"]
  pub const EXTRA_COMMAND: Self = Self(69);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: FieldMarker"]
  pub const FIELD_MARKER: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: GearSet"]
  pub const GEAR_SET: Self = Self(61);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: GeneralAction"]
  pub const GENERAL_ACTION: Self = Self(57);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: Glasses"]
  pub const GLASSES: Self = Self(78);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: InventoryItem"]
  pub const INVENTORY_ITEM: Self = Self(51);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: Item"]
  pub const ITEM: Self = Self(50);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: KeyItem"]
  pub const KEY_ITEM: Self = Self(53);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: LostFindsItem"]
  pub const LOST_FINDS_ITEM: Self = Self(77);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: Macro"]
  pub const MACRO: Self = Self(47);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: MainCommand"]
  pub const MAIN_COMMAND: Self = Self(59);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: Marker"]
  pub const MARKER: Self = Self(55);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: McGuffin"]
  pub const MC_GUFFIN: Self = Self(75);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: Mount"]
  pub const MOUNT: Self = Self(63);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: Ornament"]
  pub const ORNAMENT: Self = Self(76);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: PerformanceInstrument"]
  pub const PERFORMANCE_INSTRUMENT: Self = Self(74);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: PetAction"]
  pub const PET_ACTION: Self = Self(62);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: PvPCombo"]
  pub const PV_P_COMBO: Self = Self(71);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: PvPQuickChat"]
  pub const PV_P_QUICK_CHAT: Self = Self(70);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: QuickPanel"]
  pub const QUICK_PANEL: Self = Self(79);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: Recipe"]
  pub const RECIPE: Self = Self(65);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: Unknown23"]
  pub const UNKNOWN23: Self = Self(68);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: Unknown28"]
  pub const UNKNOWN28: Self = Self(73);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  #[doc = "source-name: Unknown36"]
  pub const UNKNOWN36: Self = Self(80);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SlotType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
