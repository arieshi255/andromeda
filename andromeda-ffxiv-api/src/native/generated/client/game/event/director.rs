// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Director {
  pub __storage: [u8; 1120]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Director {
  #[doc = "source-name: ContentFlags"]
  pub const CONTENT_FLAGS_OFFSET: usize = 740;
  #[doc = "source-name: ContentFlags"]
  pub unsafe fn content_flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: ContentFlags"]
  pub unsafe fn set_content_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTENT_FLAGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Director {
  #[doc = "source-name: ContentId"]
  pub const CONTENT_ID_OFFSET: usize = 736;
  #[doc = "source-name: ContentId"]
  pub unsafe fn content_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: ContentId"]
  pub unsafe fn set_content_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CONTENT_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Director {
  #[doc = "source-name: DirectorEndTimestamp"]
  pub const DIRECTOR_END_TIMESTAMP_OFFSET: usize = 1080;
  #[doc = "source-name: DirectorEndTimestamp"]
  pub unsafe fn director_end_timestamp(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIRECTOR_END_TIMESTAMP_OFFSET).cast())
  }
  #[doc = "source-name: DirectorEndTimestamp"]
  pub unsafe fn set_director_end_timestamp(&mut self, value: i64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DIRECTOR_END_TIMESTAMP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Director {
  #[doc = "source-name: DirectorStartTimestamp"]
  pub const DIRECTOR_START_TIMESTAMP_OFFSET: usize = 1072;
  #[doc = "source-name: DirectorStartTimestamp"]
  pub unsafe fn director_start_timestamp(&self) -> i64 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DIRECTOR_START_TIMESTAMP_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DirectorStartTimestamp"]
  pub unsafe fn set_director_start_timestamp(&mut self, value: i64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DIRECTOR_START_TIMESTAMP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Director {
  #[doc = "source-name: DirectorTodos"]
  pub const DIRECTOR_TODOS_OFFSET: usize = 1088;
  #[doc = "source-name: DirectorTodos"]
  pub unsafe fn director_todos(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_directortodo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIRECTOR_TODOS_OFFSET).cast())
  }
  #[doc = "source-name: DirectorTodos"]
  pub unsafe fn set_director_todos(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_directortodo
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DIRECTOR_TODOS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Director {
  #[doc = "source-name: EventHandlerInfo"]
  pub const EVENT_HANDLER_INFO_OFFSET: usize = 728;
  #[doc = "source-name: EventHandlerInfo"]
  pub unsafe fn event_handler_info(&self) -> *mut crate::native::client::game::event::EventHandlerInfo {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_HANDLER_INFO_OFFSET).cast())
  }
  #[doc = "source-name: EventHandlerInfo"]
  pub unsafe fn set_event_handler_info(&mut self, value: *mut crate::native::client::game::event::EventHandlerInfo) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_HANDLER_INFO_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Director {
  #[doc = "source-name: EventItemId"]
  pub const EVENT_ITEM_ID_OFFSET: usize = 1112;
  #[doc = "source-name: EventItemId"]
  pub unsafe fn event_item_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_ITEM_ID_OFFSET).cast())
  }
  #[doc = "source-name: EventItemId"]
  pub unsafe fn set_event_item_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_ITEM_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Director {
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
impl Director {
  #[doc = "source-name: Objective"]
  pub const OBJECTIVE_OFFSET: usize = 864;
  #[doc = "source-name: Objective"]
  pub unsafe fn objective(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECTIVE_OFFSET).cast())
  }
  #[doc = "source-name: Objective"]
  pub unsafe fn set_objective(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECTIVE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Director {
  #[doc = "source-name: ReliefText"]
  pub const RELIEF_TEXT_OFFSET: usize = 968;
  #[doc = "source-name: ReliefText"]
  pub unsafe fn relief_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RELIEF_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: ReliefText"]
  pub unsafe fn set_relief_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::RELIEF_TEXT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Director {
  #[doc = "source-name: Sequence"]
  pub const SEQUENCE_OFFSET: usize = 744;
  #[doc = "source-name: Sequence"]
  pub unsafe fn sequence(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEQUENCE_OFFSET).cast())
  }
  #[doc = "source-name: Sequence"]
  pub unsafe fn set_sequence(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SEQUENCE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Director {
  #[doc = "source-name: Title"]
  pub const TITLE_OFFSET: usize = 760;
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
impl Director {
  #[doc = "source-name: Unk2E9"]
  pub const UNK2E9_OFFSET: usize = 745;
  #[doc = "source-name: Unk2E9"]
  pub unsafe fn unk2e9(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK2E9_OFFSET).cast())
  }
  #[doc = "source-name: Unk2E9"]
  pub unsafe fn set_unk2e9(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK2E9_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Director {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::director_members::DirectorVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::director_members::DirectorVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Director {
  #[doc = "source-name: _unionData"]
  pub const _UNION_DATA_OFFSET: usize = 746;
  #[doc = "source-name: _unionData"]
  pub unsafe fn _union_data(&self) -> [u8; 12] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNION_DATA_OFFSET).cast())
  }
  #[doc = "source-name: _unionData"]
  pub unsafe fn set__union_data(&mut self, value: [u8; 12]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UNION_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Director {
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
impl Director {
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
impl Director {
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
impl Director {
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
impl Director {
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
impl Director {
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
impl Director {
  #[doc = "source-name: LuaEventHandler.EventObjects"]
  pub const BASE_LUA_EVENT_HANDLER_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: LuaEventHandler.EventObjects"]  pub unsafe fn base_lua_event_handler_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Director {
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
impl Director {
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
impl Director {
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
impl Director {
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
impl Director {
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
impl Director {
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
impl Director {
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
impl Director {
  #[doc = "source-name: LuaEventHandler.LuaScriptLoader"]
  pub const BASE_LUA_EVENT_HANDLER_LUA_SCRIPT_LOADER_OFFSET: usize = 448;
  #[doc = "source-name: LuaEventHandler.LuaScriptLoader"]  pub unsafe fn base_lua_event_handler_lua_script_loader_ptr(&self) -> *const crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler{
    (self as *const Self as *const u8)
      .add(Self::BASE_LUA_EVENT_HANDLER_LUA_SCRIPT_LOADER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Director {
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
impl Director {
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
impl Director {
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
impl Director {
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
impl Director {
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
impl Director {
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
impl Director {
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
impl Director {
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
impl Director {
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
impl crate::native::client::game::event::Director {
  /// source-name: PopulateMapMarkers
  /// Generated native callable for PopulateMapMarkers.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn populate_map_markers_33a37025e8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    territory_type_id: u16,
    marker_vector: *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_mapmarkerdata
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_33a37025e896>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u16,
        *mut crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_ui_mapmarkerdata
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          territory_type_id,
          marker_vector
        )
      });
    }
  }
}