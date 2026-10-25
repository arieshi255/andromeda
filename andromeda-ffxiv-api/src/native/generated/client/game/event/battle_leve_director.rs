// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct BattleLeveDirector {
  pub __storage: [u8; 1680]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector"]
  pub const LEVE_DIRECTOR_OFFSET: usize = 0;
  #[doc = "source-name: LeveDirector"]
  pub unsafe fn leve_director(&self) -> crate::native::client::game::event::LeveDirector {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVE_DIRECTOR_OFFSET).cast())
  }
  #[doc = "source-name: LeveDirector"]
  pub unsafe fn set_leve_director(&mut self, value: crate::native::client::game::event::LeveDirector) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LEVE_DIRECTOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: RecommendedLevel"]
  pub const RECOMMENDED_LEVEL_OFFSET: usize = 1648;
  #[doc = "source-name: RecommendedLevel"]
  pub unsafe fn recommended_level(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RECOMMENDED_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: RecommendedLevel"]
  pub unsafe fn set_recommended_level(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RECOMMENDED_LEVEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: Rule"]
  pub const RULE_OFFSET: usize = 1624;
  #[doc = "source-name: Rule"]
  pub unsafe fn rule(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RULE_OFFSET).cast())
  }
  #[doc = "source-name: Rule"]
  pub unsafe fn set_rule(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RULE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: Variant"]
  pub const VARIANT_OFFSET: usize = 1638;
  #[doc = "source-name: Variant"]
  pub unsafe fn variant(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VARIANT_OFFSET).cast())
  }
  #[doc = "source-name: Variant"]
  pub unsafe fn set_variant(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VARIANT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::battle_leve_director_members::BattleLeveDirectorVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::battle_leve_director_members::BattleLeveDirectorVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: _help"]
  pub const _HELP_OFFSET: usize = 1634;
  #[doc = "source-name: _help"]
  pub unsafe fn _help(&self) -> [u16; 2] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_HELP_OFFSET).cast())
  }
  #[doc = "source-name: _help"]
  pub unsafe fn set__help(&mut self, value: [u16; 2]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_HELP_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: _leveData"]
  pub const _LEVE_DATA_OFFSET: usize = 1232;
  #[doc = "source-name: _leveData"]
  pub unsafe fn _leve_data(
    &self
  ) -> [crate::native::client::game::event::battle_leve_director_members::LeveDataStruct; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LEVE_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _leveData"]
  pub unsafe fn set__leve_data(
    &mut self,
    value: [crate::native::client::game::event::battle_leve_director_members::LeveDataStruct; 8]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_LEVE_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: _objectiveIds"]
  pub const _OBJECTIVE_IDS_OFFSET: usize = 1628;
  #[doc = "source-name: _objectiveIds"]
  pub unsafe fn _objective_ids(&self) -> [u16; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_OBJECTIVE_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _objectiveIds"]
  pub unsafe fn set__objective_ids(&mut self, value: [u16; 3]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_OBJECTIVE_IDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: _time"]
  pub const _TIME_OFFSET: usize = 1216;
  #[doc = "source-name: _time"]
  pub unsafe fn _time(&self) -> [u16; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TIME_OFFSET).cast())
  }
  #[doc = "source-name: _time"]
  pub unsafe fn set__time(&mut self, value: [u16; 8]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_TIME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: _toDoSequence"]
  pub const _TO_DO_SEQUENCE_OFFSET: usize = 1616;
  #[doc = "source-name: _toDoSequence"]
  pub unsafe fn _to_do_sequence(&self) -> [u8; 8] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TO_DO_SEQUENCE_OFFSET).cast())
  }
  #[doc = "source-name: _toDoSequence"]
  pub unsafe fn set__to_do_sequence(&mut self, value: [u8; 8]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TO_DO_SEQUENCE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.ClassJobLevel"]
  pub const BASE_LEVE_DIRECTOR_CLASS_JOB_LEVEL_OFFSET: usize = 1136;
  #[doc = "source-name: LeveDirector.ClassJobLevel"]
  pub unsafe fn base_leve_director_class_job_level_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_CLASS_JOB_LEVEL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.ContentFlags"]
  pub const BASE_LEVE_DIRECTOR_CONTENT_FLAGS_OFFSET: usize = 740;
  #[doc = "source-name: LeveDirector.ContentFlags"]
  pub unsafe fn base_leve_director_content_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_CONTENT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.ContentId"]
  pub const BASE_LEVE_DIRECTOR_CONTENT_ID_OFFSET: usize = 736;
  #[doc = "source-name: LeveDirector.ContentId"]
  pub unsafe fn base_leve_director_content_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_CONTENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.CustomDefineSheet"]
  pub const BASE_LEVE_DIRECTOR_CUSTOM_DEFINE_SHEET_OFFSET: usize = 192;
  #[doc = "source-name: LeveDirector.CustomDefineSheet"]
  pub unsafe fn base_leve_director_custom_define_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_CUSTOM_DEFINE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.CustomDefineSheetName"]
  pub const BASE_LEVE_DIRECTOR_CUSTOM_DEFINE_SHEET_NAME_OFFSET: usize = 200;
  #[doc = "source-name: LeveDirector.CustomDefineSheetName"]
  pub unsafe fn base_leve_director_custom_define_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_CUSTOM_DEFINE_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.CustomDefineSheetRowCount"]
  pub const BASE_LEVE_DIRECTOR_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: LeveDirector.CustomDefineSheetRowCount"]
  pub unsafe fn base_leve_director_custom_define_sheet_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.CustomDefineSheetWaiter"]
  pub const BASE_LEVE_DIRECTOR_CUSTOM_DEFINE_SHEET_WAITER_OFFSET: usize = 184;
  #[doc = "source-name: LeveDirector.CustomDefineSheetWaiter"]
  pub unsafe fn base_leve_director_custom_define_sheet_waiter_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_CUSTOM_DEFINE_SHEET_WAITER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.Director"]
  pub const BASE_LEVE_DIRECTOR_DIRECTOR_OFFSET: usize = 0;
  #[doc = "source-name: LeveDirector.Director"]
  pub unsafe fn base_leve_director_director_ptr(&self) -> *const crate::native::client::game::event::Director {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_DIRECTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.DirectorEndTimestamp"]
  pub const BASE_LEVE_DIRECTOR_DIRECTOR_END_TIMESTAMP_OFFSET: usize = 1080;
  #[doc = "source-name: LeveDirector.DirectorEndTimestamp"]
  pub unsafe fn base_leve_director_director_end_timestamp_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_DIRECTOR_END_TIMESTAMP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.DirectorStartTimestamp"]
  pub const BASE_LEVE_DIRECTOR_DIRECTOR_START_TIMESTAMP_OFFSET: usize = 1072;
  #[doc = "source-name: LeveDirector.DirectorStartTimestamp"]
  pub unsafe fn base_leve_director_director_start_timestamp_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_DIRECTOR_START_TIMESTAMP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.DirectorTodos"]
  pub const BASE_LEVE_DIRECTOR_DIRECTOR_TODOS_OFFSET: usize = 1088;
  #[doc = "source-name: LeveDirector.DirectorTodos"]
  pub unsafe fn base_leve_director_director_todos_ptr(
    &self
  ) -> *const crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_directortodo {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_DIRECTOR_TODOS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.EventGameObject"]
  pub const BASE_LEVE_DIRECTOR_EVENT_GAME_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: LeveDirector.EventGameObject"]
  pub unsafe fn base_leve_director_event_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_EVENT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.EventHandlerInfo"]
  pub const BASE_LEVE_DIRECTOR_EVENT_HANDLER_INFO_OFFSET: usize = 728;
  #[doc = "source-name: LeveDirector.EventHandlerInfo"]
  pub unsafe fn base_leve_director_event_handler_info_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_EVENT_HANDLER_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.EventItemId"]
  pub const BASE_LEVE_DIRECTOR_EVENT_ITEM_ID_OFFSET: usize = 1112;
  #[doc = "source-name: LeveDirector.EventItemId"]
  pub unsafe fn base_leve_director_event_item_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_EVENT_ITEM_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.EventObjects"]
  pub const BASE_LEVE_DIRECTOR_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: LeveDirector.EventObjects"]  pub unsafe fn base_leve_director_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.EventParam"]
  pub const BASE_LEVE_DIRECTOR_EVENT_PARAM_OFFSET: usize = 104;
  #[doc = "source-name: LeveDirector.EventParam"]
  pub unsafe fn base_leve_director_event_param_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_EVENT_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.EventSceneModule"]
  pub const BASE_LEVE_DIRECTOR_EVENT_SCENE_MODULE_OFFSET: usize = 24;
  #[doc = "source-name: LeveDirector.EventSceneModule"]
  pub unsafe fn base_leve_director_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.EventType"]
  pub const BASE_LEVE_DIRECTOR_EVENT_TYPE_OFFSET: usize = 100;
  #[doc = "source-name: LeveDirector.EventType"]
  pub unsafe fn base_leve_director_event_type_ptr(&self) -> *const crate::native::client::game::event::EventType {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_EVENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.IconCityState"]
  pub const BASE_LEVE_DIRECTOR_ICON_CITY_STATE_OFFSET: usize = 1132;
  #[doc = "source-name: LeveDirector.IconCityState"]
  pub unsafe fn base_leve_director_icon_city_state_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_ICON_CITY_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.IconId"]
  pub const BASE_LEVE_DIRECTOR_ICON_ID_OFFSET: usize = 92;
  #[doc = "source-name: LeveDirector.IconId"]
  pub unsafe fn base_leve_director_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.IconVfx"]
  pub const BASE_LEVE_DIRECTOR_ICON_VFX_OFFSET: usize = 1124;
  #[doc = "source-name: LeveDirector.IconVfx"]
  pub unsafe fn base_leve_director_icon_vfx_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_ICON_VFX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.IconVfxFrame"]
  pub const BASE_LEVE_DIRECTOR_ICON_VFX_FRAME_OFFSET: usize = 1128;
  #[doc = "source-name: LeveDirector.IconVfxFrame"]
  pub unsafe fn base_leve_director_icon_vfx_frame_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_ICON_VFX_FRAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.Info"]
  pub const BASE_LEVE_DIRECTOR_INFO_OFFSET: usize = 32;
  #[doc = "source-name: LeveDirector.Info"]
  pub unsafe fn base_leve_director_info_ptr(&self) -> *const crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.LeveId"]
  pub const BASE_LEVE_DIRECTOR_LEVE_ID_OFFSET: usize = 1120;
  #[doc = "source-name: LeveDirector.LeveId"]
  pub unsafe fn base_leve_director_leve_id_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_LEVE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.LeveVfxFrameId"]
  pub const BASE_LEVE_DIRECTOR_LEVE_VFX_FRAME_ID_OFFSET: usize = 1152;
  #[doc = "source-name: LeveDirector.LeveVfxFrameId"]
  pub unsafe fn base_leve_director_leve_vfx_frame_id_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_LEVE_VFX_FRAME_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.LeveVfxId"]
  pub const BASE_LEVE_DIRECTOR_LEVE_VFX_ID_OFFSET: usize = 1148;
  #[doc = "source-name: LeveDirector.LeveVfxId"]
  pub unsafe fn base_leve_director_leve_vfx_id_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_LEVE_VFX_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.LuaClass"]
  pub const BASE_LEVE_DIRECTOR_LUA_CLASS_OFFSET: usize = 488;
  #[doc = "source-name: LeveDirector.LuaClass"]
  pub unsafe fn base_leve_director_lua_class_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_LUA_CLASS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.LuaKey"]
  pub const BASE_LEVE_DIRECTOR_LUA_KEY_OFFSET: usize = 592;
  #[doc = "source-name: LeveDirector.LuaKey"]
  pub unsafe fn base_leve_director_lua_key_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_LUA_KEY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.LuaScriptLoader"]
  pub const BASE_LEVE_DIRECTOR_LUA_SCRIPT_LOADER_OFFSET: usize = 448;
  #[doc = "source-name: LeveDirector.LuaScriptLoader"]  pub unsafe fn base_leve_director_lua_script_loader_ptr(&self) -> *const crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler{
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_LUA_SCRIPT_LOADER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.LuaScriptVersion"]
  pub const BASE_LEVE_DIRECTOR_LUA_SCRIPT_VERSION_OFFSET: usize = 720;
  #[doc = "source-name: LeveDirector.LuaScriptVersion"]
  pub unsafe fn base_leve_director_lua_script_version_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_LUA_SCRIPT_VERSION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.LuaState"]
  pub const BASE_LEVE_DIRECTOR_LUA_STATE_OFFSET: usize = 440;
  #[doc = "source-name: LeveDirector.LuaState"]
  pub unsafe fn base_leve_director_lua_state_ptr(&self) -> *const *mut crate::native::common::lua::LuaState {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_LUA_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.LuaStatus"]
  pub const BASE_LEVE_DIRECTOR_LUA_STATUS_OFFSET: usize = 148;
  #[doc = "source-name: LeveDirector.LuaStatus"]
  pub unsafe fn base_leve_director_lua_status_ptr(&self) -> *const crate::native::common::lua::LuaStatus {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_LUA_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.LuaTexts"]
  pub const BASE_LEVE_DIRECTOR_LUA_TEXTS_OFFSET: usize = 696;
  #[doc = "source-name: LeveDirector.LuaTexts"]
  pub unsafe fn base_leve_director_lua_texts_ptr(
    &self
  ) -> *const crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_client_game_event_luaeventhandlerluatext {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_LUA_TEXTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.LuaThread"]
  pub const BASE_LEVE_DIRECTOR_LUA_THREAD_OFFSET: usize = 712;
  #[doc = "source-name: LeveDirector.LuaThread"]
  pub unsafe fn base_leve_director_lua_thread_ptr(&self) -> *const *mut crate::native::common::lua::LuaThread {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_LUA_THREAD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.MaxDifficulty"]
  pub const BASE_LEVE_DIRECTOR_MAX_DIFFICULTY_OFFSET: usize = 1144;
  #[doc = "source-name: LeveDirector.MaxDifficulty"]
  pub unsafe fn base_leve_director_max_difficulty_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_MAX_DIFFICULTY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.Objective"]
  pub const BASE_LEVE_DIRECTOR_OBJECTIVE_OFFSET: usize = 864;
  #[doc = "source-name: LeveDirector.Objective"]
  pub unsafe fn base_leve_director_objective_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_OBJECTIVE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.ReliefText"]
  pub const BASE_LEVE_DIRECTOR_RELIEF_TEXT_OFFSET: usize = 968;
  #[doc = "source-name: LeveDirector.ReliefText"]
  pub unsafe fn base_leve_director_relief_text_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_RELIEF_TEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.Scene"]
  pub const BASE_LEVE_DIRECTOR_SCENE_OFFSET: usize = 120;
  #[doc = "source-name: LeveDirector.Scene"]
  pub unsafe fn base_leve_director_scene_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.SceneFlags"]
  pub const BASE_LEVE_DIRECTOR_SCENE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: LeveDirector.SceneFlags"]
  pub unsafe fn base_leve_director_scene_flags_ptr(&self) -> *const crate::native::client::game::event::SceneFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_SCENE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.SceneGameObject"]
  pub const BASE_LEVE_DIRECTOR_SCENE_GAME_OBJECT_OFFSET: usize = 128;
  #[doc = "source-name: LeveDirector.SceneGameObject"]
  pub unsafe fn base_leve_director_scene_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_SCENE_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.Sequence"]
  pub const BASE_LEVE_DIRECTOR_SEQUENCE_OFFSET: usize = 744;
  #[doc = "source-name: LeveDirector.Sequence"]
  pub unsafe fn base_leve_director_sequence_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_SEQUENCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.Title"]
  pub const BASE_LEVE_DIRECTOR_TITLE_OFFSET: usize = 760;
  #[doc = "source-name: LeveDirector.Title"]
  pub unsafe fn base_leve_director_title_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_TITLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl BattleLeveDirector {
  #[doc = "source-name: LeveDirector.VirtualTable"]
  pub const BASE_LEVE_DIRECTOR_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: LeveDirector.VirtualTable"]
  pub unsafe fn base_leve_director_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::leve_director_members::LeveDirectorVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_LEVE_DIRECTOR_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
