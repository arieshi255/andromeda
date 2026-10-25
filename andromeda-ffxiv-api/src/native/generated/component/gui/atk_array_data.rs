// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct AtkArrayData {
  pub __pad_0: [u8; 8],
  #[doc = "source-name: Size"]
  pub size: i32,
  #[doc = "source-name: _subscribedAddons"]
  pub _subscribed_addons: [u8; 16],
  #[doc = "source-name: Unk1C"]
  pub unk1c: u8,
  #[doc = "source-name: Unk1D"]
  pub unk1d: u8,
  #[doc = "source-name: SubscribedAddonsCount"]
  pub subscribed_addons_count: u8,
  #[doc = "source-name: UpdateState"]
  pub update_state: u8,
  #[doc = "source-name: RefCount"]
  pub ref_count: i8,
  pub __tail: [u8; 7]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ExtendArrayType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExtendArrayType {
  #[doc = "source-name: AreaMapSubZones"]
  pub const AREA_MAP_SUB_ZONES: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExtendArrayType {
  #[doc = "source-name: NaviMapMapMarkers"]
  pub const NAVI_MAP_MAP_MARKERS: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ExtendArrayType {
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
pub struct NumberArrayType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: ActionBar"]
  pub const ACTION_BAR: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: ActionCrossEditor"]
  pub const ACTION_CROSS_EDITOR: Self = Self(55);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: ActionDetail"]
  pub const ACTION_DETAIL: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: AdventureNoteBook"]
  pub const ADVENTURE_NOTE_BOOK: Self = Self(77);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Alarm"]
  pub const ALARM: Self = Self(134);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: AllianceList"]
  pub const ALLIANCE_LIST: Self = Self(71);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: AreaMap"]
  pub const AREA_MAP: Self = Self(25);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: AreaMap2"]
  pub const AREA_MAP2: Self = Self(57);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: ArmouryBoard"]
  pub const ARMOURY_BOARD: Self = Self(39);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: BagWidget"]
  pub const BAG_WIDGET: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: BattleTalk"]
  pub const BATTLE_TALK: Self = Self(38);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: BeginnerChannelBeginnerList"]
  pub const BEGINNER_CHANNEL_BEGINNER_LIST: Self = Self(84);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: BeginnerChannelMentorList"]
  pub const BEGINNER_CHANNEL_MENTOR_LIST: Self = Self(83);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: BlackList"]
  pub const BLACK_LIST: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Buddy"]
  pub const BUDDY: Self = Self(60);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: CabinetStore"]
  pub const CABINET_STORE: Self = Self(48);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: CabinetWithdraw"]
  pub const CABINET_WITHDRAW: Self = Self(49);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: CastBar"]
  pub const CAST_BAR: Self = Self(23);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: CastBarEnemy"]
  pub const CAST_BAR_ENEMY: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: CharaSelect"]
  pub const CHARA_SELECT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Character"]
  pub const CHARACTER: Self = Self(65);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: ChatLog"]
  pub const CHAT_LOG: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: ChatLog2"]
  pub const CHAT_LOG2: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: ConfigSystem"]
  pub const CONFIG_SYSTEM: Self = Self(54);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: ContentMemberList"]
  pub const CONTENT_MEMBER_LIST: Self = Self(93);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: ContentsFinderConfirm"]
  pub const CONTENTS_FINDER_CONFIRM: Self = Self(58);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: ContentsReplayPlayer"]
  pub const CONTENTS_REPLAY_PLAYER: Self = Self(130);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Credits"]
  pub const CREDITS: Self = Self(73);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: CrossWorldLinkShell"]
  pub const CROSS_WORLD_LINK_SHELL: Self = Self(95);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: CruisingInfo"]
  pub const CRUISING_INFO: Self = Self(145);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Currency"]
  pub const CURRENCY: Self = Self(82);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: DTR"]
  pub const DTR: Self = Self(75);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: DeepDungeonNaviMap"]
  pub const DEEP_DUNGEON_NAVI_MAP: Self = Self(110);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: DeepDungeonStatus"]
  pub const DEEP_DUNGEON_STATUS: Self = Self(111);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Description"]
  pub const DESCRIPTION: Self = Self(133);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Emj"]
  pub const EMJ: Self = Self(141);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: EnemyList"]
  pub const ENEMY_LIST: Self = Self(22);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: EurekaElementalHud"]
  pub const EUREKA_ELEMENTAL_HUD: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: EurekaLogosAetherList"]
  pub const EUREKA_LOGOS_AETHER_LIST: Self = Self(138);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: EurekaLogosShardList"]
  pub const EUREKA_LOGOS_SHARD_LIST: Self = Self(137);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: FGSHud"]
  pub const FGS_HUD: Self = Self(153);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: FGSResult"]
  pub const FGS_RESULT: Self = Self(154);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: FishGuide"]
  pub const FISH_GUIDE: Self = Self(67);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: FishingNote"]
  pub const FISHING_NOTE: Self = Self(66);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: FlyText"]
  pub const FLY_TEXT: Self = Self(31);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: FreeCompanyAction"]
  pub const FREE_COMPANY_ACTION: Self = Self(62);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: FreeCompanyActivity"]
  pub const FREE_COMPANY_ACTIVITY: Self = Self(51);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: FreeCompanyApplication"]
  pub const FREE_COMPANY_APPLICATION: Self = Self(45);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: FreeCompanyChest"]
  pub const FREE_COMPANY_CHEST: Self = Self(59);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: FreeCompanyExchange"]
  pub const FREE_COMPANY_EXCHANGE: Self = Self(52);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: FreeCompanyMember"]
  pub const FREE_COMPANY_MEMBER: Self = Self(40);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: FreeCompanyRights"]
  pub const FREE_COMPANY_RIGHTS: Self = Self(47);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: FreeCompanyStatus"]
  pub const FREE_COMPANY_STATUS: Self = Self(53);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: FreeCompanyTopics"]
  pub const FREE_COMPANY_TOPICS: Self = Self(50);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: FriendList"]
  pub const FRIEND_LIST: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: GSInfoGeneral"]
  pub const GS_INFO_GENERAL: Self = Self(80);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: GatheringNote"]
  pub const GATHERING_NOTE: Self = Self(26);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: GcArmyCapture"]
  pub const GC_ARMY_CAPTURE: Self = Self(115);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: GcArmyExpedition"]
  pub const GC_ARMY_EXPEDITION: Self = Self(113);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: GcArmyTraining"]
  pub const GC_ARMY_TRAINING: Self = Self(114);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: GearSetList"]
  pub const GEAR_SET_LIST: Self = Self(46);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: GearSetView"]
  pub const GEAR_SET_VIEW: Self = Self(68);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: GoldSaucerArcadeMachine"]
  pub const GOLD_SAUCER_ARCADE_MACHINE: Self = Self(104);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Housing"]
  pub const HOUSING: Self = Self(70);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: HousingBlackListSetting"]
  pub const HOUSING_BLACK_LIST_SETTING: Self = Self(42);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: HousingChocoboList"]
  pub const HOUSING_CHOCOBO_LIST: Self = Self(78);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: HousingSignBoard"]
  pub const HOUSING_SIGN_BOARD: Self = Self(69);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: HousingTravellersNote"]
  pub const HOUSING_TRAVELLERS_NOTE: Self = Self(74);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Hud"]
  pub const HUD: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Hud2"]
  pub const HUD2: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Inventory"]
  pub const INVENTORY: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: InventoryBuddy"]
  pub const INVENTORY_BUDDY: Self = Self(94);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: InventoryRetainer"]
  pub const INVENTORY_RETAINER: Self = Self(34);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: ItemDetail"]
  pub const ITEM_DETAIL: Self = Self(30);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: ItemSearch"]
  pub const ITEM_SEARCH: Self = Self(37);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: JobHud"]
  pub const JOB_HUD: Self = Self(87);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Journal"]
  pub const JOURNAL: Self = Self(27);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: LFGRecruiterNameSearch"]
  pub const LFG_RECRUITER_NAME_SEARCH: Self = Self(121);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: LegacyItemStorage"]
  pub const LEGACY_ITEM_STORAGE: Self = Self(44);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Letter"]
  pub const LETTER: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: LimitBreak"]
  pub const LIMIT_BREAK: Self = Self(43);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: LinkShell"]
  pub const LINK_SHELL: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: LookingForGroup"]
  pub const LOOKING_FOR_GROUP: Self = Self(72);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Lovm"]
  pub const LOVM: Self = Self(98);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: LovmActionDetail"]
  pub const LOVM_ACTION_DETAIL: Self = Self(103);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: LovmMiniMap"]
  pub const LOVM_MINI_MAP: Self = Self(102);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: LovmNamePlate"]
  pub const LOVM_NAME_PLATE: Self = Self(101);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: LovmPalette"]
  pub const LOVM_PALETTE: Self = Self(99);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: LovmQueueList"]
  pub const LOVM_QUEUE_LIST: Self = Self(100);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: MJIHousingGoods"]
  pub const MJI_HOUSING_GOODS: Self = Self(152);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: MKDInfo"]
  pub const MKD_INFO: Self = Self(155);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: MKDInfo2"]
  pub const MKD_INFO2: Self = Self(156);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: MKDRelicGrowth2"]
  pub const MKD_RELIC_GROWTH2: Self = Self(160);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: MYCInfo"]
  pub const MYC_INFO: Self = Self(146);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: MYCItemBag"]
  pub const MYC_ITEM_BAG: Self = Self(147);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Merchant"]
  pub const MERCHANT: Self = Self(135);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: MerchantEquipSelect"]
  pub const MERCHANT_EQUIP_SELECT: Self = Self(136);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: MiniTalk"]
  pub const MINI_TALK: Self = Self(35);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: MinionNoteBook"]
  pub const MINION_NOTE_BOOK: Self = Self(96);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: MountNoteBook"]
  pub const MOUNT_NOTE_BOOK: Self = Self(97);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: NamePlate"]
  pub const NAME_PLATE: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: NaviMap"]
  pub const NAVI_MAP: Self = Self(56);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: NeedGreed"]
  pub const NEED_GREED: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Orchestrion"]
  pub const ORCHESTRION: Self = Self(106);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: OrchestrionPlayListSelect"]
  pub const ORCHESTRION_PLAY_LIST_SELECT: Self = Self(107);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PVPSimulationAlliance"]
  pub const PVP_SIMULATION_ALLIANCE: Self = Self(125);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PVPSimulationDisplay"]
  pub const PVP_SIMULATION_DISPLAY: Self = Self(127);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PVPSimulationHeader"]
  pub const PVP_SIMULATION_HEADER: Self = Self(124);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PVPSimulationHeader2"]
  pub const PVP_SIMULATION_HEADER2: Self = Self(126);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PartyList"]
  pub const PARTY_LIST: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PartyMemberList"]
  pub const PARTY_MEMBER_LIST: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Performance"]
  pub const PERFORMANCE: Self = Self(129);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PerformanceGamepadGuide"]
  pub const PERFORMANCE_GAMEPAD_GUIDE: Self = Self(142);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PerformanceMetronome"]
  pub const PERFORMANCE_METRONOME: Self = Self(143);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PerformancePlayGuide"]
  pub const PERFORMANCE_PLAY_GUIDE: Self = Self(144);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: ProgressBar"]
  pub const PROGRESS_BAR: Self = Self(112);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PvPDuelRequest"]
  pub const PV_P_DUEL_REQUEST: Self = Self(86);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PvPFrontline"]
  pub const PV_P_FRONTLINE: Self = Self(120);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PvPMKS"]
  pub const PV_PMKS: Self = Self(117);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PvPMKSNaviMap"]
  pub const PV_PMKS_NAVI_MAP: Self = Self(150);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PvPProfile"]
  pub const PV_P_PROFILE: Self = Self(105);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PvPSpectatorCameraList"]
  pub const PV_P_SPECTATOR_CAMERA_LIST: Self = Self(118);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PvPSpectatorList"]
  pub const PV_P_SPECTATOR_LIST: Self = Self(119);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PvPTeam"]
  pub const PV_P_TEAM: Self = Self(88);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PvPTeamActivity"]
  pub const PV_P_TEAM_ACTIVITY: Self = Self(91);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PvPTeamMember"]
  pub const PV_P_TEAM_MEMBER: Self = Self(89);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: PvPTeamResult"]
  pub const PV_P_TEAM_RESULT: Self = Self(90);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: QuickPanel"]
  pub const QUICK_PANEL: Self = Self(157);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: RaceChocobo"]
  pub const RACE_CHOCOBO: Self = Self(81);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: RecipeNote"]
  pub const RECIPE_NOTE: Self = Self(29);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: RecommendList"]
  pub const RECOMMEND_LIST: Self = Self(63);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: RetainerCharacter"]
  pub const RETAINER_CHARACTER: Self = Self(76);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: RetainerTask"]
  pub const RETAINER_TASK: Self = Self(108);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: RhythmAction"]
  pub const RHYTHM_ACTION: Self = Self(139);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: SatisfactionSupplyChangeMiragePrism"]
  pub const SATISFACTION_SUPPLY_CHANGE_MIRAGE_PRISM: Self = Self(131);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: SatisfactionSupplyMiragePrism"]
  pub const SATISFACTION_SUPPLY_MIRAGE_PRISM: Self = Self(132);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Snipe"]
  pub const SNIPE: Self = Self(122);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: SocialList"]
  pub const SOCIAL_LIST: Self = Self(21);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Talk"]
  pub const TALK: Self = Self(36);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: TargetCursor"]
  pub const TARGET_CURSOR: Self = Self(24);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: TeleportTown"]
  pub const TELEPORT_TOWN: Self = Self(149);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: ToDoList"]
  pub const TO_DO_LIST: Self = Self(28);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: Trade"]
  pub const TRADE: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: TreasureHighLow"]
  pub const TREASURE_HIGH_LOW: Self = Self(123);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: TripleTriad"]
  pub const TRIPLE_TRIAD: Self = Self(79);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: TurnBreak"]
  pub const TURN_BREAK: Self = Self(151);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: VVDVoteRoute"]
  pub const VVD_VOTE_ROUTE: Self = Self(158);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: WeeklyPuzzle"]
  pub const WEEKLY_PUZZLE: Self = Self(148);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: WorldTranslate"]
  pub const WORLD_TRANSLATE: Self = Self(140);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
  #[doc = "source-name: YKWNote"]
  pub const YKW_NOTE: Self = Self(109);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl NumberArrayType {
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
pub struct StringArrayType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: ActionBar"]
  pub const ACTION_BAR: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: ActionCrossEditor"]
  pub const ACTION_CROSS_EDITOR: Self = Self(51);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: ActionDetail"]
  pub const ACTION_DETAIL: Self = Self(29);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: AdventureNoteBook"]
  pub const ADVENTURE_NOTE_BOOK: Self = Self(72);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Alarm"]
  pub const ALARM: Self = Self(113);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: AllianceList"]
  pub const ALLIANCE_LIST: Self = Self(66);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: AreaMap"]
  pub const AREA_MAP: Self = Self(22);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: AreaMap2"]
  pub const AREA_MAP2: Self = Self(53);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: ArmouryBoard"]
  pub const ARMOURY_BOARD: Self = Self(36);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: BattleTalk"]
  pub const BATTLE_TALK: Self = Self(35);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: BeginnerChannelBeginnerList"]
  pub const BEGINNER_CHANNEL_BEGINNER_LIST: Self = Self(79);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: BeginnerChannelMentorList"]
  pub const BEGINNER_CHANNEL_MENTOR_LIST: Self = Self(78);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: BlackList"]
  pub const BLACK_LIST: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Buddy"]
  pub const BUDDY: Self = Self(56);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: CabinetStore"]
  pub const CABINET_STORE: Self = Self(44);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: CabinetWithdraw"]
  pub const CABINET_WITHDRAW: Self = Self(45);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: CastBar"]
  pub const CAST_BAR: Self = Self(21);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: CastBarEnemy"]
  pub const CAST_BAR_ENEMY: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: CharaSelect"]
  pub const CHARA_SELECT: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Character"]
  pub const CHARACTER: Self = Self(60);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: CharacterItems"]
  pub const CHARACTER_ITEMS: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: ChatLog"]
  pub const CHAT_LOG: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: CommonCurrencies"]
  pub const COMMON_CURRENCIES: Self = Self(33);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: ConfigSystem"]
  pub const CONFIG_SYSTEM: Self = Self(50);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: ContentMemberList"]
  pub const CONTENT_MEMBER_LIST: Self = Self(86);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: ContentsFinderConfirm"]
  pub const CONTENTS_FINDER_CONFIRM: Self = Self(54);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: ContentsReplayPlayer"]
  pub const CONTENTS_REPLAY_PLAYER: Self = Self(110);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: CrossWorldLinkShell"]
  pub const CROSS_WORLD_LINK_SHELL: Self = Self(88);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Currency"]
  pub const CURRENCY: Self = Self(77);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: CutSceneReplay"]
  pub const CUT_SCENE_REPLAY: Self = Self(97);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: DTR"]
  pub const DTR: Self = Self(69);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: DeepDungeonNaviMap"]
  pub const DEEP_DUNGEON_NAVI_MAP: Self = Self(100);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: DeepDungeonStatus"]
  pub const DEEP_DUNGEON_STATUS: Self = Self(101);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Emj"]
  pub const EMJ: Self = Self(121);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: EnemyList"]
  pub const ENEMY_LIST: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: EurekaLogosShardList"]
  pub const EUREKA_LOGOS_SHARD_LIST: Self = Self(116);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: FishGuide"]
  pub const FISH_GUIDE: Self = Self(62);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: FishingNote"]
  pub const FISHING_NOTE: Self = Self(61);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: FlyText"]
  pub const FLY_TEXT: Self = Self(28);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: FreeCompanyAction"]
  pub const FREE_COMPANY_ACTION: Self = Self(58);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: FreeCompanyActivity"]
  pub const FREE_COMPANY_ACTIVITY: Self = Self(47);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: FreeCompanyApplication"]
  pub const FREE_COMPANY_APPLICATION: Self = Self(41);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: FreeCompanyChest"]
  pub const FREE_COMPANY_CHEST: Self = Self(55);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: FreeCompanyExchange"]
  pub const FREE_COMPANY_EXCHANGE: Self = Self(48);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: FreeCompanyMember"]
  pub const FREE_COMPANY_MEMBER: Self = Self(37);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: FreeCompanyRights"]
  pub const FREE_COMPANY_RIGHTS: Self = Self(43);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: FreeCompanyStatus"]
  pub const FREE_COMPANY_STATUS: Self = Self(49);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: FriendList"]
  pub const FRIEND_LIST: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: GatheringNote"]
  pub const GATHERING_NOTE: Self = Self(23);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: GcArmyCapture"]
  pub const GC_ARMY_CAPTURE: Self = Self(104);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: GcArmyExpedition"]
  pub const GC_ARMY_EXPEDITION: Self = Self(102);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: GcArmyTraining"]
  pub const GC_ARMY_TRAINING: Self = Self(103);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: GearSetList"]
  pub const GEAR_SET_LIST: Self = Self(42);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: GearSetView"]
  pub const GEAR_SET_VIEW: Self = Self(63);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Housing"]
  pub const HOUSING: Self = Self(65);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: HousingBlackListSetting"]
  pub const HOUSING_BLACK_LIST_SETTING: Self = Self(39);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: HousingChocoboList"]
  pub const HOUSING_CHOCOBO_LIST: Self = Self(73);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: HousingSignBoard"]
  pub const HOUSING_SIGN_BOARD: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: HousingTravellersNote"]
  pub const HOUSING_TRAVELLERS_NOTE: Self = Self(68);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Hud"]
  pub const HUD: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Hud2"]
  pub const HUD2: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Inventory"]
  pub const INVENTORY: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: InventoryRetainer"]
  pub const INVENTORY_RETAINER: Self = Self(31);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: ItemDetail"]
  pub const ITEM_DETAIL: Self = Self(27);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: ItemSearch"]
  pub const ITEM_SEARCH: Self = Self(34);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: JobHud"]
  pub const JOB_HUD: Self = Self(81);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Journal"]
  pub const JOURNAL: Self = Self(24);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: LFGRecruiterNameSearch"]
  pub const LFG_RECRUITER_NAME_SEARCH: Self = Self(107);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: LegacyItemStorage"]
  pub const LEGACY_ITEM_STORAGE: Self = Self(40);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Letter"]
  pub const LETTER: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: LimitBreak"]
  pub const LIMIT_BREAK: Self = Self(75);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: LinkShell"]
  pub const LINK_SHELL: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: LookingForGroup"]
  pub const LOOKING_FOR_GROUP: Self = Self(67);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Lovm"]
  pub const LOVM: Self = Self(92);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: LovmActionDetail"]
  pub const LOVM_ACTION_DETAIL: Self = Self(90);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: LovmNamePlate"]
  pub const LOVM_NAME_PLATE: Self = Self(89);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: LovmPalette"]
  pub const LOVM_PALETTE: Self = Self(93);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: LovmResult"]
  pub const LOVM_RESULT: Self = Self(91);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: MJIHousingGoods"]
  pub const MJI_HOUSING_GOODS: Self = Self(125);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: MYCInfo"]
  pub const MYC_INFO: Self = Self(123);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Merchant"]
  pub const MERCHANT: Self = Self(114);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: MerchantEquipSelect"]
  pub const MERCHANT_EQUIP_SELECT: Self = Self(115);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: MiniTalk"]
  pub const MINI_TALK: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: NamePlate"]
  pub const NAME_PLATE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: NaviMap"]
  pub const NAVI_MAP: Self = Self(52);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Orchestrion"]
  pub const ORCHESTRION: Self = Self(95);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: OrchestrionPlayListSelect"]
  pub const ORCHESTRION_PLAY_LIST_SELECT: Self = Self(96);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: PVPSimulationDisplay"]
  pub const PVP_SIMULATION_DISPLAY: Self = Self(120);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: PVPSimulationHeader2"]
  pub const PVP_SIMULATION_HEADER2: Self = Self(119);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: PadMouseMode"]
  pub const PAD_MOUSE_MODE: Self = Self(70);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: PartyList"]
  pub const PARTY_LIST: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: PartyMemberList"]
  pub const PARTY_MEMBER_LIST: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Performance"]
  pub const PERFORMANCE: Self = Self(109);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: PvPDuelRequest"]
  pub const PV_P_DUEL_REQUEST: Self = Self(80);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: PvPMKS"]
  pub const PV_PMKS: Self = Self(105);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: PvPProfile"]
  pub const PV_P_PROFILE: Self = Self(94);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: PvPSpectatorList"]
  pub const PV_P_SPECTATOR_LIST: Self = Self(106);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: PvPTeam"]
  pub const PV_P_TEAM: Self = Self(82);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: PvPTeamActivity"]
  pub const PV_P_TEAM_ACTIVITY: Self = Self(85);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: PvPTeamMember"]
  pub const PV_P_TEAM_MEMBER: Self = Self(83);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: PvPTeamResult"]
  pub const PV_P_TEAM_RESULT: Self = Self(84);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: QuickPanel"]
  pub const QUICK_PANEL: Self = Self(126);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: RaceChocobo"]
  pub const RACE_CHOCOBO: Self = Self(76);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: RecipeNote"]
  pub const RECIPE_NOTE: Self = Self(26);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: RecommendList"]
  pub const RECOMMEND_LIST: Self = Self(59);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: RetainerCharacter"]
  pub const RETAINER_CHARACTER: Self = Self(71);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: RetainerTask"]
  pub const RETAINER_TASK: Self = Self(98);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: RhythmAction"]
  pub const RHYTHM_ACTION: Self = Self(117);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: SatisfactionSupplyChangeMiragePrism"]
  pub const SATISFACTION_SUPPLY_CHANGE_MIRAGE_PRISM: Self = Self(111);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: SatisfactionSupplyMiragePrism"]
  pub const SATISFACTION_SUPPLY_MIRAGE_PRISM: Self = Self(112);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Snipe"]
  pub const SNIPE: Self = Self(108);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: SocialList"]
  pub const SOCIAL_LIST: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: TeleportTown"]
  pub const TELEPORT_TOWN: Self = Self(124);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: ToDoList"]
  pub const TO_DO_LIST: Self = Self(25);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: Trade"]
  pub const TRADE: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: TripleTriad"]
  pub const TRIPLE_TRIAD: Self = Self(74);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: WeeklyPuzzle"]
  pub const WEEKLY_PUZZLE: Self = Self(122);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: WorldTranslate"]
  pub const WORLD_TRANSLATE: Self = Self(118);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  #[doc = "source-name: YKWNote"]
  pub const YKW_NOTE: Self = Self(99);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StringArrayType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}
