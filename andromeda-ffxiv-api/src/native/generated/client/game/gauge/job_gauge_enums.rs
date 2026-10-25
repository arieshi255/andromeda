// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct AetherFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AetherFlags {
  #[doc = "source-name: Aetherflow"]
  pub const AETHERFLOW: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AetherFlags {
  #[doc = "source-name: Aetherflow1"]
  pub const AETHERFLOW1: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AetherFlags {
  #[doc = "source-name: Aetherflow2"]
  pub const AETHERFLOW2: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AetherFlags {
  #[doc = "source-name: GarudaReady"]
  pub const GARUDA_READY: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AetherFlags {
  #[doc = "source-name: IfritReady"]
  pub const IFRIT_READY: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AetherFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AetherFlags {
  #[doc = "source-name: PhoenixPrimed"]
  pub const PHOENIX_PRIMED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AetherFlags {
  #[doc = "source-name: SolarBahamutFirstPrimed"]
  pub const SOLAR_BAHAMUT_FIRST_PRIMED: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AetherFlags {
  #[doc = "source-name: SolarBahamutSecondPrimed"]
  pub const SOLAR_BAHAMUT_SECOND_PRIMED: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AetherFlags {
  #[doc = "source-name: TitanReady"]
  pub const TITAN_READY: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AetherFlags {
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
pub struct AstrologianCard(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianCard {
  #[doc = "source-name: Arrow"]
  pub const ARROW: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianCard {
  #[doc = "source-name: Balance"]
  pub const BALANCE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianCard {
  #[doc = "source-name: Bole"]
  pub const BOLE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianCard {
  #[doc = "source-name: Ewer"]
  pub const EWER: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianCard {
  #[doc = "source-name: Lady"]
  pub const LADY: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianCard {
  #[doc = "source-name: Lord"]
  pub const LORD: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianCard {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianCard {
  #[doc = "source-name: Spear"]
  pub const SPEAR: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianCard {
  #[doc = "source-name: Spire"]
  pub const SPIRE: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianCard {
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
pub struct AstrologianDraw(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianDraw {
  #[doc = "source-name: Astral"]
  pub const ASTRAL: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianDraw {
  #[doc = "source-name: Umbral"]
  pub const UMBRAL: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AstrologianDraw {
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
pub struct BeastChakraType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastChakraType {
  #[doc = "source-name: Coeurl"]
  pub const COEURL: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastChakraType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastChakraType {
  #[doc = "source-name: OpoOpo"]
  pub const OPO_OPO: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastChakraType {
  #[doc = "source-name: Raptor"]
  pub const RAPTOR: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastChakraType {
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
pub struct BeastmasterAffinity(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterAffinity {
  #[doc = "source-name: Durant"]
  pub const DURANT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterAffinity {
  #[doc = "source-name: Eldritch"]
  pub const ELDRITCH: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterAffinity {
  #[doc = "source-name: Moonstalker"]
  pub const MOONSTALKER: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterAffinity {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterAffinity {
  #[doc = "source-name: Rampant"]
  pub const RAMPANT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterAffinity {
  #[doc = "source-name: Sunstrider"]
  pub const SUNSTRIDER: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterAffinity {
  #[doc = "source-name: Volant"]
  pub const VOLANT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BeastmasterAffinity {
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
pub struct CanvasFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CanvasFlags {
  #[doc = "source-name: Claw"]
  pub const CLAW: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CanvasFlags {
  #[doc = "source-name: Landscape"]
  pub const LANDSCAPE: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CanvasFlags {
  #[doc = "source-name: Maw"]
  pub const MAW: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CanvasFlags {
  #[doc = "source-name: Pom"]
  pub const POM: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CanvasFlags {
  #[doc = "source-name: Weapon"]
  pub const WEAPON: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CanvasFlags {
  #[doc = "source-name: Wing"]
  pub const WING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CanvasFlags {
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
pub struct CreatureFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CreatureFlags {
  #[doc = "source-name: Claw"]
  pub const CLAW: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CreatureFlags {
  #[doc = "source-name: MadeenPortrait"]
  pub const MADEEN_PORTRAIT: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CreatureFlags {
  #[doc = "source-name: MooglePortait"]
  pub const MOOGLE_PORTAIT: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CreatureFlags {
  #[doc = "source-name: Pom"]
  pub const POM: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CreatureFlags {
  #[doc = "source-name: Wings"]
  pub const WINGS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CreatureFlags {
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
pub struct DanceStep(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DanceStep {
  #[doc = "source-name: Emboite"]
  pub const EMBOITE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DanceStep {
  #[doc = "source-name: Entrechat"]
  pub const ENTRECHAT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DanceStep {
  #[doc = "source-name: Finish"]
  pub const FINISH: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DanceStep {
  #[doc = "source-name: Jete"]
  pub const JETE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DanceStep {
  #[doc = "source-name: Pirouette"]
  pub const PIROUETTE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DanceStep {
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
pub struct DreadCombo(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DreadCombo {
  #[doc = "source-name: Dreadwinder"]
  pub const DREADWINDER: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DreadCombo {
  #[doc = "source-name: HuntersCoil"]
  pub const HUNTERS_COIL: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DreadCombo {
  #[doc = "source-name: HuntersDen"]
  pub const HUNTERS_DEN: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DreadCombo {
  #[doc = "source-name: PitOfDread"]
  pub const PIT_OF_DREAD: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DreadCombo {
  #[doc = "source-name: SwiftskinsCoil"]
  pub const SWIFTSKINS_COIL: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DreadCombo {
  #[doc = "source-name: SwiftskinsDen"]
  pub const SWIFTSKINS_DEN: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DreadCombo {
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
pub struct EnochianFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnochianFlags {
  #[doc = "source-name: Enochian"]
  pub const ENOCHIAN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnochianFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnochianFlags {
  #[doc = "source-name: Paradox"]
  pub const PARADOX: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EnochianFlags {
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
pub struct KaeshiAction(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KaeshiAction {
  #[doc = "source-name: Goken"]
  pub const GOKEN: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KaeshiAction {
  #[doc = "source-name: Higanbana"]
  pub const HIGANBANA: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KaeshiAction {
  #[doc = "source-name: Namikiri"]
  pub const NAMIKIRI: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KaeshiAction {
  #[doc = "source-name: Setsugekka"]
  pub const SETSUGEKKA: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl KaeshiAction {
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
pub struct NadiFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NadiFlags {
  #[doc = "source-name: Lunar"]
  pub const LUNAR: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NadiFlags {
  #[doc = "source-name: Solar"]
  pub const SOLAR: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NadiFlags {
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
pub struct SenFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SenFlags {
  #[doc = "source-name: Getsu"]
  pub const GETSU: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SenFlags {
  #[doc = "source-name: Ka"]
  pub const KA: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SenFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SenFlags {
  #[doc = "source-name: Setsu"]
  pub const SETSU: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SenFlags {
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
pub struct SerpentCombo(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SerpentCombo {
  #[doc = "source-name: DeathRattle"]
  pub const DEATH_RATTLE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SerpentCombo {
  #[doc = "source-name: FirstLegacy"]
  pub const FIRST_LEGACY: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SerpentCombo {
  #[doc = "source-name: FourthLegacy"]
  pub const FOURTH_LEGACY: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SerpentCombo {
  #[doc = "source-name: LastLash"]
  pub const LAST_LASH: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SerpentCombo {
  #[doc = "source-name: SecondLegacy"]
  pub const SECOND_LEGACY: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SerpentCombo {
  #[doc = "source-name: ThirdLegacy"]
  pub const THIRD_LEGACY: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SerpentCombo {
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
pub struct SongFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SongFlags {
  #[doc = "source-name: ArmysPaeon"]
  pub const ARMYS_PAEON: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SongFlags {
  #[doc = "source-name: ArmysPaeonCoda"]
  pub const ARMYS_PAEON_CODA: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SongFlags {
  #[doc = "source-name: ArmysPaeonLastPlayed"]
  pub const ARMYS_PAEON_LAST_PLAYED: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SongFlags {
  #[doc = "source-name: MagesBallad"]
  pub const MAGES_BALLAD: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SongFlags {
  #[doc = "source-name: MagesBalladCoda"]
  pub const MAGES_BALLAD_CODA: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SongFlags {
  #[doc = "source-name: MagesBalladLastPlayed"]
  pub const MAGES_BALLAD_LAST_PLAYED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SongFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SongFlags {
  #[doc = "source-name: WanderersMinuet"]
  pub const WANDERERS_MINUET: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SongFlags {
  #[doc = "source-name: WanderersMinuetCoda"]
  pub const WANDERERS_MINUET_CODA: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SongFlags {
  #[doc = "source-name: WanderersMinuetLastPlayed"]
  pub const WANDERERS_MINUET_LAST_PLAYED: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SongFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
