// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct WarpEventHandler {
  pub __storage: [u8; 1256]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: ClassLevel"]
  pub const CLASS_LEVEL_OFFSET: usize = 1234;
  #[doc = "source-name: ClassLevel"]
  pub unsafe fn class_level(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: ClassLevel"]
  pub unsafe fn set_class_level(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CLASS_LEVEL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: CompleteParam"]
  pub const COMPLETE_PARAM_OFFSET: usize = 1236;
  #[doc = "source-name: CompleteParam"]
  pub unsafe fn complete_param(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPLETE_PARAM_OFFSET).cast())
  }
  #[doc = "source-name: CompleteParam"]
  pub unsafe fn set_complete_param(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPLETE_PARAM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: ConditionFailEvent"]
  pub const CONDITION_FAIL_EVENT_OFFSET: usize = 896;
  #[doc = "source-name: ConditionFailEvent"]
  pub unsafe fn condition_fail_event(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONDITION_FAIL_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: ConditionFailEvent"]
  pub unsafe fn set_condition_fail_event(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONDITION_FAIL_EVENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: ConditionSuccessEvent"]
  pub const CONDITION_SUCCESS_EVENT_OFFSET: usize = 892;
  #[doc = "source-name: ConditionSuccessEvent"]
  pub unsafe fn condition_success_event(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONDITION_SUCCESS_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: ConditionSuccessEvent"]
  pub unsafe fn set_condition_success_event(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONDITION_SUCCESS_EVENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: ConfirmEvent"]
  pub const CONFIRM_EVENT_OFFSET: usize = 900;
  #[doc = "source-name: ConfirmEvent"]
  pub unsafe fn confirm_event(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONFIRM_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: ConfirmEvent"]
  pub unsafe fn set_confirm_event(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONFIRM_EVENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: EndCutscene"]
  pub const END_CUTSCENE_OFFSET: usize = 906;
  #[doc = "source-name: EndCutscene"]
  pub unsafe fn end_cutscene(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::END_CUTSCENE_OFFSET).cast())
  }
  #[doc = "source-name: EndCutscene"]
  pub unsafe fn set_end_cutscene(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::END_CUTSCENE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: Gil"]
  pub const GIL_OFFSET: usize = 1232;
  #[doc = "source-name: Gil"]
  pub unsafe fn gil(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GIL_OFFSET).cast())
  }
  #[doc = "source-name: Gil"]
  pub unsafe fn set_gil(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GIL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: HasCustomWarpName"]
  pub const HAS_CUSTOM_WARP_NAME_OFFSET: usize = 888;
  #[doc = "source-name: HasCustomWarpName"]
  pub unsafe fn has_custom_warp_name(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAS_CUSTOM_WARP_NAME_OFFSET).cast())
  }
  #[doc = "source-name: HasCustomWarpName"]
  pub unsafe fn set_has_custom_warp_name(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HAS_CUSTOM_WARP_NAME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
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
impl WarpEventHandler {
  #[doc = "source-name: PopRange"]
  pub const POP_RANGE_OFFSET: usize = 736;
  #[doc = "source-name: PopRange"]
  pub unsafe fn pop_range(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POP_RANGE_OFFSET).cast())
  }
  #[doc = "source-name: PopRange"]
  pub unsafe fn set_pop_range(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POP_RANGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: QuestReward"]
  pub const QUEST_REWARD_OFFSET: usize = 1248;
  #[doc = "source-name: QuestReward"]
  pub unsafe fn quest_reward(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUEST_REWARD_OFFSET).cast())
  }
  #[doc = "source-name: QuestReward"]
  pub unsafe fn set_quest_reward(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUEST_REWARD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: Question"]
  pub const QUESTION_OFFSET: usize = 920;
  #[doc = "source-name: Question"]
  pub unsafe fn question(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUESTION_OFFSET).cast())
  }
  #[doc = "source-name: Question"]
  pub unsafe fn set_question(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::QUESTION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: RequiredQuest1"]
  pub const REQUIRED_QUEST1_OFFSET: usize = 1238;
  #[doc = "source-name: RequiredQuest1"]
  pub unsafe fn required_quest1(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUIRED_QUEST1_OFFSET).cast())
  }
  #[doc = "source-name: RequiredQuest1"]
  pub unsafe fn set_required_quest1(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REQUIRED_QUEST1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: RequiredQuest2"]
  pub const REQUIRED_QUEST2_OFFSET: usize = 1240;
  #[doc = "source-name: RequiredQuest2"]
  pub unsafe fn required_quest2(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUIRED_QUEST2_OFFSET).cast())
  }
  #[doc = "source-name: RequiredQuest2"]
  pub unsafe fn set_required_quest2(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REQUIRED_QUEST2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: RequiredQuest3"]
  pub const REQUIRED_QUEST3_OFFSET: usize = 1242;
  #[doc = "source-name: RequiredQuest3"]
  pub unsafe fn required_quest3(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUIRED_QUEST3_OFFSET).cast())
  }
  #[doc = "source-name: RequiredQuest3"]
  pub unsafe fn set_required_quest3(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REQUIRED_QUEST3_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: RequiredQuest4"]
  pub const REQUIRED_QUEST4_OFFSET: usize = 1244;
  #[doc = "source-name: RequiredQuest4"]
  pub unsafe fn required_quest4(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUIRED_QUEST4_OFFSET).cast())
  }
  #[doc = "source-name: RequiredQuest4"]
  pub unsafe fn set_required_quest4(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REQUIRED_QUEST4_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: ResponseNo"]
  pub const RESPONSE_NO_OFFSET: usize = 1128;
  #[doc = "source-name: ResponseNo"]
  pub unsafe fn response_no(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESPONSE_NO_OFFSET).cast())
  }
  #[doc = "source-name: ResponseNo"]
  pub unsafe fn set_response_no(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RESPONSE_NO_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: ResponseYes"]
  pub const RESPONSE_YES_OFFSET: usize = 1024;
  #[doc = "source-name: ResponseYes"]
  pub unsafe fn response_yes(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESPONSE_YES_OFFSET).cast())
  }
  #[doc = "source-name: ResponseYes"]
  pub unsafe fn set_response_yes(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RESPONSE_YES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: Sheet"]
  pub const SHEET_OFFSET: usize = 856;
  #[doc = "source-name: Sheet"]
  pub unsafe fn sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_OFFSET).cast())
  }
  #[doc = "source-name: Sheet"]
  pub unsafe fn set_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHEET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: SheetWaiter"]
  pub const SHEET_WAITER_OFFSET: usize = 864;
  #[doc = "source-name: SheetWaiter"]
  pub unsafe fn sheet_waiter(&self) -> *mut crate::native::common::component::excel::ExcelSheetWaiter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHEET_WAITER_OFFSET).cast())
  }
  #[doc = "source-name: SheetWaiter"]
  pub unsafe fn set_sheet_waiter(&mut self, value: *mut crate::native::common::component::excel::ExcelSheetWaiter) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHEET_WAITER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: StartCutscene"]
  pub const START_CUTSCENE_OFFSET: usize = 904;
  #[doc = "source-name: StartCutscene"]
  pub unsafe fn start_cutscene(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::START_CUTSCENE_OFFSET).cast())
  }
  #[doc = "source-name: StartCutscene"]
  pub unsafe fn set_start_cutscene(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::START_CUTSCENE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: TerritoryType"]
  pub const TERRITORY_TYPE_OFFSET: usize = 740;
  #[doc = "source-name: TerritoryType"]
  pub unsafe fn territory_type(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TERRITORY_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: TerritoryType"]
  pub unsafe fn set_territory_type(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TERRITORY_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: Title"]
  pub const TITLE_OFFSET: usize = 752;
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
impl WarpEventHandler {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::warp_event_handler_members::WarpEventHandlerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::warp_event_handler_members::WarpEventHandlerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: WarpCanSkipCutscene"]
  pub const WARP_CAN_SKIP_CUTSCENE_OFFSET: usize = 908;
  #[doc = "source-name: WarpCanSkipCutscene"]
  pub unsafe fn warp_can_skip_cutscene(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WARP_CAN_SKIP_CUTSCENE_OFFSET).cast())
  }
  #[doc = "source-name: WarpCanSkipCutscene"]
  pub unsafe fn set_warp_can_skip_cutscene(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WARP_CAN_SKIP_CUTSCENE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: WarpCondition"]
  pub const WARP_CONDITION_OFFSET: usize = 744;
  #[doc = "source-name: WarpCondition"]
  pub unsafe fn warp_condition(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WARP_CONDITION_OFFSET).cast())
  }
  #[doc = "source-name: WarpCondition"]
  pub unsafe fn set_warp_condition(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WARP_CONDITION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: WarpId"]
  pub const WARP_ID_OFFSET: usize = 728;
  #[doc = "source-name: WarpId"]
  pub unsafe fn warp_id(&self) -> *mut crate::native::client::game::event::EventHandlerInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WARP_ID_OFFSET).cast())
  }
  #[doc = "source-name: WarpId"]
  pub unsafe fn set_warp_id(&mut self, value: *mut crate::native::client::game::event::EventHandlerInfo) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WARP_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: WarpLogic"]
  pub const WARP_LOGIC_OFFSET: usize = 742;
  #[doc = "source-name: WarpLogic"]
  pub unsafe fn warp_logic(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WARP_LOGIC_OFFSET).cast())
  }
  #[doc = "source-name: WarpLogic"]
  pub unsafe fn set_warp_logic(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WARP_LOGIC_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: WarpLogicCanSkipCutscene"]
  pub const WARP_LOGIC_CAN_SKIP_CUTSCENE_OFFSET: usize = 1252;
  #[doc = "source-name: WarpLogicCanSkipCutscene"]
  pub unsafe fn warp_logic_can_skip_cutscene(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WARP_LOGIC_CAN_SKIP_CUTSCENE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WarpLogicCanSkipCutscene"]
  pub unsafe fn set_warp_logic_can_skip_cutscene(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WARP_LOGIC_CAN_SKIP_CUTSCENE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: WarpLogicIconId"]
  pub const WARP_LOGIC_ICON_ID_OFFSET: usize = 912;
  #[doc = "source-name: WarpLogicIconId"]
  pub unsafe fn warp_logic_icon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WARP_LOGIC_ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: WarpLogicIconId"]
  pub unsafe fn set_warp_logic_icon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WARP_LOGIC_ICON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
  #[doc = "source-name: WarpParams"]
  pub const WARP_PARAMS_OFFSET: usize = 872;
  #[doc = "source-name: WarpParams"]
  pub unsafe fn warp_params(
    &self
  ) -> crate::native::std::StdMap__ffxivclientstructs_ffxiv_client_system_string_utf8string__uint {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WARP_PARAMS_OFFSET).cast())
  }
  #[doc = "source-name: WarpParams"]
  pub unsafe fn set_warp_params(
    &mut self,
    value: crate::native::std::StdMap__ffxivclientstructs_ffxiv_client_system_string_utf8string__uint
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WARP_PARAMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
  #[doc = "source-name: LuaEventHandler.EventObjects"]
  pub const BASE_LUA_EVENT_HANDLER_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: LuaEventHandler.EventObjects"]  pub unsafe fn base_lua_event_handler_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
  #[doc = "source-name: LuaEventHandler.LuaScriptLoader"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_SCRIPT_LOADER_OFFSET: usize = 448;
  #[doc = "source-name: LuaEventHandler.LuaScriptLoader"]  pub unsafe fn base_lua_event_handler_lua_script_loader_ptr(&self) -> *const crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler{
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_SCRIPT_LOADER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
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
impl WarpEventHandler {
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
