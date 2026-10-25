// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LeveDirector {
  pub __storage: [u8; 1200]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: ClassJobLevel"]
  pub const CLASS_JOB_LEVEL_OFFSET: usize = 1136;
  #[doc = "source-name: ClassJobLevel"]
  pub unsafe fn class_job_level(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLASS_JOB_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: ClassJobLevel"]
  pub unsafe fn set_class_job_level(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CLASS_JOB_LEVEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director"]
  pub const DIRECTOR_OFFSET: usize = 0;
  #[doc = "source-name: Director"]
  pub unsafe fn director(&self) -> crate::native::client::game::event::Director {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIRECTOR_OFFSET).cast())
  }
  #[doc = "source-name: Director"]
  pub unsafe fn set_director(&mut self, value: crate::native::client::game::event::Director) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DIRECTOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: IconCityState"]
  pub const ICON_CITY_STATE_OFFSET: usize = 1132;
  #[doc = "source-name: IconCityState"]
  pub unsafe fn icon_city_state(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ICON_CITY_STATE_OFFSET).cast())
  }
  #[doc = "source-name: IconCityState"]
  pub unsafe fn set_icon_city_state(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ICON_CITY_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: IconVfx"]
  pub const ICON_VFX_OFFSET: usize = 1124;
  #[doc = "source-name: IconVfx"]
  pub unsafe fn icon_vfx(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ICON_VFX_OFFSET).cast())
  }
  #[doc = "source-name: IconVfx"]
  pub unsafe fn set_icon_vfx(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ICON_VFX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: IconVfxFrame"]
  pub const ICON_VFX_FRAME_OFFSET: usize = 1128;
  #[doc = "source-name: IconVfxFrame"]
  pub unsafe fn icon_vfx_frame(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ICON_VFX_FRAME_OFFSET).cast())
  }
  #[doc = "source-name: IconVfxFrame"]
  pub unsafe fn set_icon_vfx_frame(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ICON_VFX_FRAME_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: LeveId"]
  pub const LEVE_ID_OFFSET: usize = 1120;
  #[doc = "source-name: LeveId"]
  pub unsafe fn leve_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVE_ID_OFFSET).cast())
  }
  #[doc = "source-name: LeveId"]
  pub unsafe fn set_leve_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEVE_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: LeveVfxFrameId"]
  pub const LEVE_VFX_FRAME_ID_OFFSET: usize = 1152;
  #[doc = "source-name: LeveVfxFrameId"]
  pub unsafe fn leve_vfx_frame_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVE_VFX_FRAME_ID_OFFSET).cast())
  }
  #[doc = "source-name: LeveVfxFrameId"]
  pub unsafe fn set_leve_vfx_frame_id(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LEVE_VFX_FRAME_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: LeveVfxId"]
  pub const LEVE_VFX_ID_OFFSET: usize = 1148;
  #[doc = "source-name: LeveVfxId"]
  pub unsafe fn leve_vfx_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LEVE_VFX_ID_OFFSET).cast())
  }
  #[doc = "source-name: LeveVfxId"]
  pub unsafe fn set_leve_vfx_id(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LEVE_VFX_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: MaxDifficulty"]
  pub const MAX_DIFFICULTY_OFFSET: usize = 1144;
  #[doc = "source-name: MaxDifficulty"]
  pub unsafe fn max_difficulty(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAX_DIFFICULTY_OFFSET).cast())
  }
  #[doc = "source-name: MaxDifficulty"]
  pub unsafe fn set_max_difficulty(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAX_DIFFICULTY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::leve_director_members::LeveDirectorVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::leve_director_members::LeveDirectorVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.ContentFlags"]
  pub const BASE_DIRECTOR_CONTENT_FLAGS_OFFSET: usize = 740;
  #[doc = "source-name: Director.ContentFlags"]
  pub unsafe fn base_director_content_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_CONTENT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.ContentId"]
  pub const BASE_DIRECTOR_CONTENT_ID_OFFSET: usize = 736;
  #[doc = "source-name: Director.ContentId"]
  pub unsafe fn base_director_content_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_CONTENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.CustomDefineSheet"]
  pub const BASE_DIRECTOR_CUSTOM_DEFINE_SHEET_OFFSET: usize = 192;
  #[doc = "source-name: Director.CustomDefineSheet"]
  pub unsafe fn base_director_custom_define_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_CUSTOM_DEFINE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.CustomDefineSheetName"]
  pub const BASE_DIRECTOR_CUSTOM_DEFINE_SHEET_NAME_OFFSET: usize = 200;
  #[doc = "source-name: Director.CustomDefineSheetName"]
  pub unsafe fn base_director_custom_define_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_CUSTOM_DEFINE_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.CustomDefineSheetRowCount"]
  pub const BASE_DIRECTOR_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: Director.CustomDefineSheetRowCount"]
  pub unsafe fn base_director_custom_define_sheet_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.CustomDefineSheetWaiter"]
  pub const BASE_DIRECTOR_CUSTOM_DEFINE_SHEET_WAITER_OFFSET: usize = 184;
  #[doc = "source-name: Director.CustomDefineSheetWaiter"]
  pub unsafe fn base_director_custom_define_sheet_waiter_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_CUSTOM_DEFINE_SHEET_WAITER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.DirectorEndTimestamp"]
  pub const BASE_DIRECTOR_DIRECTOR_END_TIMESTAMP_OFFSET: usize = 1080;
  #[doc = "source-name: Director.DirectorEndTimestamp"]
  pub unsafe fn base_director_director_end_timestamp_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_DIRECTOR_END_TIMESTAMP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.DirectorStartTimestamp"]
  pub const BASE_DIRECTOR_DIRECTOR_START_TIMESTAMP_OFFSET: usize = 1072;
  #[doc = "source-name: Director.DirectorStartTimestamp"]
  pub unsafe fn base_director_director_start_timestamp_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_DIRECTOR_START_TIMESTAMP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.DirectorTodos"]
  pub const BASE_DIRECTOR_DIRECTOR_TODOS_OFFSET: usize = 1088;
  #[doc = "source-name: Director.DirectorTodos"]
  pub unsafe fn base_director_director_todos_ptr(
    &self
  ) -> *const crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_directortodo {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_DIRECTOR_TODOS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.EventGameObject"]
  pub const BASE_DIRECTOR_EVENT_GAME_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: Director.EventGameObject"]
  pub unsafe fn base_director_event_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_EVENT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.EventHandlerInfo"]
  pub const BASE_DIRECTOR_EVENT_HANDLER_INFO_OFFSET: usize = 728;
  #[doc = "source-name: Director.EventHandlerInfo"]
  pub unsafe fn base_director_event_handler_info_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_EVENT_HANDLER_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.EventItemId"]
  pub const BASE_DIRECTOR_EVENT_ITEM_ID_OFFSET: usize = 1112;
  #[doc = "source-name: Director.EventItemId"]
  pub unsafe fn base_director_event_item_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_EVENT_ITEM_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.EventObjects"]
  pub const BASE_DIRECTOR_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: Director.EventObjects"]  pub unsafe fn base_director_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.EventParam"]
  pub const BASE_DIRECTOR_EVENT_PARAM_OFFSET: usize = 104;
  #[doc = "source-name: Director.EventParam"]
  pub unsafe fn base_director_event_param_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_EVENT_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.EventSceneModule"]
  pub const BASE_DIRECTOR_EVENT_SCENE_MODULE_OFFSET: usize = 24;
  #[doc = "source-name: Director.EventSceneModule"]
  pub unsafe fn base_director_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.EventType"]
  pub const BASE_DIRECTOR_EVENT_TYPE_OFFSET: usize = 100;
  #[doc = "source-name: Director.EventType"]
  pub unsafe fn base_director_event_type_ptr(&self) -> *const crate::native::client::game::event::EventType {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_EVENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.IconId"]
  pub const BASE_DIRECTOR_ICON_ID_OFFSET: usize = 92;
  #[doc = "source-name: Director.IconId"]
  pub unsafe fn base_director_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.Info"]
  pub const BASE_DIRECTOR_INFO_OFFSET: usize = 32;
  #[doc = "source-name: Director.Info"]
  pub unsafe fn base_director_info_ptr(&self) -> *const crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.LuaClass"]
  pub const BASE_DIRECTOR_LUA_CLASS_OFFSET: usize = 488;
  #[doc = "source-name: Director.LuaClass"]
  pub unsafe fn base_director_lua_class_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_LUA_CLASS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.LuaEventHandler"]
  pub const BASE_DIRECTOR_LUA_EVENT_HANDLER_OFFSET: usize = 0;
  #[doc = "source-name: Director.LuaEventHandler"]
  pub unsafe fn base_director_lua_event_handler_ptr(
    &self
  ) -> *const crate::native::client::game::event::LuaEventHandler {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_LUA_EVENT_HANDLER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.LuaKey"]
  pub const BASE_DIRECTOR_LUA_KEY_OFFSET: usize = 592;
  #[doc = "source-name: Director.LuaKey"]
  pub unsafe fn base_director_lua_key_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_LUA_KEY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.LuaScriptLoader"]
  pub const BASE_DIRECTOR_LUA_SCRIPT_LOADER_OFFSET: usize = 448;
  #[doc = "source-name: Director.LuaScriptLoader"]  pub unsafe fn base_director_lua_script_loader_ptr(&self) -> *const crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler{
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_LUA_SCRIPT_LOADER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.LuaScriptVersion"]
  pub const BASE_DIRECTOR_LUA_SCRIPT_VERSION_OFFSET: usize = 720;
  #[doc = "source-name: Director.LuaScriptVersion"]
  pub unsafe fn base_director_lua_script_version_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_LUA_SCRIPT_VERSION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.LuaState"]
  pub const BASE_DIRECTOR_LUA_STATE_OFFSET: usize = 440;
  #[doc = "source-name: Director.LuaState"]
  pub unsafe fn base_director_lua_state_ptr(&self) -> *const *mut crate::native::common::lua::LuaState {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_LUA_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.LuaStatus"]
  pub const BASE_DIRECTOR_LUA_STATUS_OFFSET: usize = 148;
  #[doc = "source-name: Director.LuaStatus"]
  pub unsafe fn base_director_lua_status_ptr(&self) -> *const crate::native::common::lua::LuaStatus {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_LUA_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.LuaTexts"]
  pub const BASE_DIRECTOR_LUA_TEXTS_OFFSET: usize = 696;
  #[doc = "source-name: Director.LuaTexts"]
  pub unsafe fn base_director_lua_texts_ptr(
    &self
  ) -> *const crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_client_game_event_luaeventhandlerluatext {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_LUA_TEXTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.LuaThread"]
  pub const BASE_DIRECTOR_LUA_THREAD_OFFSET: usize = 712;
  #[doc = "source-name: Director.LuaThread"]
  pub unsafe fn base_director_lua_thread_ptr(&self) -> *const *mut crate::native::common::lua::LuaThread {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_LUA_THREAD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.Objective"]
  pub const BASE_DIRECTOR_OBJECTIVE_OFFSET: usize = 864;
  #[doc = "source-name: Director.Objective"]
  pub unsafe fn base_director_objective_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_OBJECTIVE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.ReliefText"]
  pub const BASE_DIRECTOR_RELIEF_TEXT_OFFSET: usize = 968;
  #[doc = "source-name: Director.ReliefText"]
  pub unsafe fn base_director_relief_text_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_RELIEF_TEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.Scene"]
  pub const BASE_DIRECTOR_SCENE_OFFSET: usize = 120;
  #[doc = "source-name: Director.Scene"]
  pub unsafe fn base_director_scene_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.SceneFlags"]
  pub const BASE_DIRECTOR_SCENE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: Director.SceneFlags"]
  pub unsafe fn base_director_scene_flags_ptr(&self) -> *const crate::native::client::game::event::SceneFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_SCENE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.SceneGameObject"]
  pub const BASE_DIRECTOR_SCENE_GAME_OBJECT_OFFSET: usize = 128;
  #[doc = "source-name: Director.SceneGameObject"]
  pub unsafe fn base_director_scene_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_SCENE_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.Sequence"]
  pub const BASE_DIRECTOR_SEQUENCE_OFFSET: usize = 744;
  #[doc = "source-name: Director.Sequence"]
  pub unsafe fn base_director_sequence_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_SEQUENCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.Title"]
  pub const BASE_DIRECTOR_TITLE_OFFSET: usize = 760;
  #[doc = "source-name: Director.Title"]
  pub unsafe fn base_director_title_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_TITLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.Unk2E9"]
  pub const BASE_DIRECTOR_UNK2E9_OFFSET: usize = 745;
  #[doc = "source-name: Director.Unk2E9"]
  pub unsafe fn base_director_unk2e9_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_UNK2E9_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director.VirtualTable"]
  pub const BASE_DIRECTOR_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Director.VirtualTable"]
  pub unsafe fn base_director_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::director_members::DirectorVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LeveDirector {
  #[doc = "source-name: Director._unionData"]
  pub const BASE_DIRECTOR__UNION_DATA_OFFSET: usize = 746;
  #[doc = "source-name: Director._unionData"]
  pub unsafe fn base_director__union_data_ptr(&self) -> *const [u8; 12] {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR__UNION_DATA_OFFSET)
      .cast()
  }
}
