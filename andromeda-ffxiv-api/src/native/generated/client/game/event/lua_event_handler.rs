// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LuaEventHandler {
  pub __storage: [u8; 728]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler"]
  pub const EVENT_HANDLER_OFFSET: usize = 0;
  #[doc = "source-name: EventHandler"]
  pub unsafe fn event_handler(&self) -> crate::native::client::game::event::EventHandler {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: EventHandler"]
  pub unsafe fn set_event_handler(&mut self, value: crate::native::client::game::event::EventHandler) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_HANDLER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: LuaClass"]
  pub const LUA_CLASS_OFFSET: usize = 488;
  #[doc = "source-name: LuaClass"]
  pub unsafe fn lua_class(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LUA_CLASS_OFFSET).cast())
  }
  #[doc = "source-name: LuaClass"]
  pub unsafe fn set_lua_class(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LUA_CLASS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: LuaKey"]
  pub const LUA_KEY_OFFSET: usize = 592;
  #[doc = "source-name: LuaKey"]
  pub unsafe fn lua_key(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LUA_KEY_OFFSET).cast())
  }
  #[doc = "source-name: LuaKey"]
  pub unsafe fn set_lua_key(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LUA_KEY_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: LuaScriptLoader"]
  pub const LUA_SCRIPT_LOADER_OFFSET: usize = 448;
  #[doc = "source-name: LuaScriptLoader"]
  pub unsafe fn lua_script_loader(
    &self
  ) -> crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LUA_SCRIPT_LOADER_OFFSET).cast())
  }
  #[doc = "source-name: LuaScriptLoader"]
  pub unsafe fn set_lua_script_loader(
    &mut self,
    value: crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LUA_SCRIPT_LOADER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: LuaScriptVersion"]
  pub const LUA_SCRIPT_VERSION_OFFSET: usize = 720;
  #[doc = "source-name: LuaScriptVersion"]
  pub unsafe fn lua_script_version(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LUA_SCRIPT_VERSION_OFFSET).cast())
  }
  #[doc = "source-name: LuaScriptVersion"]
  pub unsafe fn set_lua_script_version(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LUA_SCRIPT_VERSION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: LuaState"]
  pub const LUA_STATE_OFFSET: usize = 440;
  #[doc = "source-name: LuaState"]
  pub unsafe fn lua_state(&self) -> *mut crate::native::common::lua::LuaState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LUA_STATE_OFFSET).cast())
  }
  #[doc = "source-name: LuaState"]
  pub unsafe fn set_lua_state(&mut self, value: *mut crate::native::common::lua::LuaState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LUA_STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: LuaTexts"]
  pub const LUA_TEXTS_OFFSET: usize = 696;
  #[doc = "source-name: LuaTexts"]
  pub unsafe fn lua_texts(
    &self
  ) -> crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_client_game_event_luaeventhandlerluatext {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LUA_TEXTS_OFFSET).cast())
  }
  #[doc = "source-name: LuaTexts"]
  pub unsafe fn set_lua_texts(
    &mut self,
    value: crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_client_game_event_luaeventhandlerluatext
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LUA_TEXTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: LuaThread"]
  pub const LUA_THREAD_OFFSET: usize = 712;
  #[doc = "source-name: LuaThread"]
  pub unsafe fn lua_thread(&self) -> *mut crate::native::common::lua::LuaThread {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LUA_THREAD_OFFSET).cast())
  }
  #[doc = "source-name: LuaThread"]
  pub unsafe fn set_lua_thread(&mut self, value: *mut crate::native::common::lua::LuaThread) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LUA_THREAD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::lua_event_handler_members::LuaEventHandlerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::lua_event_handler_members::LuaEventHandlerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheet"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET: usize = 192;
  #[doc = "source-name: EventHandler.CustomDefineSheet"]
  pub unsafe fn base_event_handler_custom_define_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheetName"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET: usize = 200;
  #[doc = "source-name: EventHandler.CustomDefineSheetName"]
  pub unsafe fn base_event_handler_custom_define_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheetRowCount"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: EventHandler.CustomDefineSheetRowCount"]
  pub unsafe fn base_event_handler_custom_define_sheet_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.CustomDefineSheetWaiter"]
  pub const BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET: usize = 184;
  #[doc = "source-name: EventHandler.CustomDefineSheetWaiter"]
  pub unsafe fn base_event_handler_custom_define_sheet_waiter_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.EventGameObject"]
  pub const BASE_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: EventHandler.EventGameObject"]
  pub unsafe fn base_event_handler_event_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.EventObjects"]
  pub const BASE_EVENT_HANDLER_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: EventHandler.EventObjects"]  pub unsafe fn base_event_handler_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.EventParam"]
  pub const BASE_EVENT_HANDLER_EVENT_PARAM_OFFSET: usize = 104;
  #[doc = "source-name: EventHandler.EventParam"]
  pub unsafe fn base_event_handler_event_param_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.EventSceneModule"]
  pub const BASE_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET: usize = 24;
  #[doc = "source-name: EventHandler.EventSceneModule"]
  pub unsafe fn base_event_handler_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.EventType"]
  pub const BASE_EVENT_HANDLER_EVENT_TYPE_OFFSET: usize = 100;
  #[doc = "source-name: EventHandler.EventType"]
  pub unsafe fn base_event_handler_event_type_ptr(&self) -> *const crate::native::client::game::event::EventType {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.EventUnk20"]
  pub const BASE_EVENT_HANDLER_EVENT_UNK20_OFFSET: usize = 108;
  #[doc = "source-name: EventHandler.EventUnk20"]
  pub unsafe fn base_event_handler_event_unk20_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_UNK20_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.IconId"]
  pub const BASE_EVENT_HANDLER_ICON_ID_OFFSET: usize = 92;
  #[doc = "source-name: EventHandler.IconId"]
  pub unsafe fn base_event_handler_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.Info"]
  pub const BASE_EVENT_HANDLER_INFO_OFFSET: usize = 32;
  #[doc = "source-name: EventHandler.Info"]
  pub unsafe fn base_event_handler_info_ptr(&self) -> *const crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.LuaStatus"]
  pub const BASE_EVENT_HANDLER_LUA_STATUS_OFFSET: usize = 148;
  #[doc = "source-name: EventHandler.LuaStatus"]
  pub unsafe fn base_event_handler_lua_status_ptr(&self) -> *const crate::native::common::lua::LuaStatus {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_LUA_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.Scene"]
  pub const BASE_EVENT_HANDLER_SCENE_OFFSET: usize = 120;
  #[doc = "source-name: EventHandler.Scene"]
  pub unsafe fn base_event_handler_scene_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.SceneFlags"]
  pub const BASE_EVENT_HANDLER_SCENE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: EventHandler.SceneFlags"]
  pub unsafe fn base_event_handler_scene_flags_ptr(&self) -> *const crate::native::client::game::event::SceneFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_SCENE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.SceneGameObject"]
  pub const BASE_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET: usize = 128;
  #[doc = "source-name: EventHandler.SceneGameObject"]
  pub unsafe fn base_event_handler_scene_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheet1"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET1_OFFSET: usize = 160;
  #[doc = "source-name: EventHandler.UnkExcelSheet1"]
  pub unsafe fn base_event_handler_unk_excel_sheet1_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheet2"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET2_OFFSET: usize = 176;
  #[doc = "source-name: EventHandler.UnkExcelSheet2"]
  pub unsafe fn base_event_handler_unk_excel_sheet2_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheet4"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET4_OFFSET: usize = 352;
  #[doc = "source-name: EventHandler.UnkExcelSheet4"]
  pub unsafe fn base_event_handler_unk_excel_sheet4_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter1"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER1_OFFSET: usize = 152;
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter1"]
  pub unsafe fn base_event_handler_unk_excel_sheet_waiter1_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter2"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER2_OFFSET: usize = 168;
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter2"]
  pub unsafe fn base_event_handler_unk_excel_sheet_waiter2_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter4"]
  pub const BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER4_OFFSET: usize = 344;
  #[doc = "source-name: EventHandler.UnkExcelSheetWaiter4"]
  pub unsafe fn base_event_handler_unk_excel_sheet_waiter4_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_UNK_EXCEL_SHEET_WAITER4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl LuaEventHandler {
  #[doc = "source-name: EventHandler.VirtualTable"]
  pub const BASE_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: EventHandler.VirtualTable"]
  pub unsafe fn base_event_handler_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::event_handler_members::EventHandlerVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LuaEventHandlerLuaText {
  #[doc = "source-name: Key"]
  pub key: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: Value"]
  pub value: crate::native::client::system::string::Utf8String
}
