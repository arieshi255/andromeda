// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DirectorTodo {
  pub __storage: [u8; 352]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorTodo {
  #[doc = "source-name: BarColor"]
  pub const BAR_COLOR_OFFSET: usize = 124;
  #[doc = "source-name: BarColor"]
  pub unsafe fn bar_color(&self) -> crate::native::client::game::event::TodoBarColor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BAR_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: BarColor"]
  pub unsafe fn set_bar_color(&mut self, value: crate::native::client::game::event::TodoBarColor) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BAR_COLOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorTodo {
  #[doc = "source-name: CheckOnCompletion"]
  pub const CHECK_ON_COMPLETION_OFFSET: usize = 113;
  #[doc = "source-name: CheckOnCompletion"]
  pub unsafe fn check_on_completion(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHECK_ON_COMPLETION_OFFSET).cast())
  }
  #[doc = "source-name: CheckOnCompletion"]
  pub unsafe fn set_check_on_completion(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHECK_ON_COMPLETION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorTodo {
  #[doc = "source-name: Complete"]
  pub const COMPLETE_OFFSET: usize = 112;
  #[doc = "source-name: Complete"]
  pub unsafe fn complete(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPLETE_OFFSET).cast())
  }
  #[doc = "source-name: Complete"]
  pub unsafe fn set_complete(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COMPLETE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorTodo {
  #[doc = "source-name: CurrentCount"]
  pub const CURRENT_COUNT_OFFSET: usize = 120;
  #[doc = "source-name: CurrentCount"]
  pub unsafe fn current_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: CurrentCount"]
  pub unsafe fn set_current_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorTodo {
  #[doc = "source-name: CurrentPercentage"]
  pub const CURRENT_PERCENTAGE_OFFSET: usize = 120;
  #[doc = "source-name: CurrentPercentage"]
  pub unsafe fn current_percentage(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_PERCENTAGE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentPercentage"]
  pub unsafe fn set_current_percentage(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_PERCENTAGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorTodo {
  #[doc = "source-name: Duration"]
  pub const DURATION_OFFSET: usize = 136;
  #[doc = "source-name: Duration"]
  pub unsafe fn duration(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DURATION_OFFSET).cast())
  }
  #[doc = "source-name: Duration"]
  pub unsafe fn set_duration(&mut self, value: i64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DURATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorTodo {
  #[doc = "source-name: Enabled"]
  pub const ENABLED_OFFSET: usize = 0;
  #[doc = "source-name: Enabled"]
  pub unsafe fn enabled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENABLED_OFFSET).cast())
  }
  #[doc = "source-name: Enabled"]
  pub unsafe fn set_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENABLED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorTodo {
  #[doc = "source-name: EndTimestamp"]
  pub const END_TIMESTAMP_OFFSET: usize = 128;
  #[doc = "source-name: EndTimestamp"]
  pub unsafe fn end_timestamp(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::END_TIMESTAMP_OFFSET).cast())
  }
  #[doc = "source-name: EndTimestamp"]
  pub unsafe fn set_end_timestamp(&mut self, value: i64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::END_TIMESTAMP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorTodo {
  #[doc = "source-name: IconId"]
  pub const ICON_ID_OFFSET: usize = 120;
  #[doc = "source-name: IconId"]
  pub unsafe fn icon_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: IconId"]
  pub unsafe fn set_icon_id(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ICON_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorTodo {
  #[doc = "source-name: JoinButtonType"]
  pub const JOIN_BUTTON_TYPE_OFFSET: usize = 120;
  #[doc = "source-name: JoinButtonType"]
  pub unsafe fn join_button_type(&self) -> crate::native::client::game::event::TodoJoinButtonType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOIN_BUTTON_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: JoinButtonType"]
  pub unsafe fn set_join_button_type(&mut self, value: crate::native::client::game::event::TodoJoinButtonType) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::JOIN_BUTTON_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorTodo {
  #[doc = "source-name: MapRowId"]
  pub const MAP_ROW_ID_OFFSET: usize = 136;
  #[doc = "source-name: MapRowId"]
  pub unsafe fn map_row_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_ROW_ID_OFFSET).cast())
  }
  #[doc = "source-name: MapRowId"]
  pub unsafe fn set_map_row_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAP_ROW_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorTodo {
  #[doc = "source-name: NeededCount"]
  pub const NEEDED_COUNT_OFFSET: usize = 124;
  #[doc = "source-name: NeededCount"]
  pub unsafe fn needed_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEEDED_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: NeededCount"]
  pub unsafe fn set_needed_count(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NEEDED_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorTodo {
  #[doc = "source-name: NeededPercentage"]
  pub const NEEDED_PERCENTAGE_OFFSET: usize = 124;
  #[doc = "source-name: NeededPercentage"]
  pub unsafe fn needed_percentage(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEEDED_PERCENTAGE_OFFSET).cast())
  }
  #[doc = "source-name: NeededPercentage"]
  pub unsafe fn set_needed_percentage(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NEEDED_PERCENTAGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorTodo {
  #[doc = "source-name: StartTimestamp"]
  pub const START_TIMESTAMP_OFFSET: usize = 120;
  #[doc = "source-name: StartTimestamp"]
  pub unsafe fn start_timestamp(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::START_TIMESTAMP_OFFSET).cast())
  }
  #[doc = "source-name: StartTimestamp"]
  pub unsafe fn set_start_timestamp(&mut self, value: i64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::START_TIMESTAMP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorTodo {
  #[doc = "source-name: Text"]
  pub const TEXT_OFFSET: usize = 8;
  #[doc = "source-name: Text"]
  pub unsafe fn text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_OFFSET).cast())
  }
  #[doc = "source-name: Text"]
  pub unsafe fn set_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DirectorTodo {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 4;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(&self) -> crate::native::client::game::event::TodoType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(&mut self, value: crate::native::client::game::event::TodoType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EventHandler {
    #[doc = "source-name: VirtualTable"]
    pub virtual_table: *mut crate::native::client::game::event::event_handler_members::EventHandlerVirtualTable,
    #[doc = "source-name: EventObjects"]
    pub event_objects: crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject,
    #[doc = "source-name: EventSceneModule"]
    pub event_scene_module: *mut crate::native::client::game::event::EventSceneModule,
    #[doc = "source-name: Info"]
    pub info: crate::native::client::game::event::EventHandlerInfo,
    pub __pad_0: [u8; 4],
    #[doc = "source-name: IconId"]
    pub icon_id: u32,
    pub __pad_1: [u8; 4],
    #[doc = "source-name: EventType"]
    pub event_type: crate::native::client::game::event::EventType,
    pub __pad_2: [u8; 3],
    #[doc = "source-name: EventParam"]
    pub event_param: u32,
    #[doc = "source-name: EventUnk20"]
    pub event_unk20: u8,
    pub __pad_3: [u8; 3],
    #[doc = "source-name: EventGameObject"]
    pub event_game_object: *mut crate::native::client::game::object::GameObject,
    #[doc = "source-name: Scene"]
    pub scene: i16,
    pub __pad_4: [u8; 6],
    #[doc = "source-name: SceneGameObject"]
    pub scene_game_object: *mut crate::native::client::game::object::GameObject,
    #[doc = "source-name: SceneFlags"]
    pub scene_flags: crate::native::client::game::event::SceneFlag,
    pub __pad_5: [u8; 4],
    #[doc = "source-name: LuaStatus"]
    pub lua_status: crate::native::common::lua::LuaStatus,
    #[doc = "source-name: UnkExcelSheetWaiter1"]
    pub unk_excel_sheet_waiter1: *mut crate::native::common::component::excel::ExcelSheetWaiter,
    #[doc = "source-name: UnkExcelSheet1"]
    pub unk_excel_sheet1: *mut crate::native::common::component::excel::ExcelSheet,
    #[doc = "source-name: UnkExcelSheetWaiter2"]
    pub unk_excel_sheet_waiter2: *mut crate::native::common::component::excel::ExcelSheetWaiter,
    #[doc = "source-name: UnkExcelSheet2"]
    pub unk_excel_sheet2: *mut crate::native::common::component::excel::ExcelSheet,
    #[doc = "source-name: CustomDefineSheetWaiter"]
    pub custom_define_sheet_waiter: *mut crate::native::common::component::excel::ExcelSheetWaiter,
    #[doc = "source-name: CustomDefineSheet"]
    pub custom_define_sheet: *mut crate::native::common::component::excel::ExcelSheet,
    #[doc = "source-name: CustomDefineSheetName"]
    pub custom_define_sheet_name: crate::native::client::system::string::Utf8String,
    pub __pad_6: [u8; 24],
    #[doc = "source-name: CustomDefineSheetRowCount"]
    pub custom_define_sheet_row_count: u32,
    pub __pad_7: [u8; 12],
    #[doc = "source-name: UnkExcelSheetWaiter4"]
    pub unk_excel_sheet_waiter4: *mut crate::native::common::component::excel::ExcelSheetWaiter,
    #[doc = "source-name: UnkExcelSheet4"]
    pub unk_excel_sheet4: *mut crate::native::common::component::excel::ExcelSheet,
    pub __tail: [u8; 80],
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct EventHandlerContent(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: Adventure"]
  pub const ADVENTURE: Self = Self(33);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: AetherCurrent"]
  pub const AETHER_CURRENT: Self = Self(43);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: Aetheryte"]
  pub const AETHERYTE: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: Array"]
  pub const ARRAY: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: BattleLeveDirector"]
  pub const BATTLE_LEVE_DIRECTOR: Self = Self(32769);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: BeginnerTrainingOfficer"]
  pub const BEGINNER_TRAINING_OFFICER: Self = Self(48);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: ChocoboTaxiStand"]
  pub const CHOCOBO_TAXI_STAND: Self = Self(18);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: CollectablesShop"]
  pub const COLLECTABLES_SHOP: Self = Self(59);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: CompanyCraftDirector"]
  pub const COMPANY_CRAFT_DIRECTOR: Self = Self(32779);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: CompanyLeveDirector"]
  pub const COMPANY_LEVE_DIRECTOR: Self = Self(32775);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: CompanyLeveOfficer"]
  pub const COMPANY_LEVE_OFFICER: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: ContentEntry"]
  pub const CONTENT_ENTRY: Self = Self(44);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: ContentNpc"]
  pub const CONTENT_NPC: Self = Self(25);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: Craft"]
  pub const CRAFT: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: CraftLeveClient"]
  pub const CRAFT_LEVE_CLIENT: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: CustomTalk"]
  pub const CUSTOM_TALK: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: DailyQuestSupply"]
  pub const DAILY_QUEST_SUPPLY: Self = Self(34);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: DeepDungeon"]
  pub const DEEP_DUNGEON: Self = Self(28);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: DefaultTalk"]
  pub const DEFAULT_TALK: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: Description"]
  pub const DESCRIPTION: Self = Self(55);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: DisposalShop"]
  pub const DISPOSAL_SHOP: Self = Self(53);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: DpsChallengeDirector"]
  pub const DPS_CHALLENGE_DIRECTOR: Self = Self(32781);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: DpsChallengeOfficer"]
  pub const DPS_CHALLENGE_OFFICER: Self = Self(47);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: EventGimmickPathMove"]
  pub const EVENT_GIMMICK_PATH_MOVE: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: EventMountGimmickPathMove"]
  pub const EVENT_MOUNT_GIMMICK_PATH_MOVE: Self = Self(65);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: EventPathMove"]
  pub const EVENT_PATH_MOVE: Self = Self(61);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: ExitRange"]
  pub const EXIT_RANGE: Self = Self(20);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: FateDirector"]
  pub const FATE_DIRECTOR: Self = Self(32794);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: Fishing"]
  pub const FISHING: Self = Self(21);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: FreeCompanyCreditShop"]
  pub const FREE_COMPANY_CREDIT_SHOP: Self = Self(42);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: GatheringLeveDirector"]
  pub const GATHERING_LEVE_DIRECTOR: Self = Self(32770);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: GatheringPoint"]
  pub const GATHERING_POINT: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: GimmickAccessor"]
  pub const GIMMICK_ACCESSOR: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: GimmickBill"]
  pub const GIMMICK_BILL: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: GimmickRect"]
  pub const GIMMICK_RECT: Self = Self(17);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: GoldSaucerArcadeMachine"]
  pub const GOLD_SAUCER_ARCADE_MACHINE: Self = Self(36);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: GoldSaucerDirector"]
  pub const GOLD_SAUCER_DIRECTOR: Self = Self(32778);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: GoldSaucerTalk"]
  pub const GOLD_SAUCER_TALK: Self = Self(41);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: GrandCompanyShop"]
  pub const GRAND_COMPANY_SHOP: Self = Self(22);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: GuildLeveAssignment"]
  pub const GUILD_LEVE_ASSIGNMENT: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: GuildOrderGuide"]
  pub const GUILD_ORDER_GUIDE: Self = Self(23);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: GuildOrderOfficer"]
  pub const GUILD_ORDER_OFFICER: Self = Self(24);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: HousingAethernet"]
  pub const HOUSING_AETHERNET: Self = Self(30);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: HwdDev"]
  pub const HWD_DEV: Self = Self(56);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: InclusionShop"]
  pub const INCLUSION_SHOP: Self = Self(58);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: InstanceContentDirector"]
  pub const INSTANCE_CONTENT_DIRECTOR: Self = Self(32771);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: InstanceContentGuide"]
  pub const INSTANCE_CONTENT_GUIDE: Self = Self(29);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: LotteryDaily"]
  pub const LOTTERY_DAILY: Self = Self(37);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: LotteryExchangeShop"]
  pub const LOTTERY_EXCHANGE_SHOP: Self = Self(52);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: LotteryWeekly"]
  pub const LOTTERY_WEEKLY: Self = Self(38);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: MJIPasture"]
  pub const MJI_PASTURE: Self = Self(60);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: MassivePcContentDirector"]
  pub const MASSIVE_PC_CONTENT_DIRECTOR: Self = Self(32782);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: Materialize"]
  pub const MATERIALIZE: Self = Self(57);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: MobHunt"]
  pub const MOB_HUNT: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: Opening"]
  pub const OPENING: Self = Self(19);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: PreHandler"]
  pub const PRE_HANDLER: Self = Self(54);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: PublicContentDirector"]
  pub const PUBLIC_CONTENT_DIRECTOR: Self = Self(32772);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: Quest"]
  pub const QUEST: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: QuestBattleDirector"]
  pub const QUEST_BATTLE_DIRECTOR: Self = Self(32774);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: RaceChocoboRegistrar"]
  pub const RACE_CHOCOBO_REGISTRAR: Self = Self(39);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: ReactionEvent"]
  pub const REACTION_EVENT: Self = Self(62);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: RetainerBuyback"]
  pub const RETAINER_BUYBACK: Self = Self(49);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: Shop"]
  pub const SHOP: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: SkyIslandDirector"]
  pub const SKY_ISLAND_DIRECTOR: Self = Self(32780);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: SkyIslandEntrance"]
  pub const SKY_ISLAND_ENTRANCE: Self = Self(46);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: SpecialShop"]
  pub const SPECIAL_SHOP: Self = Self(27);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: Story"]
  pub const STORY: Self = Self(26);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: SwitchTalk"]
  pub const SWITCH_TALK: Self = Self(31);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: TopicSelect"]
  pub const TOPIC_SELECT: Self = Self(50);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: TreasureHuntDirector"]
  pub const TREASURE_HUNT_DIRECTOR: Self = Self(32777);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: TripleTriad"]
  pub const TRIPLE_TRIAD: Self = Self(35);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: Verminion"]
  pub const VERMINION: Self = Self(45);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  #[doc = "source-name: Warp"]
  pub const WARP: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventHandlerContent {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EventHandlerInfo {
  #[doc = "source-name: EventId"]
  pub event_id: crate::native::client::game::event::EventId,
  #[doc = "source-name: Flags"]
  pub flags: u8,
  pub __pad_0: [u8; 3],
  #[doc = "source-name: FormatStringCallback"]
  pub format_string_callback: crate::native::client::game::event::FormatStringCallback,
  #[doc = "source-name: ActionTimelineCallback"]
  pub action_timeline_callback: crate::native::client::game::event::ActionTimelineCallback,
  #[doc = "source-name: ListenItemCallback"]
  pub listen_item_callback: crate::native::client::game::event::ListenItemCallback
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct EventId {
  pub __storage: [u8; 4]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventId {
  #[doc = "source-name: ContentId"]
  pub const CONTENT_ID_OFFSET: usize = 2;
  #[doc = "source-name: ContentId"]
  pub unsafe fn content_id(&self) -> crate::native::client::game::event::EventHandlerContent {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: ContentId"]
  pub unsafe fn set_content_id(&mut self, value: crate::native::client::game::event::EventHandlerContent) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONTENT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventId {
  #[doc = "source-name: EntryId"]
  pub const ENTRY_ID_OFFSET: usize = 0;
  #[doc = "source-name: EntryId"]
  pub unsafe fn entry_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENTRY_ID_OFFSET).cast())
  }
  #[doc = "source-name: EntryId"]
  pub unsafe fn set_entry_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENTRY_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventId {
  #[doc = "source-name: Id"]
  pub const ID_OFFSET: usize = 0;
  #[doc = "source-name: Id"]
  pub unsafe fn id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ID_OFFSET).cast())
  }
  #[doc = "source-name: Id"]
  pub unsafe fn set_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ID_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct EventType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventType {
  #[doc = "source-name: EnterTerritory"]
  pub const ENTER_TERRITORY: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventType {
  #[doc = "source-name: UIEvent"]
  pub const UI_EVENT: Self = Self(21);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EventType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MassivePcContentTodo {
  pub __storage: [u8; 360]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MassivePcContentTodo {
  #[doc = "source-name: BarColor"]
  pub const BAR_COLOR_OFFSET: usize = 124;
  #[doc = "source-name: BarColor"]
  pub unsafe fn bar_color(&self) -> crate::native::client::game::event::TodoBarColor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BAR_COLOR_OFFSET).cast())
  }
  #[doc = "source-name: BarColor"]
  pub unsafe fn set_bar_color(&mut self, value: crate::native::client::game::event::TodoBarColor) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BAR_COLOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MassivePcContentTodo {
  #[doc = "source-name: CheckOnCompletion"]
  pub const CHECK_ON_COMPLETION_OFFSET: usize = 113;
  #[doc = "source-name: CheckOnCompletion"]
  pub unsafe fn check_on_completion(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHECK_ON_COMPLETION_OFFSET).cast())
  }
  #[doc = "source-name: CheckOnCompletion"]
  pub unsafe fn set_check_on_completion(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CHECK_ON_COMPLETION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MassivePcContentTodo {
  #[doc = "source-name: Complete"]
  pub const COMPLETE_OFFSET: usize = 112;
  #[doc = "source-name: Complete"]
  pub unsafe fn complete(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPLETE_OFFSET).cast())
  }
  #[doc = "source-name: Complete"]
  pub unsafe fn set_complete(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COMPLETE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MassivePcContentTodo {
  #[doc = "source-name: CurrentCount"]
  pub const CURRENT_COUNT_OFFSET: usize = 120;
  #[doc = "source-name: CurrentCount"]
  pub unsafe fn current_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: CurrentCount"]
  pub unsafe fn set_current_count(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MassivePcContentTodo {
  #[doc = "source-name: CurrentPercentage"]
  pub const CURRENT_PERCENTAGE_OFFSET: usize = 120;
  #[doc = "source-name: CurrentPercentage"]
  pub unsafe fn current_percentage(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CURRENT_PERCENTAGE_OFFSET).cast())
  }
  #[doc = "source-name: CurrentPercentage"]
  pub unsafe fn set_current_percentage(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CURRENT_PERCENTAGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MassivePcContentTodo {
  #[doc = "source-name: Duration"]
  pub const DURATION_OFFSET: usize = 136;
  #[doc = "source-name: Duration"]
  pub unsafe fn duration(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DURATION_OFFSET).cast())
  }
  #[doc = "source-name: Duration"]
  pub unsafe fn set_duration(&mut self, value: i64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DURATION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MassivePcContentTodo {
  #[doc = "source-name: Enabled"]
  pub const ENABLED_OFFSET: usize = 0;
  #[doc = "source-name: Enabled"]
  pub unsafe fn enabled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENABLED_OFFSET).cast())
  }
  #[doc = "source-name: Enabled"]
  pub unsafe fn set_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENABLED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MassivePcContentTodo {
  #[doc = "source-name: EndTimestamp"]
  pub const END_TIMESTAMP_OFFSET: usize = 128;
  #[doc = "source-name: EndTimestamp"]
  pub unsafe fn end_timestamp(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::END_TIMESTAMP_OFFSET).cast())
  }
  #[doc = "source-name: EndTimestamp"]
  pub unsafe fn set_end_timestamp(&mut self, value: i64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::END_TIMESTAMP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MassivePcContentTodo {
  #[doc = "source-name: IconId"]
  pub const ICON_ID_OFFSET: usize = 120;
  #[doc = "source-name: IconId"]
  pub unsafe fn icon_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: IconId"]
  pub unsafe fn set_icon_id(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ICON_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MassivePcContentTodo {
  #[doc = "source-name: JoinButtonType"]
  pub const JOIN_BUTTON_TYPE_OFFSET: usize = 120;
  #[doc = "source-name: JoinButtonType"]
  pub unsafe fn join_button_type(&self) -> crate::native::client::game::event::TodoJoinButtonType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOIN_BUTTON_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: JoinButtonType"]
  pub unsafe fn set_join_button_type(&mut self, value: crate::native::client::game::event::TodoJoinButtonType) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::JOIN_BUTTON_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MassivePcContentTodo {
  #[doc = "source-name: NeededCount"]
  pub const NEEDED_COUNT_OFFSET: usize = 124;
  #[doc = "source-name: NeededCount"]
  pub unsafe fn needed_count(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEEDED_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: NeededCount"]
  pub unsafe fn set_needed_count(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NEEDED_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MassivePcContentTodo {
  #[doc = "source-name: NeededPercentage"]
  pub const NEEDED_PERCENTAGE_OFFSET: usize = 124;
  #[doc = "source-name: NeededPercentage"]
  pub unsafe fn needed_percentage(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEEDED_PERCENTAGE_OFFSET).cast())
  }
  #[doc = "source-name: NeededPercentage"]
  pub unsafe fn set_needed_percentage(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::NEEDED_PERCENTAGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MassivePcContentTodo {
  #[doc = "source-name: StartTimestamp"]
  pub const START_TIMESTAMP_OFFSET: usize = 120;
  #[doc = "source-name: StartTimestamp"]
  pub unsafe fn start_timestamp(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::START_TIMESTAMP_OFFSET).cast())
  }
  #[doc = "source-name: StartTimestamp"]
  pub unsafe fn set_start_timestamp(&mut self, value: i64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::START_TIMESTAMP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MassivePcContentTodo {
  #[doc = "source-name: Text"]
  pub const TEXT_OFFSET: usize = 8;
  #[doc = "source-name: Text"]
  pub unsafe fn text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_OFFSET).cast())
  }
  #[doc = "source-name: Text"]
  pub unsafe fn set_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MassivePcContentTodo {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 4;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(&self) -> crate::native::client::game::event::TodoType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(&mut self, value: crate::native::client::game::event::TodoType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MassivePcContentTodo {
  #[doc = "source-name: Unk160"]
  pub const UNK160_OFFSET: usize = 352;
  #[doc = "source-name: Unk160"]
  pub unsafe fn unk160(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK160_OFFSET).cast())
  }
  #[doc = "source-name: Unk160"]
  pub unsafe fn set_unk160(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK160_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MaterializeEntryId(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterializeEntryId {
  #[doc = "source-name: Desynth"]
  pub const DESYNTH: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterializeEntryId {
  #[doc = "source-name: Purify"]
  pub const PURIFY: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterializeEntryId {
  #[doc = "source-name: Retrieve"]
  pub const RETRIEVE: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterializeEntryId {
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
pub struct SceneFlag(pub u64);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: AutoLocCamera"]
  pub const AUTO_LOC_CAMERA: Self = Self(4096);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: ConditionCutscene"]
  pub const CONDITION_CUTSCENE: Self = Self(1024);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: DisableCancelEmote"]
  pub const DISABLE_CANCEL_EMOTE: Self = Self(67108864);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: DisableSkip"]
  pub const DISABLE_SKIP: Self = Self(524288);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: DisableStealth"]
  pub const DISABLE_STEALTH: Self = Self(4194304);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: FadeOut"]
  pub const FADE_OUT: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: FadeOutAfterEmote"]
  pub const FADE_OUT_AFTER_EMOTE: Self = Self(17179869184);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: FixStandObject"]
  pub const FIX_STAND_OBJECT: Self = Self(8589934592);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: HideFestival"]
  pub const HIDE_FESTIVAL: Self = Self(2097152);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: HideHotbar"]
  pub const HIDE_HOTBAR: Self = Self(8192);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: HideUi"]
  pub const HIDE_UI: Self = Self(2048);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: Invincible"]
  pub const INVINCIBLE: Self = Self(16384);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: InvisAetheryte"]
  pub const INVIS_AETHERYTE: Self = Self(256);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: InvisAll"]
  pub const INVIS_ALL: Self = Self(4160750588);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: InvisAllianceBuddy"]
  pub const INVIS_ALLIANCE_BUDDY: Self = Self(1073741824);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: InvisAlliancePc"]
  pub const INVIS_ALLIANCE_PC: Self = Self(536870912);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: InvisAoe"]
  pub const INVIS_AOE: Self = Self(134217728);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: InvisBnpc"]
  pub const INVIS_BNPC: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: InvisCompanion"]
  pub const INVIS_COMPANION: Self = Self(2147483648);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: InvisENpc"]
  pub const INVIS_E_NPC: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: InvisEObj"]
  pub const INVIS_E_OBJ: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: InvisGatheringPoint"]
  pub const INVIS_GATHERING_POINT: Self = Self(128);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: InvisHObj"]
  pub const INVIS_H_OBJ: Self = Self(68719476736);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: InvisOtherPc"]
  pub const INVIS_OTHER_PC: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: InvisPartyBuddy"]
  pub const INVIS_PARTY_BUDDY: Self = Self(268435456);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: InvisPartyPc"]
  pub const INVIS_PARTY_PC: Self = Self(64);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: InvisTreasure"]
  pub const INVIS_TREASURE: Self = Self(512);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: InvisWeapon"]
  pub const INVIS_WEAPON: Self = Self(4294967296);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: LockHotbar"]
  pub const LOCK_HOTBAR: Self = Self(33554432);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: LockHud"]
  pub const LOCK_HUD: Self = Self(16777216);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: NoDefaultCamera"]
  pub const NO_DEFAULT_CAMERA: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: RollbackHideUi"]
  pub const ROLLBACK_HIDE_UI: Self = Self(8388608);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: SetBase"]
  pub const SET_BASE: Self = Self(4164947707);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: SetEObjBase"]
  pub const SET_E_OBJ_BASE: Self = Self(4164947699);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: SetInvisBase"]
  pub const SET_INVIS_BASE: Self = Self(4164947967);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: SilentEnterTerriAll"]
  pub const SILENT_ENTER_TERRI_ALL: Self = Self(229376);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: SilentEnterTerriBgm"]
  pub const SILENT_ENTER_TERRI_BGM: Self = Self(65536);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: SilentEnterTerriEnv"]
  pub const SILENT_ENTER_TERRI_ENV: Self = Self(32768);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  #[doc = "source-name: SilentEnterTerriSe"]
  pub const SILENT_ENTER_TERRI_SE: Self = Self(131072);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SceneFlag {
  pub const fn from_raw(value: u64) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u64 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TodoBarColor(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoBarColor {
  #[doc = "source-name: Blue"]
  pub const BLUE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoBarColor {
  #[doc = "source-name: Green"]
  pub const GREEN: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoBarColor {
  #[doc = "source-name: Red"]
  pub const RED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoBarColor {
  #[doc = "source-name: White"]
  pub const WHITE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoBarColor {
  #[doc = "source-name: Yellow"]
  pub const YELLOW: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoBarColor {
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
pub struct TodoJoinButtonType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoJoinButtonType {
  #[doc = "source-name: Joinable"]
  pub const JOINABLE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoJoinButtonType {
  #[doc = "source-name: Joined"]
  pub const JOINED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoJoinButtonType {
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
pub struct TodoType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
  #[doc = "source-name: Bar"]
  pub const BAR: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
  #[doc = "source-name: ColorableBar"]
  pub const COLORABLE_BAR: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
  #[doc = "source-name: Fraction"]
  pub const FRACTION: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
  #[doc = "source-name: FractionBar"]
  pub const FRACTION_BAR: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
  #[doc = "source-name: JoinButton"]
  pub const JOIN_BUTTON: Self = Self(15);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
  #[doc = "source-name: LargeBar"]
  pub const LARGE_BAR: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
  #[doc = "source-name: LargeBlueText"]
  pub const LARGE_BLUE_TEXT: Self = Self(14);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
  #[doc = "source-name: LargeGrayFraction"]
  pub const LARGE_GRAY_FRACTION: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
  #[doc = "source-name: LargeGrayNumber"]
  pub const LARGE_GRAY_NUMBER: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
  #[doc = "source-name: LargeGrayText"]
  pub const LARGE_GRAY_TEXT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
  #[doc = "source-name: LargeTimeRemaining"]
  pub const LARGE_TIME_REMAINING: Self = Self(13);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
  #[doc = "source-name: LongBar"]
  pub const LONG_BAR: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
  #[doc = "source-name: Number"]
  pub const NUMBER: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
  #[doc = "source-name: QuestTitle"]
  pub const QUEST_TITLE: Self = Self(12);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
  #[doc = "source-name: Text"]
  pub const TEXT: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
  #[doc = "source-name: TimeRemaining"]
  pub const TIME_REMAINING: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TodoType {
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
pub struct UIEventType(pub i32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIEventType {
  #[doc = "source-name: GroupPose"]
  pub const GROUP_POSE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIEventType {
  #[doc = "source-name: IdleCamera"]
  pub const IDLE_CAMERA: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIEventType {
  #[doc = "source-name: TitleDeedHouseShop"]
  pub const TITLE_DEED_HOUSE_SHOP: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl UIEventType {
  pub const fn from_raw(value: i32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> i32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::EventHandler {
  /// source-name: CancelByPlayerMovement
  /// Generated native callable for CancelByPlayerMovement.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn cancel_by_player_movement_cecb24052e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    a2: u8,
    a3: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cecb24052e60>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, a2, a3) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::EventHandler {
  /// source-name: CancelInteraction
  /// Generated native callable for CancelInteraction.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn cancel_interaction_310b3f848d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_310b3f848d86>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::EventHandler {
  /// source-name: Dtor
  /// Generated native callable for Dtor.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dtor_bd928eb6b2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    free_flags: u8
  ) -> Result<*mut crate::native::client::game::event::EventHandler, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_bd928eb6b241>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8
      )
        -> *mut crate::native::client::game::event::EventHandler =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, free_flags) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::EventHandler {
  /// source-name: EndEvent
  /// Generated native callable for EndEvent.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn end_event_bfeaaf56ec<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    a2: u8,
    a3: u32,
    exit_reason: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_bfeaaf56ec33>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, a2, a3, exit_reason) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::EventHandler {
  /// source-name: EnterEvent
  /// Generated native callable for EnterEvent.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn enter_event_e3b0f08090<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    scene_game_object: *mut crate::native::client::game::object::GameObject,
    event_state: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e3b0f080906e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::object::GameObject,
        u8
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          scene_game_object,
          event_state
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::EventHandler {
  /// source-name: GetDescription
  /// Generated native callable for GetDescription.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_description_515cc8d4b7<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_description: *mut crate::native::client::system::string::Utf8String
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_515cc8d4b728>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, out_description) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::EventHandler {
  /// source-name: GetDirectorTodos
  /// Generated native callable for GetDirectorTodos.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_director_todos_cdc620da75<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<
    *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_directortodo,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cdc620da7559>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_directortodo = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::EventHandler {
  /// source-name: GetEventItemId
  /// Generated native callable for GetEventItemId.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_event_item_id_acf0b23d40<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_acf0b23d40ad>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::EventHandler {
  /// source-name: GetMassivePcContentTodos
  /// Generated native callable for GetMassivePcContentTodos.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_massive_pc_content_todos_6357cdc396<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    set_index: i32
  ) -> Result<
    *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_massivepccontenttodo,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6357cdc39624>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_massivepccontenttodo = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, set_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::EventHandler {
  /// source-name: GetNameplateIconForObject
  /// Generated native callable for GetNameplateIconForObject.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_nameplate_icon_for_object_666a64aa0f<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    game_object: *mut crate::native::client::game::object::GameObject
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_666a64aa0f6e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::object::GameObject
      ) -> u32 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, game_object) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::EventHandler {
  /// source-name: GetRecommendedLevel
  /// Generated native callable for GetRecommendedLevel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_recommended_level_bdd834f669<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_bdd834f669d9>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::EventHandler {
  /// source-name: GetReliefText
  /// Generated native callable for GetReliefText.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_relief_text_670a46a189<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_relief_text: *mut crate::native::client::system::string::Utf8String
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_670a46a18920>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, out_relief_text) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::EventHandler {
  /// source-name: GetTimeRemaining
  /// Generated native callable for GetTimeRemaining.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_time_remaining_33957d9013<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    current_timestamp: i32
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_33957d90133d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> i32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, current_timestamp) });
    }
  }
}