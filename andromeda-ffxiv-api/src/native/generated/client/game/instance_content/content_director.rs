// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ContentDirector {
  pub __storage: [u8; 3376]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentDirector {
  #[doc = "source-name: ContentTimeLeft"]
  pub const CONTENT_TIME_LEFT_OFFSET: usize = 3312;
  #[doc = "source-name: ContentTimeLeft"]
  pub unsafe fn content_time_left(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_TIME_LEFT_OFFSET).cast())
  }
  #[doc = "source-name: ContentTimeLeft"]
  pub unsafe fn set_content_time_left(&mut self, value: f32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTENT_TIME_LEFT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentDirector {
  #[doc = "source-name: ContentTypeRowId"]
  pub const CONTENT_TYPE_ROW_ID_OFFSET: usize = 1254;
  #[doc = "source-name: ContentTypeRowId"]
  pub unsafe fn content_type_row_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_TYPE_ROW_ID_OFFSET).cast())
  }
  #[doc = "source-name: ContentTypeRowId"]
  pub unsafe fn set_content_type_row_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTENT_TYPE_ROW_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentDirector {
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
impl ContentDirector {
  #[doc = "source-name: DutyActionManager"]
  pub const DUTY_ACTION_MANAGER_OFFSET: usize = 1320;
  #[doc = "source-name: DutyActionManager"]
  pub unsafe fn duty_action_manager(&self) -> crate::native::client::game::DutyActionManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DUTY_ACTION_MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: DutyActionManager"]
  pub unsafe fn set_duty_action_manager(&mut self, value: crate::native::client::game::DutyActionManager) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DUTY_ACTION_MANAGER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentDirector {
  #[doc = "source-name: DynamicEvents"]
  pub const DYNAMIC_EVENTS_OFFSET: usize = 3224;
  #[doc = "source-name: DynamicEvents"]
  pub unsafe fn dynamic_events(&self) -> *mut crate::native::client::game::instance_content::DynamicEventContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DYNAMIC_EVENTS_OFFSET).cast())
  }
  #[doc = "source-name: DynamicEvents"]
  pub unsafe fn set_dynamic_events(
    &mut self,
    value: *mut crate::native::client::game::instance_content::DynamicEventContainer
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DYNAMIC_EVENTS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentDirector {
  #[doc = "source-name: InstanceContentTextRowCount"]
  pub const INSTANCE_CONTENT_TEXT_ROW_COUNT_OFFSET: usize = 3328;
  #[doc = "source-name: InstanceContentTextRowCount"]
  pub unsafe fn instance_content_text_row_count(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INSTANCE_CONTENT_TEXT_ROW_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InstanceContentTextRowCount"]
  pub unsafe fn set_instance_content_text_row_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INSTANCE_CONTENT_TEXT_ROW_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentDirector {
  #[doc = "source-name: InstanceContentTextStartRowId"]
  pub const INSTANCE_CONTENT_TEXT_START_ROW_ID_OFFSET: usize = 3324;
  #[doc = "source-name: InstanceContentTextStartRowId"]
  pub unsafe fn instance_content_text_start_row_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::INSTANCE_CONTENT_TEXT_START_ROW_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: InstanceContentTextStartRowId"]
  pub unsafe fn set_instance_content_text_start_row_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INSTANCE_CONTENT_TEXT_START_ROW_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentDirector {
  #[doc = "source-name: InstanceContentTexts"]
  pub const INSTANCE_CONTENT_TEXTS_OFFSET: usize = 3208;
  #[doc = "source-name: InstanceContentTexts"]
  pub unsafe fn instance_content_texts(&self) -> *mut crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INSTANCE_CONTENT_TEXTS_OFFSET).cast())
  }
  #[doc = "source-name: InstanceContentTexts"]
  pub unsafe fn set_instance_content_texts(&mut self, value: *mut crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::INSTANCE_CONTENT_TEXTS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentDirector {
  #[doc = "source-name: MapEffects"]
  pub const MAP_EFFECTS_OFFSET: usize = 3216;
  #[doc = "source-name: MapEffects"]
  pub unsafe fn map_effects(
    &self
  ) -> *mut crate::native::client::game::instance_content::content_director_members::MapEffectList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_EFFECTS_OFFSET).cast())
  }
  #[doc = "source-name: MapEffects"]
  pub unsafe fn set_map_effects(
    &mut self,
    value: *mut crate::native::client::game::instance_content::content_director_members::MapEffectList
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAP_EFFECTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentDirector {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::instance_content::content_director_members::ContentDirectorVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::instance_content::content_director_members::ContentDirectorVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
  #[doc = "source-name: Director.EventObjects"]
  pub const BASE_DIRECTOR_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: Director.EventObjects"]  pub unsafe fn base_director_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
  #[doc = "source-name: Director.LuaScriptLoader"]
  pub const BASE_DIRECTOR_LUA_SCRIPT_LOADER_OFFSET: usize = 448;
  #[doc = "source-name: Director.LuaScriptLoader"]  pub unsafe fn base_director_lua_script_loader_ptr(&self) -> *const crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler{
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR_LUA_SCRIPT_LOADER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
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
impl ContentDirector {
  #[doc = "source-name: Director._unionData"]
  pub const BASE_DIRECTOR__UNION_DATA_OFFSET: usize = 746;
  #[doc = "source-name: Director._unionData"]
  pub unsafe fn base_director__union_data_ptr(&self) -> *const [u8; 12] {
    (self as *const Self as *const u8)
      .add(Self::BASE_DIRECTOR__UNION_DATA_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::ContentDirector {
  /// source-name: ApplyMapEffect
  /// Generated native callable for ApplyMapEffect.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn apply_map_effect_bd76001550<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32,
    state: u16,
    timeline_index: u16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_bd7600155097>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u16, u16) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, state, timeline_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::ContentDirector {
  /// source-name: GetContentTimeMax
  /// Generated native callable for GetContentTimeMax.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_content_time_max_8ea48129d4<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8ea48129d412>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::ContentDirector {
  /// source-name: GetCurrentLevel
  /// Generated native callable for GetCurrentLevel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_current_level_122b3eabcd<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_122b3eabcddd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::ContentDirector {
  /// source-name: GetInstanceContentText
  /// Generated native callable for GetInstanceContentText.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_instance_content_text_1e5691c93e<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    row_id: u32
  ) -> Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_1e5691c93e2f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32
      )
        -> *mut crate::native::client::system::string::Utf8String =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, row_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::ContentDirector {
  /// source-name: GetMaxLevel
  /// Generated native callable for GetMaxLevel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_max_level_f3ea41f926<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f3ea41f926f2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::ContentDirector {
  /// source-name: LoadInstanceContentTexts
  /// Generated native callable for LoadInstanceContentTexts.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_instance_content_texts_a2ef85fb97<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    start_row_id: u32,
    row_count: u32
  ) -> Result<*mut core::ffi::c_void, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a2ef85fb9798>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32) -> *mut core::ffi::c_void =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, start_row_id, row_count) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::ContentDirector {
  /// source-name: PlayMapEffectTimeline
  /// Generated native callable for PlayMapEffectTimeline.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn play_map_effect_timeline_15ebbca9bf<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u32,
    timeline_index: u16
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_15ebbca9bf56>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u16) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, timeline_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::ContentDirector {
  /// source-name: ProcessCommonDirectorUpdate
  /// Generated native callable for ProcessCommonDirectorUpdate.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn process_common_director_update_a2bfbb7120<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    category: u32,
    arg1: u32,
    arg2: u32,
    arg3: u32,
    arg4: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a2bfbb712005>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32, u32, u32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, category, arg1, arg2, arg3, arg4) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::ContentDirector {
  /// source-name: ProcessDirectorSpecificDirectorUpdate
  /// Generated native callable for ProcessDirectorSpecificDirectorUpdate.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn process_director_specific_director_update_4742bd4c39<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    category: u32,
    parameters: *mut u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4742bd4c39f6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, *mut u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, category, parameters) });
    }
  }
}