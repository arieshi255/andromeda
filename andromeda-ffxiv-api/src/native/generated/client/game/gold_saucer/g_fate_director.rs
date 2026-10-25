// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GFateDirector {
  pub __storage: [u8; 1968]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: BgmId"]
  pub const BGM_ID_OFFSET: usize = 1940;
  #[doc = "source-name: BgmId"]
  pub unsafe fn bgm_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BGM_ID_OFFSET).cast())
  }
  #[doc = "source-name: BgmId"]
  pub unsafe fn set_bgm_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BGM_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: EndTimestamp"]
  pub const END_TIMESTAMP_OFFSET: usize = 1928;
  #[doc = "source-name: EndTimestamp"]
  pub unsafe fn end_timestamp(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::END_TIMESTAMP_OFFSET).cast())
  }
  #[doc = "source-name: EndTimestamp"]
  pub unsafe fn set_end_timestamp(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::END_TIMESTAMP_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 1956;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> crate::native::client::game::gold_saucer::GFateDirectorFlag {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: crate::native::client::game::gold_saucer::GFateDirectorFlag) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GatePositionType"]
  pub const GATE_POSITION_TYPE_OFFSET: usize = 1951;
  #[doc = "source-name: GatePositionType"]
  pub unsafe fn gate_position_type(&self) -> crate::native::client::game::gold_saucer::GatePositionType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GATE_POSITION_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: GatePositionType"]
  pub unsafe fn set_gate_position_type(&mut self, value: crate::native::client::game::gold_saucer::GatePositionType) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GATE_POSITION_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GateType"]
  pub const GATE_TYPE_OFFSET: usize = 1950;
  #[doc = "source-name: GateType"]
  pub unsafe fn gate_type(&self) -> crate::native::client::game::gold_saucer::GateType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GATE_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: GateType"]
  pub unsafe fn set_gate_type(&mut self, value: crate::native::client::game::gold_saucer::GateType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GATE_TYPE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector"]
  pub const GOLD_SAUCER_DIRECTOR_OFFSET: usize = 0;
  #[doc = "source-name: GoldSaucerDirector"]
  pub unsafe fn gold_saucer_director(&self) -> crate::native::client::game::event::GoldSaucerDirector {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GOLD_SAUCER_DIRECTOR_OFFSET).cast())
  }
  #[doc = "source-name: GoldSaucerDirector"]
  pub unsafe fn set_gold_saucer_director(&mut self, value: crate::native::client::game::event::GoldSaucerDirector) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GOLD_SAUCER_DIRECTOR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: MapMarkerIconId"]
  pub const MAP_MARKER_ICON_ID_OFFSET: usize = 1680;
  #[doc = "source-name: MapMarkerIconId"]
  pub unsafe fn map_marker_icon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_MARKER_ICON_ID_OFFSET).cast())
  }
  #[doc = "source-name: MapMarkerIconId"]
  pub unsafe fn set_map_marker_icon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAP_MARKER_ICON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: MapMarkerLevelId"]
  pub const MAP_MARKER_LEVEL_ID_OFFSET: usize = 1672;
  #[doc = "source-name: MapMarkerLevelId"]
  pub unsafe fn map_marker_level_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_MARKER_LEVEL_ID_OFFSET).cast())
  }
  #[doc = "source-name: MapMarkerLevelId"]
  pub unsafe fn set_map_marker_level_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MAP_MARKER_LEVEL_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: MapMarkerTooltipText"]
  pub const MAP_MARKER_TOOLTIP_TEXT_OFFSET: usize = 1568;
  #[doc = "source-name: MapMarkerTooltipText"]
  pub unsafe fn map_marker_tooltip_text(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_MARKER_TOOLTIP_TEXT_OFFSET).cast())
  }
  #[doc = "source-name: MapMarkerTooltipText"]
  pub unsafe fn set_map_marker_tooltip_text(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MAP_MARKER_TOOLTIP_TEXT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: ScreenImageId1"]
  pub const SCREEN_IMAGE_ID1_OFFSET: usize = 1944;
  #[doc = "source-name: ScreenImageId1"]
  pub unsafe fn screen_image_id1(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_IMAGE_ID1_OFFSET).cast())
  }
  #[doc = "source-name: ScreenImageId1"]
  pub unsafe fn set_screen_image_id1(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCREEN_IMAGE_ID1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: ScreenImageId2"]
  pub const SCREEN_IMAGE_ID2_OFFSET: usize = 1946;
  #[doc = "source-name: ScreenImageId2"]
  pub unsafe fn screen_image_id2(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_IMAGE_ID2_OFFSET).cast())
  }
  #[doc = "source-name: ScreenImageId2"]
  pub unsafe fn set_screen_image_id2(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCREEN_IMAGE_ID2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: ScreenImageId3"]
  pub const SCREEN_IMAGE_ID3_OFFSET: usize = 1948;
  #[doc = "source-name: ScreenImageId3"]
  pub unsafe fn screen_image_id3(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_IMAGE_ID3_OFFSET).cast())
  }
  #[doc = "source-name: ScreenImageId3"]
  pub unsafe fn set_screen_image_id3(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCREEN_IMAGE_ID3_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::gold_saucer::g_fate_director_members::GFateDirectorVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::gold_saucer::g_fate_director_members::GFateDirectorVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: _objectIds"]
  pub const _OBJECT_IDS_OFFSET: usize = 1800;
  #[doc = "source-name: _objectIds"]
  pub unsafe fn _object_ids(&self) -> [u32; 32] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_OBJECT_IDS_OFFSET).cast())
  }
  #[doc = "source-name: _objectIds"]
  pub unsafe fn set__object_ids(&mut self, value: [u32; 32]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_OBJECT_IDS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.ContentFlags"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_CONTENT_FLAGS_OFFSET: usize = 740;
  #[doc = "source-name: GoldSaucerDirector.ContentFlags"]
  pub unsafe fn base_gold_saucer_director_content_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_CONTENT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.ContentId"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_CONTENT_ID_OFFSET: usize = 736;
  #[doc = "source-name: GoldSaucerDirector.ContentId"]
  pub unsafe fn base_gold_saucer_director_content_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_CONTENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.CustomDefineSheet"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_CUSTOM_DEFINE_SHEET_OFFSET: usize = 192;
  #[doc = "source-name: GoldSaucerDirector.CustomDefineSheet"]
  pub unsafe fn base_gold_saucer_director_custom_define_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_CUSTOM_DEFINE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.CustomDefineSheetName"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_CUSTOM_DEFINE_SHEET_NAME_OFFSET: usize = 200;
  #[doc = "source-name: GoldSaucerDirector.CustomDefineSheetName"]
  pub unsafe fn base_gold_saucer_director_custom_define_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_CUSTOM_DEFINE_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.CustomDefineSheetRowCount"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: GoldSaucerDirector.CustomDefineSheetRowCount"]
  pub unsafe fn base_gold_saucer_director_custom_define_sheet_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.CustomDefineSheetWaiter"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_CUSTOM_DEFINE_SHEET_WAITER_OFFSET: usize = 184;
  #[doc = "source-name: GoldSaucerDirector.CustomDefineSheetWaiter"]
  pub unsafe fn base_gold_saucer_director_custom_define_sheet_waiter_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_CUSTOM_DEFINE_SHEET_WAITER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.Director"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_DIRECTOR_OFFSET: usize = 0;
  #[doc = "source-name: GoldSaucerDirector.Director"]
  pub unsafe fn base_gold_saucer_director_director_ptr(&self) -> *const crate::native::client::game::event::Director {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_DIRECTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.DirectorEndTimestamp"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_DIRECTOR_END_TIMESTAMP_OFFSET: usize = 1080;
  #[doc = "source-name: GoldSaucerDirector.DirectorEndTimestamp"]
  pub unsafe fn base_gold_saucer_director_director_end_timestamp_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_DIRECTOR_END_TIMESTAMP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.DirectorStartTimestamp"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_DIRECTOR_START_TIMESTAMP_OFFSET: usize = 1072;
  #[doc = "source-name: GoldSaucerDirector.DirectorStartTimestamp"]
  pub unsafe fn base_gold_saucer_director_director_start_timestamp_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_DIRECTOR_START_TIMESTAMP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.DirectorTodos"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_DIRECTOR_TODOS_OFFSET: usize = 1088;
  #[doc = "source-name: GoldSaucerDirector.DirectorTodos"]
  pub unsafe fn base_gold_saucer_director_director_todos_ptr(
    &self
  ) -> *const crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_directortodo {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_DIRECTOR_TODOS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.EventGameObject"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_EVENT_GAME_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: GoldSaucerDirector.EventGameObject"]
  pub unsafe fn base_gold_saucer_director_event_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_EVENT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.EventHandlerInfo"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_EVENT_HANDLER_INFO_OFFSET: usize = 728;
  #[doc = "source-name: GoldSaucerDirector.EventHandlerInfo"]
  pub unsafe fn base_gold_saucer_director_event_handler_info_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_EVENT_HANDLER_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.EventItemId"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_EVENT_ITEM_ID_OFFSET: usize = 1112;
  #[doc = "source-name: GoldSaucerDirector.EventItemId"]
  pub unsafe fn base_gold_saucer_director_event_item_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_EVENT_ITEM_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.EventObjects"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: GoldSaucerDirector.EventObjects"]  pub unsafe fn base_gold_saucer_director_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.EventParam"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_EVENT_PARAM_OFFSET: usize = 104;
  #[doc = "source-name: GoldSaucerDirector.EventParam"]
  pub unsafe fn base_gold_saucer_director_event_param_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_EVENT_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.EventSceneModule"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_EVENT_SCENE_MODULE_OFFSET: usize = 24;
  #[doc = "source-name: GoldSaucerDirector.EventSceneModule"]
  pub unsafe fn base_gold_saucer_director_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.EventType"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_EVENT_TYPE_OFFSET: usize = 100;
  #[doc = "source-name: GoldSaucerDirector.EventType"]
  pub unsafe fn base_gold_saucer_director_event_type_ptr(
    &self
  ) -> *const crate::native::client::game::event::EventType {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_EVENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.IconId"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_ICON_ID_OFFSET: usize = 92;
  #[doc = "source-name: GoldSaucerDirector.IconId"]
  pub unsafe fn base_gold_saucer_director_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.Info"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_INFO_OFFSET: usize = 32;
  #[doc = "source-name: GoldSaucerDirector.Info"]
  pub unsafe fn base_gold_saucer_director_info_ptr(
    &self
  ) -> *const crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.LuaClass"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_LUA_CLASS_OFFSET: usize = 488;
  #[doc = "source-name: GoldSaucerDirector.LuaClass"]
  pub unsafe fn base_gold_saucer_director_lua_class_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_LUA_CLASS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.LuaKey"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_LUA_KEY_OFFSET: usize = 592;
  #[doc = "source-name: GoldSaucerDirector.LuaKey"]
  pub unsafe fn base_gold_saucer_director_lua_key_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_LUA_KEY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.LuaScriptLoader"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_LUA_SCRIPT_LOADER_OFFSET: usize = 448;
  #[doc = "source-name: GoldSaucerDirector.LuaScriptLoader"]  pub unsafe fn base_gold_saucer_director_lua_script_loader_ptr(&self) -> *const crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler{
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_LUA_SCRIPT_LOADER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.LuaScriptVersion"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_LUA_SCRIPT_VERSION_OFFSET: usize = 720;
  #[doc = "source-name: GoldSaucerDirector.LuaScriptVersion"]
  pub unsafe fn base_gold_saucer_director_lua_script_version_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_LUA_SCRIPT_VERSION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.LuaState"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_LUA_STATE_OFFSET: usize = 440;
  #[doc = "source-name: GoldSaucerDirector.LuaState"]
  pub unsafe fn base_gold_saucer_director_lua_state_ptr(&self) -> *const *mut crate::native::common::lua::LuaState {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_LUA_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.LuaStatus"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_LUA_STATUS_OFFSET: usize = 148;
  #[doc = "source-name: GoldSaucerDirector.LuaStatus"]
  pub unsafe fn base_gold_saucer_director_lua_status_ptr(&self) -> *const crate::native::common::lua::LuaStatus {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_LUA_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.LuaTexts"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_LUA_TEXTS_OFFSET: usize = 696;
  #[doc = "source-name: GoldSaucerDirector.LuaTexts"]
  pub unsafe fn base_gold_saucer_director_lua_texts_ptr(
    &self
  ) -> *const crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_client_game_event_luaeventhandlerluatext {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_LUA_TEXTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.LuaThread"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_LUA_THREAD_OFFSET: usize = 712;
  #[doc = "source-name: GoldSaucerDirector.LuaThread"]
  pub unsafe fn base_gold_saucer_director_lua_thread_ptr(&self) -> *const *mut crate::native::common::lua::LuaThread {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_LUA_THREAD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.Objective"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_OBJECTIVE_OFFSET: usize = 864;
  #[doc = "source-name: GoldSaucerDirector.Objective"]
  pub unsafe fn base_gold_saucer_director_objective_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_OBJECTIVE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.ReliefText"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_RELIEF_TEXT_OFFSET: usize = 968;
  #[doc = "source-name: GoldSaucerDirector.ReliefText"]
  pub unsafe fn base_gold_saucer_director_relief_text_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_RELIEF_TEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.Scene"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_SCENE_OFFSET: usize = 120;
  #[doc = "source-name: GoldSaucerDirector.Scene"]
  pub unsafe fn base_gold_saucer_director_scene_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.SceneFlags"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_SCENE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: GoldSaucerDirector.SceneFlags"]
  pub unsafe fn base_gold_saucer_director_scene_flags_ptr(
    &self
  ) -> *const crate::native::client::game::event::SceneFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_SCENE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.SceneGameObject"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_SCENE_GAME_OBJECT_OFFSET: usize = 128;
  #[doc = "source-name: GoldSaucerDirector.SceneGameObject"]
  pub unsafe fn base_gold_saucer_director_scene_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_SCENE_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.Sequence"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_SEQUENCE_OFFSET: usize = 744;
  #[doc = "source-name: GoldSaucerDirector.Sequence"]
  pub unsafe fn base_gold_saucer_director_sequence_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_SEQUENCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.Title"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_TITLE_OFFSET: usize = 760;
  #[doc = "source-name: GoldSaucerDirector.Title"]
  pub unsafe fn base_gold_saucer_director_title_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_TITLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirector {
  #[doc = "source-name: GoldSaucerDirector.VirtualTable"]
  pub const BASE_GOLD_SAUCER_DIRECTOR_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: GoldSaucerDirector.VirtualTable"]
  pub unsafe fn base_gold_saucer_director_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::gold_saucer_director_members::GoldSaucerDirectorVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_GOLD_SAUCER_DIRECTOR_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GFateDirectorFlag(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirectorFlag {
  #[doc = "source-name: IsFinished"]
  pub const IS_FINISHED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirectorFlag {
  #[doc = "source-name: IsJoined"]
  pub const IS_JOINED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirectorFlag {
  #[doc = "source-name: Unk2"]
  pub const UNK2: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirectorFlag {
  #[doc = "source-name: Unk3"]
  pub const UNK3: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirectorFlag {
  #[doc = "source-name: Unk4"]
  pub const UNK4: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirectorFlag {
  #[doc = "source-name: Unk5"]
  pub const UNK5: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GFateDirectorFlag {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GatePositionType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatePositionType {
  #[doc = "source-name: EventSquare"]
  pub const EVENT_SQUARE: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatePositionType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatePositionType {
  #[doc = "source-name: RoundSquare"]
  pub const ROUND_SQUARE: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatePositionType {
  #[doc = "source-name: TheCactpotBoard"]
  pub const THE_CACTPOT_BOARD: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatePositionType {
  #[doc = "source-name: WonderSquareEast"]
  pub const WONDER_SQUARE_EAST: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatePositionType {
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
pub struct GateType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GateType {
  #[doc = "source-name: AirForceOne"]
  pub const AIR_FORCE_ONE: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GateType {
  #[doc = "source-name: AnyWayTheWindBlows"]
  pub const ANY_WAY_THE_WIND_BLOWS: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GateType {
  #[doc = "source-name: Cliffhanger"]
  pub const CLIFFHANGER: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GateType {
  #[doc = "source-name: LeapOfFaith"]
  pub const LEAP_OF_FAITH: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GateType {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GateType {
  #[doc = "source-name: SkinchangeWeCanBelieveIn"]
  pub const SKINCHANGE_WE_CAN_BELIEVE_IN: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GateType {
  #[doc = "source-name: SliceIsRight"]
  pub const SLICE_IS_RIGHT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GateType {
  #[doc = "source-name: TheTimeOfMyLife"]
  pub const THE_TIME_OF_MY_LIFE: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GateType {
  #[doc = "source-name: VaseOff"]
  pub const VASE_OFF: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GateType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}
