// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct IdleCameraEventHandler {
  pub __storage: [u8; 1128]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler"]
  pub const CUSTOM_TALK_RESIDENT_EVENT_HANDLER_OFFSET: usize = 0;
  #[doc = "source-name: CustomTalkResidentEventHandler"]
  pub unsafe fn custom_talk_resident_event_handler(
    &self
  ) -> crate::native::client::game::event::CustomTalkResidentEventHandler {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CUSTOM_TALK_RESIDENT_EVENT_HANDLER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CustomTalkResidentEventHandler"]
  pub unsafe fn set_custom_talk_resident_event_handler(
    &mut self,
    value: crate::native::client::game::event::CustomTalkResidentEventHandler
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CUSTOM_TALK_RESIDENT_EVENT_HANDLER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::idle_camera_event_handler_members::IdleCameraEventHandlerVirtualTable
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::idle_camera_event_handler_members::IdleCameraEventHandlerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.CustomDefineSheet"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET: usize = 192;
  #[doc = "source-name: CustomTalkResidentEventHandler.CustomDefineSheet"]
  pub unsafe fn base_custom_talk_resident_event_handler_custom_define_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.CustomDefineSheetName"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET: usize = 200;
  #[doc = "source-name: CustomTalkResidentEventHandler.CustomDefineSheetName"]
  pub unsafe fn base_custom_talk_resident_event_handler_custom_define_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.CustomDefineSheetRowCount"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: CustomTalkResidentEventHandler.CustomDefineSheetRowCount"]
  pub unsafe fn base_custom_talk_resident_event_handler_custom_define_sheet_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.CustomDefineSheetWaiter"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET: usize = 184;
  #[doc = "source-name: CustomTalkResidentEventHandler.CustomDefineSheetWaiter"]
  pub unsafe fn base_custom_talk_resident_event_handler_custom_define_sheet_waiter_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.EventGameObject"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: CustomTalkResidentEventHandler.EventGameObject"]
  pub unsafe fn base_custom_talk_resident_event_handler_event_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.EventObjects"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: CustomTalkResidentEventHandler.EventObjects"]  pub unsafe fn base_custom_talk_resident_event_handler_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.EventParam"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_EVENT_PARAM_OFFSET: usize = 104;
  #[doc = "source-name: CustomTalkResidentEventHandler.EventParam"]
  pub unsafe fn base_custom_talk_resident_event_handler_event_param_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_EVENT_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.EventSceneModule"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET: usize = 24;
  #[doc = "source-name: CustomTalkResidentEventHandler.EventSceneModule"]
  pub unsafe fn base_custom_talk_resident_event_handler_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.EventType"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_EVENT_TYPE_OFFSET: usize = 100;
  #[doc = "source-name: CustomTalkResidentEventHandler.EventType"]
  pub unsafe fn base_custom_talk_resident_event_handler_event_type_ptr(
    &self
  ) -> *const crate::native::client::game::event::EventType {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_EVENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.IconId"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_ICON_ID_OFFSET: usize = 92;
  #[doc = "source-name: CustomTalkResidentEventHandler.IconId"]
  pub unsafe fn base_custom_talk_resident_event_handler_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.Info"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_INFO_OFFSET: usize = 32;
  #[doc = "source-name: CustomTalkResidentEventHandler.Info"]
  pub unsafe fn base_custom_talk_resident_event_handler_info_ptr(
    &self
  ) -> *const crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaClass"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_CLASS_OFFSET: usize = 488;
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaClass"]
  pub unsafe fn base_custom_talk_resident_event_handler_lua_class_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_CLASS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaEventHandler"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_EVENT_HANDLER_OFFSET: usize = 0;
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaEventHandler"]
  pub unsafe fn base_custom_talk_resident_event_handler_lua_event_handler_ptr(
    &self
  ) -> *const crate::native::client::game::event::LuaEventHandler {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_EVENT_HANDLER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaKey"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_KEY_OFFSET: usize = 592;
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaKey"]
  pub unsafe fn base_custom_talk_resident_event_handler_lua_key_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_KEY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaScriptLoader"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_SCRIPT_LOADER_OFFSET: usize = 448;
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaScriptLoader"]  pub unsafe fn base_custom_talk_resident_event_handler_lua_script_loader_ptr(&self) -> *const crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler{
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_SCRIPT_LOADER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaScriptVersion"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_SCRIPT_VERSION_OFFSET: usize = 720;
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaScriptVersion"]
  pub unsafe fn base_custom_talk_resident_event_handler_lua_script_version_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_SCRIPT_VERSION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaState"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_STATE_OFFSET: usize = 440;
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaState"]
  pub unsafe fn base_custom_talk_resident_event_handler_lua_state_ptr(
    &self
  ) -> *const *mut crate::native::common::lua::LuaState {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaStatus"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_STATUS_OFFSET: usize = 148;
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaStatus"]
  pub unsafe fn base_custom_talk_resident_event_handler_lua_status_ptr(
    &self
  ) -> *const crate::native::common::lua::LuaStatus {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaTexts"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_TEXTS_OFFSET: usize = 696;
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaTexts"]
  pub unsafe fn base_custom_talk_resident_event_handler_lua_texts_ptr(
    &self
  ) -> *const crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_client_game_event_luaeventhandlerluatext {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_TEXTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaThread"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_THREAD_OFFSET: usize = 712;
  #[doc = "source-name: CustomTalkResidentEventHandler.LuaThread"]
  pub unsafe fn base_custom_talk_resident_event_handler_lua_thread_ptr(
    &self
  ) -> *const *mut crate::native::common::lua::LuaThread {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_LUA_THREAD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.Scene"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_SCENE_OFFSET: usize = 120;
  #[doc = "source-name: CustomTalkResidentEventHandler.Scene"]
  pub unsafe fn base_custom_talk_resident_event_handler_scene_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.SceneFlags"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_SCENE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: CustomTalkResidentEventHandler.SceneFlags"]
  pub unsafe fn base_custom_talk_resident_event_handler_scene_flags_ptr(
    &self
  ) -> *const crate::native::client::game::event::SceneFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_SCENE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.SceneGameObject"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET: usize = 128;
  #[doc = "source-name: CustomTalkResidentEventHandler.SceneGameObject"]
  pub unsafe fn base_custom_talk_resident_event_handler_scene_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl IdleCameraEventHandler {
  #[doc = "source-name: CustomTalkResidentEventHandler.VirtualTable"]
  pub const BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: CustomTalkResidentEventHandler.VirtualTable"]  pub unsafe fn base_custom_talk_resident_event_handler_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::event::custom_talk_resident_event_handler_members::CustomTalkResidentEventHandlerVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_CUSTOM_TALK_RESIDENT_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
