// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BasicSettings(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BasicSettings {
  #[doc = "source-name: Applications"]
  pub const APPLICATIONS: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BasicSettings {
  #[doc = "source-name: CompanyBoard"]
  pub const COMPANY_BOARD: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BasicSettings {
  #[doc = "source-name: CompanyCredists"]
  pub const COMPANY_CREDISTS: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BasicSettings {
  #[doc = "source-name: CompanyProfile"]
  pub const COMPANY_PROFILE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BasicSettings {
  #[doc = "source-name: CrestDetails"]
  pub const CREST_DETAILS: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BasicSettings {
  #[doc = "source-name: DiscardingActions"]
  pub const DISCARDING_ACTIONS: Self = Self(16384);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BasicSettings {
  #[doc = "source-name: ExecutingActions"]
  pub const EXECUTING_ACTIONS: Self = Self(8192);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BasicSettings {
  #[doc = "source-name: Invitations"]
  pub const INVITATIONS: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BasicSettings {
  #[doc = "source-name: MemberDismissal"]
  pub const MEMBER_DISMISSAL: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BasicSettings {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BasicSettings {
  #[doc = "source-name: PromotionDemotion"]
  pub const PROMOTION_DEMOTION: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BasicSettings {
  #[doc = "source-name: RankSettings"]
  pub const RANK_SETTINGS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BasicSettings {
  #[doc = "source-name: ShortMessage"]
  pub const SHORT_MESSAGE: Self = Self(2048);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BasicSettings {
  #[doc = "source-name: Unk10"]
  pub const UNK10: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BasicSettings {
  #[doc = "source-name: Unk4"]
  pub const UNK4: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BasicSettings {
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
pub struct ChestAccess(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChestAccess {
  #[doc = "source-name: DepositOnly"]
  pub const DEPOSIT_ONLY: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChestAccess {
  #[doc = "source-name: FullAccess"]
  pub const FULL_ACCESS: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChestAccess {
  #[doc = "source-name: NoAccess"]
  pub const NO_ACCESS: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChestAccess {
  #[doc = "source-name: ViewOnly"]
  pub const VIEW_ONLY: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ChestAccess {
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
pub struct HousingAccess(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: ChocoboStabling"]
  pub const CHOCOBO_STABLING: Self = Self(32768);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: CropDisposal"]
  pub const CROP_DISPOSAL: Self = Self(16384);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: EstateHallAccess"]
  pub const ESTATE_HALL_ACCESS: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: EstateRenameing"]
  pub const ESTATE_RENAMEING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: FurnishingPlacement"]
  pub const FURNISHING_PLACEMENT: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: FurnishingPlacementREmoval"]
  pub const FURNISHING_PLACEMENT_R_EMOVAL: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: GreetingCustomization"]
  pub const GREETING_CUSTOMIZATION: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: GuestAccess"]
  pub const GUEST_ACCESS: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: HallConsructionRemoval"]
  pub const HALL_CONSRUCTION_REMOVAL: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: HallRemodeling"]
  pub const HALL_REMODELING: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: Harvesting"]
  pub const HARVESTING: Self = Self(8192);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: MessageBook"]
  pub const MESSAGE_BOOK: Self = Self(2048);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: NoFurnishingPriv"]
  pub const NO_FURNISHING_PRIV: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: OrchestrionOperation"]
  pub const ORCHESTRION_OPERATION: Self = Self(131072);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: PaintFixturesFurnishings"]
  pub const PAINT_FIXTURES_FURNISHINGS: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: Planting"]
  pub const PLANTING: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: PurchaseRelinquishLAnd"]
  pub const PURCHASE_RELINQUISH_L_AND: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  #[doc = "source-name: TrainingChocobo"]
  pub const TRAINING_CHOCOBO: Self = Self(65536);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl HousingAccess {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WorkshopAccess(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopAccess {
  #[doc = "source-name: ColorCustomization"]
  pub const COLOR_CUSTOMIZATION: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopAccess {
  #[doc = "source-name: CosntructionRemoval"]
  pub const COSNTRUCTION_REMOVAL: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopAccess {
  #[doc = "source-name: Outfitting"]
  pub const OUTFITTING: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopAccess {
  #[doc = "source-name: ProjCommenceDisc"]
  pub const PROJ_COMMENCE_DISC: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopAccess {
  #[doc = "source-name: ProjMatDelivery"]
  pub const PROJ_MAT_DELIVERY: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopAccess {
  #[doc = "source-name: ProjectItemCollection"]
  pub const PROJECT_ITEM_COLLECTION: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopAccess {
  #[doc = "source-name: ProjectProgression"]
  pub const PROJECT_PROGRESSION: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopAccess {
  #[doc = "source-name: PrototypeCreation"]
  pub const PROTOTYPE_CREATION: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopAccess {
  #[doc = "source-name: RegistrationDismantling"]
  pub const REGISTRATION_DISMANTLING: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopAccess {
  #[doc = "source-name: Renaming"]
  pub const RENAMING: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopAccess {
  #[doc = "source-name: Unk"]
  pub const UNK: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopAccess {
  #[doc = "source-name: VoyageDeploymentRecall"]
  pub const VOYAGE_DEPLOYMENT_RECALL: Self = Self(2048);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopAccess {
  #[doc = "source-name: VoyageFinalization"]
  pub const VOYAGE_FINALIZATION: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WorkshopAccess {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}
