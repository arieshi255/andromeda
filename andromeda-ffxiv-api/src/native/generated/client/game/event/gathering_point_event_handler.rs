// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GatheringPointEventHandler {
  pub __storage: [u8; 1096]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler"]
  pub const GATHERING_EVENT_HANDLER_OFFSET: usize = 0;
  #[doc = "source-name: GatheringEventHandler"]
  pub unsafe fn gathering_event_handler(&self) -> crate::native::client::game::event::GatheringEventHandler {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GATHERING_EVENT_HANDLER_OFFSET).cast())
  }
  #[doc = "source-name: GatheringEventHandler"]
  pub unsafe fn set_gathering_event_handler(
    &mut self,
    value: crate::native::client::game::event::GatheringEventHandler
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GATHERING_EVENT_HANDLER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: QuickGatheringEnabled"]
  pub const QUICK_GATHERING_ENABLED_OFFSET: usize = 1093;
  #[doc = "source-name: QuickGatheringEnabled"]
  pub unsafe fn quick_gathering_enabled(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUICK_GATHERING_ENABLED_OFFSET).cast())
  }
  #[doc = "source-name: QuickGatheringEnabled"]
  pub unsafe fn set_quick_gathering_enabled(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::QUICK_GATHERING_ENABLED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::event::gathering_point_event_handler_members::GatheringPointEventHandlerVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::gathering_point_event_handler_members::GatheringPointEventHandlerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.BaseRowId"]
  pub const BASE_GATHERING_EVENT_HANDLER_BASE_ROW_ID_OFFSET: usize = 748;
  #[doc = "source-name: GatheringEventHandler.BaseRowId"]
  pub unsafe fn base_gathering_event_handler_base_row_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_BASE_ROW_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.Count"]
  pub const BASE_GATHERING_EVENT_HANDLER_COUNT_OFFSET: usize = 779;
  #[doc = "source-name: GatheringEventHandler.Count"]
  pub unsafe fn base_gathering_event_handler_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.CustomDefineSheet"]
  pub const BASE_GATHERING_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET: usize = 192;
  #[doc = "source-name: GatheringEventHandler.CustomDefineSheet"]
  pub unsafe fn base_gathering_event_handler_custom_define_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.CustomDefineSheetName"]
  pub const BASE_GATHERING_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET: usize = 200;
  #[doc = "source-name: GatheringEventHandler.CustomDefineSheetName"]
  pub unsafe fn base_gathering_event_handler_custom_define_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.CustomDefineSheetRowCount"]
  pub const BASE_GATHERING_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: GatheringEventHandler.CustomDefineSheetRowCount"]
  pub unsafe fn base_gathering_event_handler_custom_define_sheet_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.CustomDefineSheetWaiter"]
  pub const BASE_GATHERING_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET: usize = 184;
  #[doc = "source-name: GatheringEventHandler.CustomDefineSheetWaiter"]
  pub unsafe fn base_gathering_event_handler_custom_define_sheet_waiter_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_CUSTOM_DEFINE_SHEET_WAITER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.EventGameObject"]
  pub const BASE_GATHERING_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: GatheringEventHandler.EventGameObject"]
  pub unsafe fn base_gathering_event_handler_event_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_EVENT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.EventHandler"]
  pub const BASE_GATHERING_EVENT_HANDLER_EVENT_HANDLER_OFFSET: usize = 0;
  #[doc = "source-name: GatheringEventHandler.EventHandler"]
  pub unsafe fn base_gathering_event_handler_event_handler_ptr(
    &self
  ) -> *const crate::native::client::game::event::EventHandler {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_EVENT_HANDLER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.EventObjects"]
  pub const BASE_GATHERING_EVENT_HANDLER_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: GatheringEventHandler.EventObjects"]  pub unsafe fn base_gathering_event_handler_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.EventParam"]
  pub const BASE_GATHERING_EVENT_HANDLER_EVENT_PARAM_OFFSET: usize = 104;
  #[doc = "source-name: GatheringEventHandler.EventParam"]
  pub unsafe fn base_gathering_event_handler_event_param_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_EVENT_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.EventSceneModule"]
  pub const BASE_GATHERING_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET: usize = 24;
  #[doc = "source-name: GatheringEventHandler.EventSceneModule"]
  pub unsafe fn base_gathering_event_handler_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.EventType"]
  pub const BASE_GATHERING_EVENT_HANDLER_EVENT_TYPE_OFFSET: usize = 100;
  #[doc = "source-name: GatheringEventHandler.EventType"]
  pub unsafe fn base_gathering_event_handler_event_type_ptr(
    &self
  ) -> *const crate::native::client::game::event::EventType {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_EVENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.Flags"]
  pub const BASE_GATHERING_EVENT_HANDLER_FLAGS_OFFSET: usize = 784;
  #[doc = "source-name: GatheringEventHandler.Flags"]
  pub unsafe fn base_gathering_event_handler_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.GatheringLevel"]
  pub const BASE_GATHERING_EVENT_HANDLER_GATHERING_LEVEL_OFFSET: usize = 777;
  #[doc = "source-name: GatheringEventHandler.GatheringLevel"]
  pub unsafe fn base_gathering_event_handler_gathering_level_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_GATHERING_LEVEL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.GatheringPointBonus0"]
  pub const BASE_GATHERING_EVENT_HANDLER_GATHERING_POINT_BONUS0_OFFSET: usize = 752;
  #[doc = "source-name: GatheringEventHandler.GatheringPointBonus0"]
  pub unsafe fn base_gathering_event_handler_gathering_point_bonus0_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_GATHERING_POINT_BONUS0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.GatheringPointBonus1"]
  pub const BASE_GATHERING_EVENT_HANDLER_GATHERING_POINT_BONUS1_OFFSET: usize = 754;
  #[doc = "source-name: GatheringEventHandler.GatheringPointBonus1"]
  pub unsafe fn base_gathering_event_handler_gathering_point_bonus1_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_GATHERING_POINT_BONUS1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.GatheringSubCategory"]
  pub const BASE_GATHERING_EVENT_HANDLER_GATHERING_SUB_CATEGORY_OFFSET: usize = 782;
  #[doc = "source-name: GatheringEventHandler.GatheringSubCategory"]
  pub unsafe fn base_gathering_event_handler_gathering_sub_category_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_GATHERING_SUB_CATEGORY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.GatheringType"]
  pub const BASE_GATHERING_EVENT_HANDLER_GATHERING_TYPE_OFFSET: usize = 774;
  #[doc = "source-name: GatheringEventHandler.GatheringType"]
  pub unsafe fn base_gathering_event_handler_gathering_type_ptr(
    &self
  ) -> *const crate::native::client::game::event::GatheringType {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_GATHERING_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.Icon"]
  pub const BASE_GATHERING_EVENT_HANDLER_ICON_OFFSET: usize = 712;
  #[doc = "source-name: GatheringEventHandler.Icon"]
  pub unsafe fn base_gathering_event_handler_icon_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_ICON_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.IconId"]
  pub const BASE_GATHERING_EVENT_HANDLER_ICON_ID_OFFSET: usize = 92;
  #[doc = "source-name: GatheringEventHandler.IconId"]
  pub unsafe fn base_gathering_event_handler_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.Info"]
  pub const BASE_GATHERING_EVENT_HANDLER_INFO_OFFSET: usize = 32;
  #[doc = "source-name: GatheringEventHandler.Info"]
  pub unsafe fn base_gathering_event_handler_info_ptr(
    &self
  ) -> *const crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.LuaStatus"]
  pub const BASE_GATHERING_EVENT_HANDLER_LUA_STATUS_OFFSET: usize = 148;
  #[doc = "source-name: GatheringEventHandler.LuaStatus"]
  pub unsafe fn base_gathering_event_handler_lua_status_ptr(&self) -> *const crate::native::common::lua::LuaStatus {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_LUA_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.RemainingCount"]
  pub const BASE_GATHERING_EVENT_HANDLER_REMAINING_COUNT_OFFSET: usize = 778;
  #[doc = "source-name: GatheringEventHandler.RemainingCount"]
  pub unsafe fn base_gathering_event_handler_remaining_count_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_REMAINING_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.RowId"]
  pub const BASE_GATHERING_EVENT_HANDLER_ROW_ID_OFFSET: usize = 744;
  #[doc = "source-name: GatheringEventHandler.RowId"]
  pub unsafe fn base_gathering_event_handler_row_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_ROW_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.Scene"]
  pub const BASE_GATHERING_EVENT_HANDLER_SCENE_OFFSET: usize = 120;
  #[doc = "source-name: GatheringEventHandler.Scene"]
  pub unsafe fn base_gathering_event_handler_scene_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.SceneFlags"]
  pub const BASE_GATHERING_EVENT_HANDLER_SCENE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: GatheringEventHandler.SceneFlags"]
  pub unsafe fn base_gathering_event_handler_scene_flags_ptr(
    &self
  ) -> *const crate::native::client::game::event::SceneFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_SCENE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.SceneGameObject"]
  pub const BASE_GATHERING_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET: usize = 128;
  #[doc = "source-name: GatheringEventHandler.SceneGameObject"]
  pub unsafe fn base_gathering_event_handler_scene_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_SCENE_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.Type"]
  pub const BASE_GATHERING_EVENT_HANDLER_TYPE__OFFSET: usize = 775;
  #[doc = "source-name: GatheringEventHandler.Type"]
  pub unsafe fn base_gathering_event_handler_type__ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_TYPE__OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.Unknown0"]
  pub const BASE_GATHERING_EVENT_HANDLER_UNKNOWN0_OFFSET: usize = 776;
  #[doc = "source-name: GatheringEventHandler.Unknown0"]
  pub unsafe fn base_gathering_event_handler_unknown0_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_UNKNOWN0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.Unknown1"]
  pub const BASE_GATHERING_EVENT_HANDLER_UNKNOWN1_OFFSET: usize = 785;
  #[doc = "source-name: GatheringEventHandler.Unknown1"]
  pub unsafe fn base_gathering_event_handler_unknown1_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_UNKNOWN1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringPointEventHandler {
  #[doc = "source-name: GatheringEventHandler.VirtualTable"]
  pub const BASE_GATHERING_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: GatheringEventHandler.VirtualTable"]
  pub unsafe fn base_gathering_event_handler_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::gathering_event_handler_members::GatheringEventHandlerVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_GATHERING_EVENT_HANDLER_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
