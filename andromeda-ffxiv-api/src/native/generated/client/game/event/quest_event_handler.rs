// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct QuestEventHandler {
  pub __storage: [u8; 1480]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: BeastReputationValue"]
  pub const BEAST_REPUTATION_VALUE_OFFSET: usize = 1154;
  #[doc = "source-name: BeastReputationValue"]
  pub unsafe fn beast_reputation_value(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BEAST_REPUTATION_VALUE_OFFSET).cast())
  }
  #[doc = "source-name: BeastReputationValue"]
  pub unsafe fn set_beast_reputation_value(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::BEAST_REPUTATION_VALUE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: BeastTribeId"]
  pub const BEAST_TRIBE_ID_OFFSET: usize = 1152;
  #[doc = "source-name: BeastTribeId"]
  pub unsafe fn beast_tribe_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BEAST_TRIBE_ID_OFFSET).cast())
  }
  #[doc = "source-name: BeastTribeId"]
  pub unsafe fn set_beast_tribe_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BEAST_TRIBE_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: BeastTribeRank"]
  pub const BEAST_TRIBE_RANK_OFFSET: usize = 1153;
  #[doc = "source-name: BeastTribeRank"]
  pub unsafe fn beast_tribe_rank(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BEAST_TRIBE_RANK_OFFSET).cast())
  }
  #[doc = "source-name: BeastTribeRank"]
  pub unsafe fn set_beast_tribe_rank(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BEAST_TRIBE_RANK_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: BellEnd"]
  pub const BELL_END_OFFSET: usize = 1150;
  #[doc = "source-name: BellEnd"]
  pub unsafe fn bell_end(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BELL_END_OFFSET).cast())
  }
  #[doc = "source-name: BellEnd"]
  pub unsafe fn set_bell_end(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BELL_END_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: BellStart"]
  pub const BELL_START_OFFSET: usize = 1148;
  #[doc = "source-name: BellStart"]
  pub unsafe fn bell_start(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BELL_START_OFFSET).cast())
  }
  #[doc = "source-name: BellStart"]
  pub unsafe fn set_bell_start(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BELL_START_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: CustomTodoMaxedValueCount"]
  pub const CUSTOM_TODO_MAXED_VALUE_COUNT_OFFSET: usize = 1472;
  #[doc = "source-name: CustomTodoMaxedValueCount"]
  pub unsafe fn custom_todo_maxed_value_count(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CUSTOM_TODO_MAXED_VALUE_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CustomTodoMaxedValueCount"]
  pub unsafe fn set_custom_todo_maxed_value_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CUSTOM_TODO_MAXED_VALUE_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: CustomTodoValuesLoaded"]
  pub const CUSTOM_TODO_VALUES_LOADED_OFFSET: usize = 1473;
  #[doc = "source-name: CustomTodoValuesLoaded"]
  pub unsafe fn custom_todo_values_loaded(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CUSTOM_TODO_VALUES_LOADED_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CustomTodoValuesLoaded"]
  pub unsafe fn set_custom_todo_values_loaded(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CUSTOM_TODO_VALUES_LOADED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: DailyQuestPool"]
  pub const DAILY_QUEST_POOL_OFFSET: usize = 1176;
  #[doc = "source-name: DailyQuestPool"]
  pub unsafe fn daily_quest_pool(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DAILY_QUEST_POOL_OFFSET).cast())
  }
  #[doc = "source-name: DailyQuestPool"]
  pub unsafe fn set_daily_quest_pool(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DAILY_QUEST_POOL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: Festival"]
  pub const FESTIVAL_OFFSET: usize = 1140;
  #[doc = "source-name: Festival"]
  pub unsafe fn festival(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FESTIVAL_OFFSET).cast())
  }
  #[doc = "source-name: Festival"]
  pub unsafe fn set_festival(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FESTIVAL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: FestivalBegin"]
  pub const FESTIVAL_BEGIN_OFFSET: usize = 1142;
  #[doc = "source-name: FestivalBegin"]
  pub unsafe fn festival_begin(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FESTIVAL_BEGIN_OFFSET).cast())
  }
  #[doc = "source-name: FestivalBegin"]
  pub unsafe fn set_festival_begin(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FESTIVAL_BEGIN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: FestivalEnd"]
  pub const FESTIVAL_END_OFFSET: usize = 1144;
  #[doc = "source-name: FestivalEnd"]
  pub unsafe fn festival_end(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FESTIVAL_END_OFFSET).cast())
  }
  #[doc = "source-name: FestivalEnd"]
  pub unsafe fn set_festival_end(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FESTIVAL_END_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: IconSpecial"]
  pub const ICON_SPECIAL_OFFSET: usize = 1172;
  #[doc = "source-name: IconSpecial"]
  pub unsafe fn icon_special(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ICON_SPECIAL_OFFSET).cast())
  }
  #[doc = "source-name: IconSpecial"]
  pub unsafe fn set_icon_special(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ICON_SPECIAL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: InstanceContentJoin"]
  pub const INSTANCE_CONTENT_JOIN_OFFSET: usize = 1124;
  #[doc = "source-name: InstanceContentJoin"]
  pub unsafe fn instance_content_join(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INSTANCE_CONTENT_JOIN_OFFSET).cast())
  }
  #[doc = "source-name: InstanceContentJoin"]
  pub unsafe fn set_instance_content_join(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INSTANCE_CONTENT_JOIN_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: IssuerStart"]
  pub const ISSUER_START_OFFSET: usize = 1160;
  #[doc = "source-name: IssuerStart"]
  pub unsafe fn issuer_start(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ISSUER_START_OFFSET).cast())
  }
  #[doc = "source-name: IssuerStart"]
  pub unsafe fn set_issuer_start(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ISSUER_START_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: JournalGenre"]
  pub const JOURNAL_GENRE_OFFSET: usize = 1168;
  #[doc = "source-name: JournalGenre"]
  pub unsafe fn journal_genre(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOURNAL_GENRE_OFFSET).cast())
  }
  #[doc = "source-name: JournalGenre"]
  pub unsafe fn set_journal_genre(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::JOURNAL_GENRE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler"]
  pub const LUA_EVENT_HANDLER_OFFSET: usize = 0;
  #[doc = "source-name: LuaEventHandler"]
  pub unsafe fn lua_event_handler(&self) -> crate::native::client::game::event::LuaEventHandler {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LUA_EVENT_HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: LuaEventHandler"]
  pub unsafe fn set_lua_event_handler(&mut self, value: crate::native::client::game::event::LuaEventHandler) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LUA_EVENT_HANDLER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: MountRequired"]
  pub const MOUNT_REQUIRED_OFFSET: usize = 1156;
  #[doc = "source-name: MountRequired"]
  pub unsafe fn mount_required(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MOUNT_REQUIRED_OFFSET).cast())
  }
  #[doc = "source-name: MountRequired"]
  pub unsafe fn set_mount_required(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MOUNT_REQUIRED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: PreviousQuestJoin"]
  pub const PREVIOUS_QUEST_JOIN_OFFSET: usize = 1056;
  #[doc = "source-name: PreviousQuestJoin"]
  pub unsafe fn previous_quest_join(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PREVIOUS_QUEST_JOIN_OFFSET).cast())
  }
  #[doc = "source-name: PreviousQuestJoin"]
  pub unsafe fn set_previous_quest_join(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PREVIOUS_QUEST_JOIN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: QuestId"]
  pub const QUEST_ID_OFFSET: usize = 736;
  #[doc = "source-name: QuestId"]
  pub unsafe fn quest_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUEST_ID_OFFSET).cast())
  }
  #[doc = "source-name: QuestId"]
  pub unsafe fn set_quest_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUEST_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: QuestLockJoin"]
  pub const QUEST_LOCK_JOIN_OFFSET: usize = 1065;
  #[doc = "source-name: QuestLockJoin"]
  pub unsafe fn quest_lock_join(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUEST_LOCK_JOIN_OFFSET).cast())
  }
  #[doc = "source-name: QuestLockJoin"]
  pub unsafe fn set_quest_lock_join(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::QUEST_LOCK_JOIN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: QuestRepeatFlag"]
  pub const QUEST_REPEAT_FLAG_OFFSET: usize = 1147;
  #[doc = "source-name: QuestRepeatFlag"]
  pub unsafe fn quest_repeat_flag(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUEST_REPEAT_FLAG_OFFSET).cast())
  }
  #[doc = "source-name: QuestRepeatFlag"]
  pub unsafe fn set_quest_repeat_flag(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::QUEST_REPEAT_FLAG_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: RepeatIntervalType"]
  pub const REPEAT_INTERVAL_TYPE_OFFSET: usize = 1146;
  #[doc = "source-name: RepeatIntervalType"]
  pub unsafe fn repeat_interval_type(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REPEAT_INTERVAL_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: RepeatIntervalType"]
  pub unsafe fn set_repeat_interval_type(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REPEAT_INTERVAL_TYPE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: SatisfactionLevel"]
  pub const SATISFACTION_LEVEL_OFFSET: usize = 1159;
  #[doc = "source-name: SatisfactionLevel"]
  pub unsafe fn satisfaction_level(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SATISFACTION_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: SatisfactionLevel"]
  pub unsafe fn set_satisfaction_level(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SATISFACTION_LEVEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: SatisfactionNpc"]
  pub const SATISFACTION_NPC_OFFSET: usize = 1158;
  #[doc = "source-name: SatisfactionNpc"]
  pub unsafe fn satisfaction_npc(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SATISFACTION_NPC_OFFSET).cast())
  }
  #[doc = "source-name: SatisfactionNpc"]
  pub unsafe fn set_satisfaction_npc(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SATISFACTION_NPC_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: ScriptId"]
  pub const SCRIPT_ID_OFFSET: usize = 848;
  #[doc = "source-name: ScriptId"]
  pub unsafe fn script_id(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCRIPT_ID_OFFSET).cast())
  }
  #[doc = "source-name: ScriptId"]
  pub unsafe fn set_script_id(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCRIPT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: ScriptPath"]
  pub const SCRIPT_PATH_OFFSET: usize = 952;
  #[doc = "source-name: ScriptPath"]
  pub unsafe fn script_path(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCRIPT_PATH_OFFSET).cast())
  }
  #[doc = "source-name: ScriptPath"]
  pub unsafe fn set_script_path(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCRIPT_PATH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: ServerRequestCallbackInterface"]
  pub const SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET: usize = 728;
  #[doc = "source-name: ServerRequestCallbackInterface"]
  pub unsafe fn server_request_callback_interface(
    &self
  ) -> crate::native::client::game::ServerRequestCallbackInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ServerRequestCallbackInterface"]
  pub unsafe fn set_server_request_callback_interface(
    &mut self,
    value: crate::native::client::game::ServerRequestCallbackInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SERVER_REQUEST_CALLBACK_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: TargetEnd"]
  pub const TARGET_END_OFFSET: usize = 1164;
  #[doc = "source-name: TargetEnd"]
  pub unsafe fn target_end(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TARGET_END_OFFSET).cast())
  }
  #[doc = "source-name: TargetEnd"]
  pub unsafe fn set_target_end(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TARGET_END_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: Title"]
  pub const TITLE_OFFSET: usize = 744;
  #[doc = "source-name: Title"]
  pub unsafe fn title(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TITLE_OFFSET).cast())
  }
  #[doc = "source-name: Title"]
  pub unsafe fn set_title(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TITLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::quest_event_handler_members::QuestEventHandlerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::quest_event_handler_members::QuestEventHandlerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: _customTodoValues"]
  pub const _CUSTOM_TODO_VALUES_OFFSET: usize = 1458;
  #[doc = "source-name: _customTodoValues"]
  pub unsafe fn _custom_todo_values(&self) -> [u16; 7] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CUSTOM_TODO_VALUES_OFFSET).cast())
  }
  #[doc = "source-name: _customTodoValues"]
  pub unsafe fn set__custom_todo_values(&mut self, value: [u16; 7]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CUSTOM_TODO_VALUES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: _instanceContents"]
  pub const _INSTANCE_CONTENTS_OFFSET: usize = 1128;
  #[doc = "source-name: _instanceContents"]
  pub unsafe fn _instance_contents(&self) -> [u32; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_INSTANCE_CONTENTS_OFFSET).cast())
  }
  #[doc = "source-name: _instanceContents"]
  pub unsafe fn set__instance_contents(&mut self, value: [u32; 3]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_INSTANCE_CONTENTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: _previousQuests"]
  pub const _PREVIOUS_QUESTS_OFFSET: usize = 1058;
  #[doc = "source-name: _previousQuests"]
  pub unsafe fn _previous_quests(&self) -> [u16; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PREVIOUS_QUESTS_OFFSET).cast())
  }
  #[doc = "source-name: _previousQuests"]
  pub unsafe fn set__previous_quests(&mut self, value: [u16; 3]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_PREVIOUS_QUESTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: _questLocks"]
  pub const _QUEST_LOCKS_OFFSET: usize = 1066;
  #[doc = "source-name: _questLocks"]
  pub unsafe fn _quest_locks(&self) -> [u16; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_QUEST_LOCKS_OFFSET).cast())
  }
  #[doc = "source-name: _questLocks"]
  pub unsafe fn set__quest_locks(&mut self, value: [u16; 2]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_QUEST_LOCKS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.CustomDefineSheet"]
  pub const BASE_LUA_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET: usize = 192;
  #[doc = "source-name: LuaEventHandler.CustomDefineSheet"]
  pub unsafe fn base_lua_event_handler_custom_define_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.CustomDefineSheetName"]
  pub const BASE_LUA_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET: usize = 200;
  #[doc = "source-name: LuaEventHandler.CustomDefineSheetName"]
  pub unsafe fn base_lua_event_handler_custom_define_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.CustomDefineSheetRowCount"]
  pub const BASE_LUA_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: LuaEventHandler.CustomDefineSheetRowCount"]
  pub unsafe fn base_lua_event_handler_custom_define_sheet_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.CustomDefineSheetWaiter"]
  pub const BASE_LUA_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET: usize = 184;
  #[doc = "source-name: LuaEventHandler.CustomDefineSheetWaiter"]
  pub unsafe fn base_lua_event_handler_custom_define_sheet_waiter_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.EventGameObject"]
  pub const BASE_LUA_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: LuaEventHandler.EventGameObject"]
  pub unsafe fn base_lua_event_handler_event_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.EventHandler"]
  pub const BASE_LUA_EVENT_HANDLER_EVENT_HANDLER_OFFSET: usize = 0;
  #[doc = "source-name: LuaEventHandler.EventHandler"]
  pub unsafe fn base_lua_event_handler_event_handler_ptr(
    &self
  ) -> *const crate::native::client::game::event::EventHandler {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_EVENT_HANDLER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.EventObjects"]
  pub const BASE_LUA_EVENT_HANDLER_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: LuaEventHandler.EventObjects"]  pub unsafe fn base_lua_event_handler_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.EventParam"]
  pub const BASE_LUA_EVENT_HANDLER_EVENT_PARAM_OFFSET: usize = 104;
  #[doc = "source-name: LuaEventHandler.EventParam"]
  pub unsafe fn base_lua_event_handler_event_param_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_EVENT_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.EventSceneModule"]
  pub const BASE_LUA_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET: usize = 24;
  #[doc = "source-name: LuaEventHandler.EventSceneModule"]
  pub unsafe fn base_lua_event_handler_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.EventType"]
  pub const BASE_LUA_EVENT_HANDLER_EVENT_TYPE_OFFSET: usize = 100;
  #[doc = "source-name: LuaEventHandler.EventType"]
  pub unsafe fn base_lua_event_handler_event_type_ptr(&self) -> *const crate::native::client::game::event::EventType {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_EVENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.IconId"]
  pub const BASE_LUA_EVENT_HANDLER_ICON_ID_OFFSET: usize = 92;
  #[doc = "source-name: LuaEventHandler.IconId"]
  pub unsafe fn base_lua_event_handler_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.Info"]
  pub const BASE_LUA_EVENT_HANDLER_INFO_OFFSET: usize = 32;
  #[doc = "source-name: LuaEventHandler.Info"]
  pub unsafe fn base_lua_event_handler_info_ptr(&self) -> *const crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaClass"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_CLASS_OFFSET: usize = 488;
  #[doc = "source-name: LuaEventHandler.LuaClass"]
  pub unsafe fn base_lua_event_handler_lua_class_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_CLASS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaKey"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_KEY_OFFSET: usize = 592;
  #[doc = "source-name: LuaEventHandler.LuaKey"]
  pub unsafe fn base_lua_event_handler_lua_key_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_KEY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaScriptLoader"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_SCRIPT_LOADER_OFFSET: usize = 448;
  #[doc = "source-name: LuaEventHandler.LuaScriptLoader"]  pub unsafe fn base_lua_event_handler_lua_script_loader_ptr(&self) -> *const crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler{
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_SCRIPT_LOADER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaScriptVersion"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_SCRIPT_VERSION_OFFSET: usize = 720;
  #[doc = "source-name: LuaEventHandler.LuaScriptVersion"]
  pub unsafe fn base_lua_event_handler_lua_script_version_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_SCRIPT_VERSION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaState"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_STATE_OFFSET: usize = 440;
  #[doc = "source-name: LuaEventHandler.LuaState"]
  pub unsafe fn base_lua_event_handler_lua_state_ptr(&self) -> *const *mut crate::native::common::lua::LuaState {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaStatus"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_STATUS_OFFSET: usize = 148;
  #[doc = "source-name: LuaEventHandler.LuaStatus"]
  pub unsafe fn base_lua_event_handler_lua_status_ptr(&self) -> *const crate::native::common::lua::LuaStatus {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaTexts"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_TEXTS_OFFSET: usize = 696;
  #[doc = "source-name: LuaEventHandler.LuaTexts"]
  pub unsafe fn base_lua_event_handler_lua_texts_ptr(
    &self
  ) -> *const crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_client_game_event_luaeventhandlerluatext {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_TEXTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaThread"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_THREAD_OFFSET: usize = 712;
  #[doc = "source-name: LuaEventHandler.LuaThread"]
  pub unsafe fn base_lua_event_handler_lua_thread_ptr(&self) -> *const *mut crate::native::common::lua::LuaThread {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_THREAD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.Scene"]
  pub const BASE_LUA_EVENT_HANDLER_SCENE_OFFSET: usize = 120;
  #[doc = "source-name: LuaEventHandler.Scene"]
  pub unsafe fn base_lua_event_handler_scene_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.SceneFlags"]
  pub const BASE_LUA_EVENT_HANDLER_SCENE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: LuaEventHandler.SceneFlags"]
  pub unsafe fn base_lua_event_handler_scene_flags_ptr(&self) -> *const crate::native::client::game::event::SceneFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_SCENE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.SceneGameObject"]
  pub const BASE_LUA_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET: usize = 128;
  #[doc = "source-name: LuaEventHandler.SceneGameObject"]
  pub unsafe fn base_lua_event_handler_scene_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: LuaEventHandler.VirtualTable"]
  pub const BASE_LUA_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: LuaEventHandler.VirtualTable"]
  pub unsafe fn base_lua_event_handler_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::lua_event_handler_members::LuaEventHandlerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl QuestEventHandler {
  #[doc = "source-name: ServerRequestCallbackInterface.VirtualTable"]
  pub const BASE_SERVER_REQUEST_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 728;
  #[doc = "source-name: ServerRequestCallbackInterface.VirtualTable"]  pub unsafe fn base_server_request_callback_interface_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::server_request_callback_interface_members::ServerRequestCallbackInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_SERVER_REQUEST_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::QuestEventHandler {
  /// source-name: GetTodoArgs
  /// Generated native callable for GetTodoArgs.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_todo_args_55ce4bd6b2<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    local_player: *mut crate::native::client::game::character::BattleChara,
    idx: u8,
    arg0: *mut u32,
    arg1: *mut u32,
    arg2: *mut u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_55ce4bd6b235>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::character::BattleChara,
        u8,
        *mut u32,
        *mut u32,
        *mut u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, local_player, idx, arg0, arg1, arg2) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::QuestEventHandler {
  /// source-name: IsTodoChecked
  /// Generated native callable for IsTodoChecked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_todo_checked_2080b9957b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    local_player: *mut crate::native::client::game::character::BattleChara,
    idx: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_2080b9957b80>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::game::character::BattleChara,
        u8
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, local_player, idx) });
    }
  }
}