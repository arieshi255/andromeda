// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PublicContentDirector {
  pub __storage: [u8; 4992]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: AdditionalData"]
  pub const ADDITIONAL_DATA_OFFSET: usize = 3412;
  #[doc = "source-name: AdditionalData"]
  pub unsafe fn additional_data(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDITIONAL_DATA_OFFSET).cast())
  }
  #[doc = "source-name: AdditionalData"]
  pub unsafe fn set_additional_data(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADDITIONAL_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector"]
  pub const CONTENT_DIRECTOR_OFFSET: usize = 0;
  #[doc = "source-name: ContentDirector"]
  pub unsafe fn content_director(&self) -> crate::native::client::game::instance_content::ContentDirector {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTENT_DIRECTOR_OFFSET).cast())
  }
  #[doc = "source-name: ContentDirector"]
  pub unsafe fn set_content_director(&mut self, value: crate::native::client::game::instance_content::ContentDirector) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTENT_DIRECTOR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentFinderCondition"]
  pub const CONTENT_FINDER_CONDITION_OFFSET: usize = 3410;
  #[doc = "source-name: ContentFinderCondition"]
  pub unsafe fn content_finder_condition(&self) -> u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONTENT_FINDER_CONDITION_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ContentFinderCondition"]
  pub unsafe fn set_content_finder_condition(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONTENT_FINDER_CONDITION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: EndCutscene"]
  pub const END_CUTSCENE_OFFSET: usize = 3404;
  #[doc = "source-name: EndCutscene"]
  pub unsafe fn end_cutscene(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::END_CUTSCENE_OFFSET).cast())
  }
  #[doc = "source-name: EndCutscene"]
  pub unsafe fn set_end_cutscene(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::END_CUTSCENE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: LGBEventRange"]
  pub const LGB_EVENT_RANGE_OFFSET: usize = 3396;
  #[doc = "source-name: LGBEventRange"]
  pub unsafe fn lgb_event_range(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LGB_EVENT_RANGE_OFFSET).cast())
  }
  #[doc = "source-name: LGBEventRange"]
  pub unsafe fn set_lgb_event_range(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LGB_EVENT_RANGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: LGBPopRange"]
  pub const LGB_POP_RANGE_OFFSET: usize = 3400;
  #[doc = "source-name: LGBPopRange"]
  pub unsafe fn lgb_pop_range(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LGB_POP_RANGE_OFFSET).cast())
  }
  #[doc = "source-name: LGBPopRange"]
  pub unsafe fn set_lgb_pop_range(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LGB_POP_RANGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ManagedSharedGroups"]
  pub const MANAGED_SHARED_GROUPS_OFFSET: usize = 3428;
  #[doc = "source-name: ManagedSharedGroups"]
  pub unsafe fn managed_shared_groups(
    &self
  ) -> crate::native::client::game::instance_content::content_director_members::MapEffectList {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MANAGED_SHARED_GROUPS_OFFSET).cast())
  }
  #[doc = "source-name: ManagedSharedGroups"]
  pub unsafe fn set_managed_shared_groups(
    &mut self,
    value: crate::native::client::game::instance_content::content_director_members::MapEffectList
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MANAGED_SHARED_GROUPS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: MapIcon"]
  pub const MAP_ICON_OFFSET: usize = 3380;
  #[doc = "source-name: MapIcon"]
  pub unsafe fn map_icon(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MAP_ICON_OFFSET).cast())
  }
  #[doc = "source-name: MapIcon"]
  pub unsafe fn set_map_icon(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MAP_ICON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: NameOffset"]
  pub const NAME_OFFSET_OFFSET: usize = 3376;
  #[doc = "source-name: NameOffset"]
  pub unsafe fn name_offset(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NAME_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: NameOffset"]
  pub unsafe fn set_name_offset(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NAME_OFFSET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: StartCutscene"]
  pub const START_CUTSCENE_OFFSET: usize = 3392;
  #[doc = "source-name: StartCutscene"]
  pub unsafe fn start_cutscene(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::START_CUTSCENE_OFFSET).cast())
  }
  #[doc = "source-name: StartCutscene"]
  pub unsafe fn set_start_cutscene(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::START_CUTSCENE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: TextDataEnd"]
  pub const TEXT_DATA_END_OFFSET: usize = 3388;
  #[doc = "source-name: TextDataEnd"]
  pub unsafe fn text_data_end(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_DATA_END_OFFSET).cast())
  }
  #[doc = "source-name: TextDataEnd"]
  pub unsafe fn set_text_data_end(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEXT_DATA_END_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: TextDataStart"]
  pub const TEXT_DATA_START_OFFSET: usize = 3384;
  #[doc = "source-name: TextDataStart"]
  pub unsafe fn text_data_start(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_DATA_START_OFFSET).cast())
  }
  #[doc = "source-name: TextDataStart"]
  pub unsafe fn set_text_data_start(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEXT_DATA_START_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: Timelimit"]
  pub const TIMELIMIT_OFFSET: usize = 3408;
  #[doc = "source-name: Timelimit"]
  pub unsafe fn timelimit(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TIMELIMIT_OFFSET).cast())
  }
  #[doc = "source-name: Timelimit"]
  pub unsafe fn set_timelimit(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TIMELIMIT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: Type"]
  pub const TYPE__OFFSET: usize = 3424;
  #[doc = "source-name: Type"]
  pub unsafe fn type_(&self) -> crate::native::client::game::instance_content::PublicContentDirectorType {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TYPE__OFFSET).cast())
  }
  #[doc = "source-name: Type"]
  pub unsafe fn set_type_(&mut self, value: crate::native::client::game::instance_content::PublicContentDirectorType) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TYPE__OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: Unknown0"]
  pub const UNKNOWN0_OFFSET: usize = 3414;
  #[doc = "source-name: Unknown0"]
  pub unsafe fn unknown0(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN0_OFFSET).cast())
  }
  #[doc = "source-name: Unknown0"]
  pub unsafe fn set_unknown0(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: Unknown1"]
  pub const UNKNOWN1_OFFSET: usize = 3416;
  #[doc = "source-name: Unknown1"]
  pub unsafe fn unknown1(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN1_OFFSET).cast())
  }
  #[doc = "source-name: Unknown1"]
  pub unsafe fn set_unknown1(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: Unknown2"]
  pub const UNKNOWN2_OFFSET: usize = 3418;
  #[doc = "source-name: Unknown2"]
  pub unsafe fn unknown2(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN2_OFFSET).cast())
  }
  #[doc = "source-name: Unknown2"]
  pub unsafe fn set_unknown2(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN2_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: Unknown3"]
  pub const UNKNOWN3_OFFSET: usize = 3420;
  #[doc = "source-name: Unknown3"]
  pub unsafe fn unknown3(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN3_OFFSET).cast())
  }
  #[doc = "source-name: Unknown3"]
  pub unsafe fn set_unknown3(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN3_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: Unknown4"]
  pub const UNKNOWN4_OFFSET: usize = 3425;
  #[doc = "source-name: Unknown4"]
  pub unsafe fn unknown4(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN4_OFFSET).cast())
  }
  #[doc = "source-name: Unknown4"]
  pub unsafe fn set_unknown4(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN4_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: Unknown5"]
  pub const UNKNOWN5_OFFSET: usize = 3422;
  #[doc = "source-name: Unknown5"]
  pub unsafe fn unknown5(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNKNOWN5_OFFSET).cast())
  }
  #[doc = "source-name: Unknown5"]
  pub unsafe fn set_unknown5(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNKNOWN5_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::instance_content::public_content_director_members::PublicContentDirectorVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::instance_content::public_content_director_members::PublicContentDirectorVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.ContentFlags"]
  pub const BASE_CONTENT_DIRECTOR_CONTENT_FLAGS_OFFSET: usize = 740;
  #[doc = "source-name: ContentDirector.ContentFlags"]
  pub unsafe fn base_content_director_content_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_CONTENT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.ContentId"]
  pub const BASE_CONTENT_DIRECTOR_CONTENT_ID_OFFSET: usize = 736;
  #[doc = "source-name: ContentDirector.ContentId"]
  pub unsafe fn base_content_director_content_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_CONTENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.ContentTimeLeft"]
  pub const BASE_CONTENT_DIRECTOR_CONTENT_TIME_LEFT_OFFSET: usize = 3312;
  #[doc = "source-name: ContentDirector.ContentTimeLeft"]
  pub unsafe fn base_content_director_content_time_left_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_CONTENT_TIME_LEFT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.ContentTypeRowId"]
  pub const BASE_CONTENT_DIRECTOR_CONTENT_TYPE_ROW_ID_OFFSET: usize = 1254;
  #[doc = "source-name: ContentDirector.ContentTypeRowId"]
  pub unsafe fn base_content_director_content_type_row_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_CONTENT_TYPE_ROW_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.CustomDefineSheet"]
  pub const BASE_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_OFFSET: usize = 192;
  #[doc = "source-name: ContentDirector.CustomDefineSheet"]
  pub unsafe fn base_content_director_custom_define_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.CustomDefineSheetName"]
  pub const BASE_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_NAME_OFFSET: usize = 200;
  #[doc = "source-name: ContentDirector.CustomDefineSheetName"]
  pub unsafe fn base_content_director_custom_define_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.CustomDefineSheetRowCount"]
  pub const BASE_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: ContentDirector.CustomDefineSheetRowCount"]
  pub unsafe fn base_content_director_custom_define_sheet_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.CustomDefineSheetWaiter"]
  pub const BASE_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_WAITER_OFFSET: usize = 184;
  #[doc = "source-name: ContentDirector.CustomDefineSheetWaiter"]
  pub unsafe fn base_content_director_custom_define_sheet_waiter_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_WAITER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.Director"]
  pub const BASE_CONTENT_DIRECTOR_DIRECTOR_OFFSET: usize = 0;
  #[doc = "source-name: ContentDirector.Director"]
  pub unsafe fn base_content_director_director_ptr(&self) -> *const crate::native::client::game::event::Director {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_DIRECTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.DirectorEndTimestamp"]
  pub const BASE_CONTENT_DIRECTOR_DIRECTOR_END_TIMESTAMP_OFFSET: usize = 1080;
  #[doc = "source-name: ContentDirector.DirectorEndTimestamp"]
  pub unsafe fn base_content_director_director_end_timestamp_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_DIRECTOR_END_TIMESTAMP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.DirectorStartTimestamp"]
  pub const BASE_CONTENT_DIRECTOR_DIRECTOR_START_TIMESTAMP_OFFSET: usize = 1072;
  #[doc = "source-name: ContentDirector.DirectorStartTimestamp"]
  pub unsafe fn base_content_director_director_start_timestamp_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_DIRECTOR_START_TIMESTAMP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.DirectorTodos"]
  pub const BASE_CONTENT_DIRECTOR_DIRECTOR_TODOS_OFFSET: usize = 1088;
  #[doc = "source-name: ContentDirector.DirectorTodos"]
  pub unsafe fn base_content_director_director_todos_ptr(
    &self
  ) -> *const crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_directortodo {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_DIRECTOR_TODOS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.DutyActionManager"]
  pub const BASE_CONTENT_DIRECTOR_DUTY_ACTION_MANAGER_OFFSET: usize = 1320;
  #[doc = "source-name: ContentDirector.DutyActionManager"]
  pub unsafe fn base_content_director_duty_action_manager_ptr(
    &self
  ) -> *const crate::native::client::game::DutyActionManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_DUTY_ACTION_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.DynamicEvents"]
  pub const BASE_CONTENT_DIRECTOR_DYNAMIC_EVENTS_OFFSET: usize = 3224;
  #[doc = "source-name: ContentDirector.DynamicEvents"]
  pub unsafe fn base_content_director_dynamic_events_ptr(
    &self
  ) -> *const *mut crate::native::client::game::instance_content::DynamicEventContainer {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_DYNAMIC_EVENTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.EventGameObject"]
  pub const BASE_CONTENT_DIRECTOR_EVENT_GAME_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: ContentDirector.EventGameObject"]
  pub unsafe fn base_content_director_event_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_EVENT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.EventHandlerInfo"]
  pub const BASE_CONTENT_DIRECTOR_EVENT_HANDLER_INFO_OFFSET: usize = 728;
  #[doc = "source-name: ContentDirector.EventHandlerInfo"]
  pub unsafe fn base_content_director_event_handler_info_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_EVENT_HANDLER_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.EventItemId"]
  pub const BASE_CONTENT_DIRECTOR_EVENT_ITEM_ID_OFFSET: usize = 1112;
  #[doc = "source-name: ContentDirector.EventItemId"]
  pub unsafe fn base_content_director_event_item_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_EVENT_ITEM_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.EventObjects"]
  pub const BASE_CONTENT_DIRECTOR_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: ContentDirector.EventObjects"]  pub unsafe fn base_content_director_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.EventParam"]
  pub const BASE_CONTENT_DIRECTOR_EVENT_PARAM_OFFSET: usize = 104;
  #[doc = "source-name: ContentDirector.EventParam"]
  pub unsafe fn base_content_director_event_param_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_EVENT_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.EventSceneModule"]
  pub const BASE_CONTENT_DIRECTOR_EVENT_SCENE_MODULE_OFFSET: usize = 24;
  #[doc = "source-name: ContentDirector.EventSceneModule"]
  pub unsafe fn base_content_director_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.EventType"]
  pub const BASE_CONTENT_DIRECTOR_EVENT_TYPE_OFFSET: usize = 100;
  #[doc = "source-name: ContentDirector.EventType"]
  pub unsafe fn base_content_director_event_type_ptr(&self) -> *const crate::native::client::game::event::EventType {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_EVENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.IconId"]
  pub const BASE_CONTENT_DIRECTOR_ICON_ID_OFFSET: usize = 92;
  #[doc = "source-name: ContentDirector.IconId"]
  pub unsafe fn base_content_director_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.Info"]
  pub const BASE_CONTENT_DIRECTOR_INFO_OFFSET: usize = 32;
  #[doc = "source-name: ContentDirector.Info"]
  pub unsafe fn base_content_director_info_ptr(&self) -> *const crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.InstanceContentTextRowCount"]
  pub const BASE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_ROW_COUNT_OFFSET: usize = 3328;
  #[doc = "source-name: ContentDirector.InstanceContentTextRowCount"]
  pub unsafe fn base_content_director_instance_content_text_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.InstanceContentTextStartRowId"]
  pub const BASE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_START_ROW_ID_OFFSET: usize = 3324;
  #[doc = "source-name: ContentDirector.InstanceContentTextStartRowId"]
  pub unsafe fn base_content_director_instance_content_text_start_row_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_START_ROW_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.InstanceContentTexts"]
  pub const BASE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXTS_OFFSET: usize = 3208;
  #[doc = "source-name: ContentDirector.InstanceContentTexts"]
  pub unsafe fn base_content_director_instance_content_texts_ptr(
    &self
  ) -> *const *mut crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.LuaClass"]
  pub const BASE_CONTENT_DIRECTOR_LUA_CLASS_OFFSET: usize = 488;
  #[doc = "source-name: ContentDirector.LuaClass"]
  pub unsafe fn base_content_director_lua_class_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_LUA_CLASS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.LuaKey"]
  pub const BASE_CONTENT_DIRECTOR_LUA_KEY_OFFSET: usize = 592;
  #[doc = "source-name: ContentDirector.LuaKey"]
  pub unsafe fn base_content_director_lua_key_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_LUA_KEY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.LuaScriptLoader"]
  pub const BASE_CONTENT_DIRECTOR_LUA_SCRIPT_LOADER_OFFSET: usize = 448;
  #[doc = "source-name: ContentDirector.LuaScriptLoader"]  pub unsafe fn base_content_director_lua_script_loader_ptr(&self) -> *const crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler{
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_LUA_SCRIPT_LOADER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.LuaScriptVersion"]
  pub const BASE_CONTENT_DIRECTOR_LUA_SCRIPT_VERSION_OFFSET: usize = 720;
  #[doc = "source-name: ContentDirector.LuaScriptVersion"]
  pub unsafe fn base_content_director_lua_script_version_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_LUA_SCRIPT_VERSION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.LuaState"]
  pub const BASE_CONTENT_DIRECTOR_LUA_STATE_OFFSET: usize = 440;
  #[doc = "source-name: ContentDirector.LuaState"]
  pub unsafe fn base_content_director_lua_state_ptr(&self) -> *const *mut crate::native::common::lua::LuaState {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_LUA_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.LuaStatus"]
  pub const BASE_CONTENT_DIRECTOR_LUA_STATUS_OFFSET: usize = 148;
  #[doc = "source-name: ContentDirector.LuaStatus"]
  pub unsafe fn base_content_director_lua_status_ptr(&self) -> *const crate::native::common::lua::LuaStatus {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_LUA_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.LuaTexts"]
  pub const BASE_CONTENT_DIRECTOR_LUA_TEXTS_OFFSET: usize = 696;
  #[doc = "source-name: ContentDirector.LuaTexts"]
  pub unsafe fn base_content_director_lua_texts_ptr(
    &self
  ) -> *const crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_client_game_event_luaeventhandlerluatext {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_LUA_TEXTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.LuaThread"]
  pub const BASE_CONTENT_DIRECTOR_LUA_THREAD_OFFSET: usize = 712;
  #[doc = "source-name: ContentDirector.LuaThread"]
  pub unsafe fn base_content_director_lua_thread_ptr(&self) -> *const *mut crate::native::common::lua::LuaThread {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_LUA_THREAD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.MapEffects"]
  pub const BASE_CONTENT_DIRECTOR_MAP_EFFECTS_OFFSET: usize = 3216;
  #[doc = "source-name: ContentDirector.MapEffects"]
  pub unsafe fn base_content_director_map_effects_ptr(
    &self
  ) -> *const *mut crate::native::client::game::instance_content::content_director_members::MapEffectList {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_MAP_EFFECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.Objective"]
  pub const BASE_CONTENT_DIRECTOR_OBJECTIVE_OFFSET: usize = 864;
  #[doc = "source-name: ContentDirector.Objective"]
  pub unsafe fn base_content_director_objective_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_OBJECTIVE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.ReliefText"]
  pub const BASE_CONTENT_DIRECTOR_RELIEF_TEXT_OFFSET: usize = 968;
  #[doc = "source-name: ContentDirector.ReliefText"]
  pub unsafe fn base_content_director_relief_text_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_RELIEF_TEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.Scene"]
  pub const BASE_CONTENT_DIRECTOR_SCENE_OFFSET: usize = 120;
  #[doc = "source-name: ContentDirector.Scene"]
  pub unsafe fn base_content_director_scene_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.SceneFlags"]
  pub const BASE_CONTENT_DIRECTOR_SCENE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: ContentDirector.SceneFlags"]
  pub unsafe fn base_content_director_scene_flags_ptr(&self) -> *const crate::native::client::game::event::SceneFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_SCENE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.SceneGameObject"]
  pub const BASE_CONTENT_DIRECTOR_SCENE_GAME_OBJECT_OFFSET: usize = 128;
  #[doc = "source-name: ContentDirector.SceneGameObject"]
  pub unsafe fn base_content_director_scene_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_SCENE_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.Sequence"]
  pub const BASE_CONTENT_DIRECTOR_SEQUENCE_OFFSET: usize = 744;
  #[doc = "source-name: ContentDirector.Sequence"]
  pub unsafe fn base_content_director_sequence_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_SEQUENCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.Title"]
  pub const BASE_CONTENT_DIRECTOR_TITLE_OFFSET: usize = 760;
  #[doc = "source-name: ContentDirector.Title"]
  pub unsafe fn base_content_director_title_ptr(&self) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_TITLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirector {
  #[doc = "source-name: ContentDirector.VirtualTable"]
  pub const BASE_CONTENT_DIRECTOR_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ContentDirector.VirtualTable"]
  pub unsafe fn base_content_director_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::game::instance_content::content_director_members::ContentDirectorVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_CONTENT_DIRECTOR_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PublicContentDirectorType(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirectorType {
  #[doc = "source-name: BondingCeremony"]
  pub const BONDING_CEREMONY: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirectorType {
  #[doc = "source-name: Bozja"]
  pub const BOZJA: Self = Self(7);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirectorType {
  #[doc = "source-name: CalamityRetold"]
  pub const CALAMITY_RETOLD: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirectorType {
  #[doc = "source-name: Delubrum"]
  pub const DELUBRUM: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirectorType {
  #[doc = "source-name: Diadem"]
  pub const DIADEM: Self = Self(6);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirectorType {
  #[doc = "source-name: Eureka"]
  pub const EUREKA: Self = Self(3);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirectorType {
  #[doc = "source-name: FallGuys"]
  pub const FALL_GUYS: Self = Self(10);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirectorType {
  #[doc = "source-name: IslandSanctuary"]
  pub const ISLAND_SANCTUARY: Self = Self(9);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirectorType {
  #[doc = "source-name: LeapOfFaith"]
  pub const LEAP_OF_FAITH: Self = Self(5);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirectorType {
  #[doc = "source-name: OccultCrescent"]
  pub const OCCULT_CRESCENT: Self = Self(11);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirectorType {
  #[doc = "source-name: TripleTriad"]
  pub const TRIPLE_TRIAD: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentDirectorType {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::PublicContentDirector {
  /// source-name: DispatchContentSpecificDirectorUpdate
  /// Generated native callable for DispatchContentSpecificDirectorUpdate.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn dispatch_content_specific_director_update_8693458e6e<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8693458e6ef3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, *mut u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, category, parameters) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::PublicContentDirector {
  /// source-name: ProcessContentSpecificDirectorUpdate
  /// Generated native callable for ProcessContentSpecificDirectorUpdate.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn process_content_specific_director_update_418578f4e2<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_418578f4e239>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32, u32, u32, u32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_adjusted_receiver as *mut Self,
          category,
          arg1,
          arg2,
          arg3,
          arg4
        )
      });
    }
  }
}