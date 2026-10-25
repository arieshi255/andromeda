// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Language(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Language {
  #[doc = "source-name: De"]
  pub const DE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Language {
  #[doc = "source-name: En"]
  pub const EN: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Language {
  #[doc = "source-name: Fr"]
  pub const FR: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Language {
  #[doc = "source-name: Jp"]
  pub const JP: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Language {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(255);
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
pub struct LanguageMask(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LanguageMask {
  #[doc = "source-name: De"]
  pub const DE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LanguageMask {
  #[doc = "source-name: En"]
  pub const EN: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LanguageMask {
  #[doc = "source-name: Fr"]
  pub const FR: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LanguageMask {
  #[doc = "source-name: Jp"]
  pub const JP: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LanguageMask {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LanguageMask {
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
pub struct OnlineStatus(pub u64);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: AllianceLeader"]
  pub const ALLIANCE_LEADER: Self = Self(8589934592);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: AlliancePartyLeader"]
  pub const ALLIANCE_PARTY_LEADER: Self = Self(17179869184);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: AlliancePartyMember"]
  pub const ALLIANCE_PARTY_MEMBER: Self = Self(34359738368);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: AnotherWorld"]
  pub const ANOTHER_WORLD: Self = Self(1099511627776);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: AwayFromKeyboard"]
  pub const AWAY_FROM_KEYBOARD: Self = Self(131072);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: BattleMentor"]
  pub const BATTLE_MENTOR: Self = Self(2048);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: Busy"]
  pub const BUSY: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: CameraMode"]
  pub const CAMERA_MODE: Self = Self(262144);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: Disconnected"]
  pub const DISCONNECTED: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: EventParticipant"]
  pub const EVENT_PARTICIPANT: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: FreeCompany"]
  pub const FREE_COMPANY: Self = Self(35184372088832);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: GameMaster"]
  pub const GAME_MASTER: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: GameMasterBlue"]
  pub const GAME_MASTER_BLUE: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: GameQA"]
  pub const GAME_QA: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: GrandCompany"]
  pub const GRAND_COMPANY: Self = Self(70368744177664);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: InDuty"]
  pub const IN_DUTY: Self = Self(8796093022208);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: LookingForParty"]
  pub const LOOKING_FOR_PARTY: Self = Self(8388608);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: LookingForRepairs"]
  pub const LOOKING_FOR_REPAIRS: Self = Self(524288);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: LookingToMeldMateria"]
  pub const LOOKING_TO_MELD_MATERIA: Self = Self(2097152);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: LookingToRepair"]
  pub const LOOKING_TO_REPAIR: Self = Self(1048576);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: Mentor"]
  pub const MENTOR: Self = Self(134217728);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: NewAdventurer"]
  pub const NEW_ADVENTURER: Self = Self(4294967296);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: NotFound"]
  pub const NOT_FOUND: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: Offline"]
  pub const OFFLINE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: OfflineExd"]
  pub const OFFLINE_EXD: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: Online"]
  pub const ONLINE: Self = Self(140737488355328);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: PartyLeader"]
  pub const PARTY_LEADER: Self = Self(68719476736);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: PartyLeaderCrossWorld"]
  pub const PARTY_LEADER_CROSS_WORLD: Self = Self(274877906944);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: PartyMember"]
  pub const PARTY_MEMBER: Self = Self(137438953472);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: PartyMemberCrossWorld"]
  pub const PARTY_MEMBER_CROSS_WORLD: Self = Self(549755813888);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: PlayingTripleTriad"]
  pub const PLAYING_TRIPLE_TRIAD: Self = Self(16384);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: PvEMentor"]
  pub const PV_E_MENTOR: Self = Self(268435456);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: PvP"]
  pub const PV_P: Self = Self(8192);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: PvPMentor"]
  pub const PV_P_MENTOR: Self = Self(1073741824);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: RecruitingPartyMembers"]
  pub const RECRUITING_PARTY_MEMBERS: Self = Self(67108864);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: Returner"]
  pub const RETURNER: Self = Self(2147483648);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: RolePlaying"]
  pub const ROLE_PLAYING: Self = Self(4194304);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: SharingDuty"]
  pub const SHARING_DUTY: Self = Self(2199023255552);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: SimilarDuty"]
  pub const SIMILAR_DUTY: Self = Self(4398046511104);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: SwordForHire"]
  pub const SWORD_FOR_HIRE: Self = Self(16777216);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: TradeMentor"]
  pub const TRADE_MENTOR: Self = Self(536870912);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: TrialAdventurer"]
  pub const TRIAL_ADVENTURER: Self = Self(17592186044416);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: UsingAChocoboPorter"]
  pub const USING_A_CHOCOBO_PORTER: Self = Self(65536);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: ViewingCutscene"]
  pub const VIEWING_CUTSCENE: Self = Self(32768);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: WaitingForDutyFinder"]
  pub const WAITING_FOR_DUTY_FINDER: Self = Self(33554432);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: WaitingForFreeCompanyApproval"]
  pub const WAITING_FOR_FREE_COMPANY_APPROVAL: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: WaitingForFriendListApproval"]
  pub const WAITING_FOR_FRIEND_LIST_APPROVAL: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  #[doc = "source-name: WaitingForLinkshellApproval"]
  pub const WAITING_FOR_LINKSHELL_APPROVAL: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl OnlineStatus {
  pub const fn from_raw(value: u64) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u64 {
    self.0
  }
}
