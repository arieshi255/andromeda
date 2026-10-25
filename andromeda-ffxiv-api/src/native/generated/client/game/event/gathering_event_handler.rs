// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GatheringEventHandler {
  pub __storage: [u8; 1064]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
  #[doc = "source-name: BaseRowId"]
  pub const BASE_ROW_ID_OFFSET: usize = 748;
  #[doc = "source-name: BaseRowId"]
  pub unsafe fn base_row_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BASE_ROW_ID_OFFSET).cast())
  }
  #[doc = "source-name: BaseRowId"]
  pub unsafe fn set_base_row_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BASE_ROW_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
  #[doc = "source-name: Count"]
  pub const COUNT_OFFSET: usize = 779;
  #[doc = "source-name: Count"]
  pub unsafe fn count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COUNT_OFFSET).cast())
  }
  #[doc = "source-name: Count"]
  pub unsafe fn set_count(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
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
impl GatheringEventHandler {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 784;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
  #[doc = "source-name: GatheringLevel"]
  pub const GATHERING_LEVEL_OFFSET: usize = 777;
  #[doc = "source-name: GatheringLevel"]
  pub unsafe fn gathering_level(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GATHERING_LEVEL_OFFSET).cast())
  }
  #[doc = "source-name: GatheringLevel"]
  pub unsafe fn set_gathering_level(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GATHERING_LEVEL_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
  #[doc = "source-name: GatheringPointBonus0"]
  pub const GATHERING_POINT_BONUS0_OFFSET: usize = 752;
  #[doc = "source-name: GatheringPointBonus0"]
  pub unsafe fn gathering_point_bonus0(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GATHERING_POINT_BONUS0_OFFSET).cast())
  }
  #[doc = "source-name: GatheringPointBonus0"]
  pub unsafe fn set_gathering_point_bonus0(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GATHERING_POINT_BONUS0_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
  #[doc = "source-name: GatheringPointBonus1"]
  pub const GATHERING_POINT_BONUS1_OFFSET: usize = 754;
  #[doc = "source-name: GatheringPointBonus1"]
  pub unsafe fn gathering_point_bonus1(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GATHERING_POINT_BONUS1_OFFSET).cast())
  }
  #[doc = "source-name: GatheringPointBonus1"]
  pub unsafe fn set_gathering_point_bonus1(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GATHERING_POINT_BONUS1_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
  #[doc = "source-name: GatheringSubCategory"]
  pub const GATHERING_SUB_CATEGORY_OFFSET: usize = 782;
  #[doc = "source-name: GatheringSubCategory"]
  pub unsafe fn gathering_sub_category(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GATHERING_SUB_CATEGORY_OFFSET).cast())
  }
  #[doc = "source-name: GatheringSubCategory"]
  pub unsafe fn set_gathering_sub_category(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::GATHERING_SUB_CATEGORY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
  #[doc = "source-name: GatheringType"]
  pub const GATHERING_TYPE_OFFSET: usize = 774;
  #[doc = "source-name: GatheringType"]
  pub unsafe fn gathering_type(&self) -> crate::native::client::game::event::GatheringType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GATHERING_TYPE_OFFSET).cast())
  }
  #[doc = "source-name: GatheringType"]
  pub unsafe fn set_gathering_type(&mut self, value: crate::native::client::game::event::GatheringType) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GATHERING_TYPE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
  #[doc = "source-name: Icon"]
  pub const ICON_OFFSET: usize = 712;
  #[doc = "source-name: Icon"]
  pub unsafe fn icon(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ICON_OFFSET).cast())
  }
  #[doc = "source-name: Icon"]
  pub unsafe fn set_icon(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ICON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
  #[doc = "source-name: RemainingCount"]
  pub const REMAINING_COUNT_OFFSET: usize = 778;
  #[doc = "source-name: RemainingCount"]
  pub unsafe fn remaining_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REMAINING_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: RemainingCount"]
  pub unsafe fn set_remaining_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REMAINING_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
  #[doc = "source-name: RowId"]
  pub const ROW_ID_OFFSET: usize = 744;
  #[doc = "source-name: RowId"]
  pub unsafe fn row_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ROW_ID_OFFSET).cast())
  }
  #[doc = "source-name: RowId"]
  pub unsafe fn set_row_id(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ROW_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 775;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
  #[doc = "source-name: Unknown0"]
  pub const UNKNOWN0_OFFSET: usize = 776;
  #[doc = "source-name: Unknown0"]
  pub unsafe fn unknown0(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN0_OFFSET).cast())
  }
  #[doc = "source-name: Unknown0"]
  pub unsafe fn set_unknown0(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
  #[doc = "source-name: Unknown1"]
  pub const UNKNOWN1_OFFSET: usize = 785;
  #[doc = "source-name: Unknown1"]
  pub unsafe fn unknown1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN1_OFFSET).cast())
  }
  #[doc = "source-name: Unknown1"]
  pub unsafe fn set_unknown1(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::game::event::gathering_event_handler_members::GatheringEventHandlerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::event::gathering_event_handler_members::GatheringEventHandlerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
  #[doc = "source-name: EventHandler.EventObjects"]
  pub const BASE_EVENT_HANDLER_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: EventHandler.EventObjects"]  pub unsafe fn base_event_handler_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_EVENT_HANDLER_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
impl GatheringEventHandler {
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
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct GatheringType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringType {
  #[doc = "source-name: Harvesting"]
  pub const HARVESTING: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringType {
  #[doc = "source-name: Logging"]
  pub const LOGGING: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringType {
  #[doc = "source-name: Mining"]
  pub const MINING: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringType {
  #[doc = "source-name: Quarrying"]
  pub const QUARRYING: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringType {
  #[doc = "source-name: Spearfishing"]
  pub const SPEARFISHING: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringType {
  #[doc = "source-name: Spearfishing2"]
  pub const SPEARFISHING2: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GatheringType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::event::GatheringEventHandler {
  /// source-name: Setup
  /// Generated native callable for Setup.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn setup_e57ed33d5b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    row_id: u32,
    gathering_point_row: *mut core::ffi::c_void,
    gathering_point_object: *mut crate::native::client::game::object::GatheringPointObject
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e57ed33d5b04>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u32,
        *mut core::ffi::c_void,
        *mut crate::native::client::game::object::GatheringPointObject
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          row_id,
          gathering_point_row,
          gathering_point_object
        )
      });
    }
  }
}