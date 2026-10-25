// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct OccultCrescentMKDData {
  #[doc = "source-name: QuestId"]
  pub quest_id: u32,
  #[doc = "source-name: ZoneNameId"]
  pub zone_name_id: u32,
  #[doc = "source-name: _currencyItemIds"]
  pub _currency_item_ids: [u32; 3],
  #[doc = "source-name: _currencyNameIds"]
  pub _currency_name_ids: [u32; 3],
  #[doc = "source-name: Unknown8"]
  pub unknown8: u8,
  #[doc = "source-name: Unknown9"]
  pub unknown9: u8,
  pub __tail: [u8; 2]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct OccultCrescentState {
  #[doc = "source-name: _supportJobExperience"]
  pub _support_job_experience: [u32; 24],
  #[doc = "source-name: CurrentKnowledge"]
  pub current_knowledge: u32,
  #[doc = "source-name: NeededKnowledge"]
  pub needed_knowledge: u32,
  #[doc = "source-name: NeededJobExperience"]
  pub needed_job_experience: u32,
  #[doc = "source-name: Silver"]
  pub silver: u16,
  #[doc = "source-name: Gold"]
  pub gold: u16,
  pub __pad_0: [u8; 6],
  #[doc = "source-name: _supportJobLevels"]
  pub _support_job_levels: [u8; 24],
  #[doc = "source-name: _unlockedTeleportBitmask"]
  pub _unlocked_teleport_bitmask: [u8; 3],
  #[doc = "source-name: CurrentSupportJob"]
  pub current_support_job: u8,
  #[doc = "source-name: KnowledgeLevelSync"]
  pub knowledge_level_sync: u8,
  #[doc = "source-name: Unk93"]
  pub unk93: u8,
  #[doc = "source-name: Unk94"]
  pub unk94: u8,
  #[doc = "source-name: Unk95"]
  pub unk95: u8,
  #[doc = "source-name: Unk96"]
  pub unk96: u8,
  #[doc = "source-name: Unk97"]
  pub unk97: u8,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PublicContentOccultCrescent {
  pub __storage: [u8; 13216]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: DynamicEventContainer"]
  pub const DYNAMIC_EVENT_CONTAINER_OFFSET: usize = 5048;
  #[doc = "source-name: DynamicEventContainer"]
  pub unsafe fn dynamic_event_container(&self) -> crate::native::client::game::instance_content::DynamicEventContainer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DYNAMIC_EVENT_CONTAINER_OFFSET).cast())
  }
  #[doc = "source-name: DynamicEventContainer"]
  pub unsafe fn set_dynamic_event_container(
    &mut self,
    value: crate::native::client::game::instance_content::DynamicEventContainer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DYNAMIC_EVENT_CONTAINER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: MKDData"]
  pub const MKD_DATA_OFFSET: usize = 4992;
  #[doc = "source-name: MKDData"]
  pub unsafe fn mkd_data(&self) -> crate::native::client::game::instance_content::OccultCrescentMKDData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MKD_DATA_OFFSET).cast())
  }
  #[doc = "source-name: MKDData"]
  pub unsafe fn set_mkd_data(&mut self, value: crate::native::client::game::instance_content::OccultCrescentMKDData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MKD_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector"]
  pub const PUBLIC_CONTENT_DIRECTOR_OFFSET: usize = 0;
  #[doc = "source-name: PublicContentDirector"]
  pub unsafe fn public_content_director(&self) -> crate::native::client::game::instance_content::PublicContentDirector {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PUBLIC_CONTENT_DIRECTOR_OFFSET).cast())
  }
  #[doc = "source-name: PublicContentDirector"]
  pub unsafe fn set_public_content_director(
    &mut self,
    value: crate::native::client::game::instance_content::PublicContentDirector
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::PUBLIC_CONTENT_DIRECTOR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: State"]
  pub const STATE_OFFSET: usize = 12600;
  #[doc = "source-name: State"]
  pub unsafe fn state(&self) -> crate::native::client::game::instance_content::OccultCrescentState {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_OFFSET).cast())
  }
  #[doc = "source-name: State"]
  pub unsafe fn set_state(&mut self, value: crate::native::client::game::instance_content::OccultCrescentState) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: StateLoaded"]
  pub const STATE_LOADED_OFFSET: usize = 13213;
  #[doc = "source-name: StateLoaded"]
  pub unsafe fn state_loaded(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_LOADED_OFFSET).cast())
  }
  #[doc = "source-name: StateLoaded"]
  pub unsafe fn set_state_loaded(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_LOADED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: Unk31A0"]
  pub const UNK31A0_OFFSET: usize = 12768;
  #[doc = "source-name: Unk31A0"]
  pub unsafe fn unk31a0(&self) -> *mut crate::native::std::StdPair__uint__uint {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK31A0_OFFSET).cast())
  }
  #[doc = "source-name: Unk31A0"]
  pub unsafe fn set_unk31a0(&mut self, value: *mut crate::native::std::StdPair__uint__uint) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK31A0_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: Unk31A8"]
  pub const UNK31A8_OFFSET: usize = 12776;
  #[doc = "source-name: Unk31A8"]
  pub unsafe fn unk31a8(&self) -> f32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK31A8_OFFSET).cast())
  }
  #[doc = "source-name: Unk31A8"]
  pub unsafe fn set_unk31a8(&mut self, value: f32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK31A8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: Unk31AC"]
  pub const UNK31AC_OFFSET: usize = 12780;
  #[doc = "source-name: Unk31AC"]
  pub unsafe fn unk31ac(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK31AC_OFFSET).cast())
  }
  #[doc = "source-name: Unk31AC"]
  pub unsafe fn set_unk31ac(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK31AC_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::game::instance_content::public_content_occult_crescent_members::PublicContentOccultCrescentVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::game::instance_content::public_content_occult_crescent_members::PublicContentOccultCrescentVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: _strings"]
  pub const _STRINGS_OFFSET: usize = 12784;
  #[doc = "source-name: _strings"]
  pub unsafe fn _strings(&self) -> [crate::native::client::system::string::Utf8String; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_STRINGS_OFFSET).cast())
  }
  #[doc = "source-name: _strings"]
  pub unsafe fn set__strings(&mut self, value: [crate::native::client::system::string::Utf8String; 4]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_STRINGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.AdditionalData"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_ADDITIONAL_DATA_OFFSET: usize = 3412;
  #[doc = "source-name: PublicContentDirector.AdditionalData"]
  pub unsafe fn base_public_content_director_additional_data_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_ADDITIONAL_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.ContentDirector"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_CONTENT_DIRECTOR_OFFSET: usize = 0;
  #[doc = "source-name: PublicContentDirector.ContentDirector"]
  pub unsafe fn base_public_content_director_content_director_ptr(
    &self
  ) -> *const crate::native::client::game::instance_content::ContentDirector {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_CONTENT_DIRECTOR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.ContentFinderCondition"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_CONTENT_FINDER_CONDITION_OFFSET: usize = 3410;
  #[doc = "source-name: PublicContentDirector.ContentFinderCondition"]
  pub unsafe fn base_public_content_director_content_finder_condition_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_CONTENT_FINDER_CONDITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.ContentFlags"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_CONTENT_FLAGS_OFFSET: usize = 740;
  #[doc = "source-name: PublicContentDirector.ContentFlags"]
  pub unsafe fn base_public_content_director_content_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_CONTENT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.ContentId"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_CONTENT_ID_OFFSET: usize = 736;
  #[doc = "source-name: PublicContentDirector.ContentId"]
  pub unsafe fn base_public_content_director_content_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_CONTENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.ContentTimeLeft"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_CONTENT_TIME_LEFT_OFFSET: usize = 3312;
  #[doc = "source-name: PublicContentDirector.ContentTimeLeft"]
  pub unsafe fn base_public_content_director_content_time_left_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_CONTENT_TIME_LEFT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.ContentTypeRowId"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_CONTENT_TYPE_ROW_ID_OFFSET: usize = 1254;
  #[doc = "source-name: PublicContentDirector.ContentTypeRowId"]
  pub unsafe fn base_public_content_director_content_type_row_id_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_CONTENT_TYPE_ROW_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.CustomDefineSheet"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_OFFSET: usize = 192;
  #[doc = "source-name: PublicContentDirector.CustomDefineSheet"]
  pub unsafe fn base_public_content_director_custom_define_sheet_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheet {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.CustomDefineSheetName"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_NAME_OFFSET: usize = 200;
  #[doc = "source-name: PublicContentDirector.CustomDefineSheetName"]
  pub unsafe fn base_public_content_director_custom_define_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.CustomDefineSheetRowCount"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET: usize = 328;
  #[doc = "source-name: PublicContentDirector.CustomDefineSheetRowCount"]
  pub unsafe fn base_public_content_director_custom_define_sheet_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.CustomDefineSheetWaiter"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_WAITER_OFFSET: usize = 184;
  #[doc = "source-name: PublicContentDirector.CustomDefineSheetWaiter"]
  pub unsafe fn base_public_content_director_custom_define_sheet_waiter_ptr(
    &self
  ) -> *const *mut crate::native::common::component::excel::ExcelSheetWaiter {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_CUSTOM_DEFINE_SHEET_WAITER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.DirectorEndTimestamp"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_DIRECTOR_END_TIMESTAMP_OFFSET: usize = 1080;
  #[doc = "source-name: PublicContentDirector.DirectorEndTimestamp"]
  pub unsafe fn base_public_content_director_director_end_timestamp_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_DIRECTOR_END_TIMESTAMP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.DirectorStartTimestamp"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_DIRECTOR_START_TIMESTAMP_OFFSET: usize = 1072;
  #[doc = "source-name: PublicContentDirector.DirectorStartTimestamp"]
  pub unsafe fn base_public_content_director_director_start_timestamp_ptr(&self) -> *const i64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_DIRECTOR_START_TIMESTAMP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.DirectorTodos"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_DIRECTOR_TODOS_OFFSET: usize = 1088;
  #[doc = "source-name: PublicContentDirector.DirectorTodos"]
  pub unsafe fn base_public_content_director_director_todos_ptr(
    &self
  ) -> *const crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_game_event_directortodo {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_DIRECTOR_TODOS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.DutyActionManager"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_DUTY_ACTION_MANAGER_OFFSET: usize = 1320;
  #[doc = "source-name: PublicContentDirector.DutyActionManager"]
  pub unsafe fn base_public_content_director_duty_action_manager_ptr(
    &self
  ) -> *const crate::native::client::game::DutyActionManager {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_DUTY_ACTION_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.EndCutscene"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_END_CUTSCENE_OFFSET: usize = 3404;
  #[doc = "source-name: PublicContentDirector.EndCutscene"]
  pub unsafe fn base_public_content_director_end_cutscene_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_END_CUTSCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.EventGameObject"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_EVENT_GAME_OBJECT_OFFSET: usize = 112;
  #[doc = "source-name: PublicContentDirector.EventGameObject"]
  pub unsafe fn base_public_content_director_event_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_EVENT_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.EventHandlerInfo"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_EVENT_HANDLER_INFO_OFFSET: usize = 728;
  #[doc = "source-name: PublicContentDirector.EventHandlerInfo"]
  pub unsafe fn base_public_content_director_event_handler_info_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_EVENT_HANDLER_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.EventItemId"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_EVENT_ITEM_ID_OFFSET: usize = 1112;
  #[doc = "source-name: PublicContentDirector.EventItemId"]
  pub unsafe fn base_public_content_director_event_item_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_EVENT_ITEM_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.EventObjects"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_EVENT_OBJECTS_OFFSET: usize = 8;
  #[doc = "source-name: PublicContentDirector.EventObjects"]  pub unsafe fn base_public_content_director_event_objects_ptr(&self) -> *const crate::native::std::StdSet__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_game_object_gameobject{
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_EVENT_OBJECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.EventParam"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_EVENT_PARAM_OFFSET: usize = 104;
  #[doc = "source-name: PublicContentDirector.EventParam"]
  pub unsafe fn base_public_content_director_event_param_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_EVENT_PARAM_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.EventSceneModule"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_EVENT_SCENE_MODULE_OFFSET: usize = 24;
  #[doc = "source-name: PublicContentDirector.EventSceneModule"]
  pub unsafe fn base_public_content_director_event_scene_module_ptr(
    &self
  ) -> *const *mut crate::native::client::game::event::EventSceneModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_EVENT_SCENE_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.EventType"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_EVENT_TYPE_OFFSET: usize = 100;
  #[doc = "source-name: PublicContentDirector.EventType"]
  pub unsafe fn base_public_content_director_event_type_ptr(
    &self
  ) -> *const crate::native::client::game::event::EventType {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_EVENT_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.IconId"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_ICON_ID_OFFSET: usize = 92;
  #[doc = "source-name: PublicContentDirector.IconId"]
  pub unsafe fn base_public_content_director_icon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_ICON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.Info"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_INFO_OFFSET: usize = 32;
  #[doc = "source-name: PublicContentDirector.Info"]
  pub unsafe fn base_public_content_director_info_ptr(
    &self
  ) -> *const crate::native::client::game::event::EventHandlerInfo {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_INFO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.InstanceContentTextRowCount"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_ROW_COUNT_OFFSET: usize = 3328;
  #[doc = "source-name: PublicContentDirector.InstanceContentTextRowCount"]
  pub unsafe fn base_public_content_director_instance_content_text_row_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_ROW_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.InstanceContentTextStartRowId"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_START_ROW_ID_OFFSET: usize = 3324;
  #[doc = "source-name: PublicContentDirector.InstanceContentTextStartRowId"]
  pub unsafe fn base_public_content_director_instance_content_text_start_row_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXT_START_ROW_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.InstanceContentTexts"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXTS_OFFSET: usize = 3208;
  #[doc = "source-name: PublicContentDirector.InstanceContentTexts"]
  pub unsafe fn base_public_content_director_instance_content_texts_ptr(
    &self
  ) -> *const *mut crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_INSTANCE_CONTENT_TEXTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.LGBEventRange"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_LGB_EVENT_RANGE_OFFSET: usize = 3396;
  #[doc = "source-name: PublicContentDirector.LGBEventRange"]
  pub unsafe fn base_public_content_director_lgb_event_range_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_LGB_EVENT_RANGE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.LGBPopRange"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_LGB_POP_RANGE_OFFSET: usize = 3400;
  #[doc = "source-name: PublicContentDirector.LGBPopRange"]
  pub unsafe fn base_public_content_director_lgb_pop_range_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_LGB_POP_RANGE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.LuaClass"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_LUA_CLASS_OFFSET: usize = 488;
  #[doc = "source-name: PublicContentDirector.LuaClass"]
  pub unsafe fn base_public_content_director_lua_class_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_LUA_CLASS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.LuaKey"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_LUA_KEY_OFFSET: usize = 592;
  #[doc = "source-name: PublicContentDirector.LuaKey"]
  pub unsafe fn base_public_content_director_lua_key_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_LUA_KEY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.LuaScriptLoader"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_LUA_SCRIPT_LOADER_OFFSET: usize = 448;
  #[doc = "source-name: PublicContentDirector.LuaScriptLoader"]  pub unsafe fn base_public_content_director_lua_script_loader_ptr(&self) -> *const crate::native::client::game::event::LuaScriptLoader__ffxivclientstructs_ffxiv_client_game_event_luaeventhandler{
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_LUA_SCRIPT_LOADER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.LuaScriptVersion"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_LUA_SCRIPT_VERSION_OFFSET: usize = 720;
  #[doc = "source-name: PublicContentDirector.LuaScriptVersion"]
  pub unsafe fn base_public_content_director_lua_script_version_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_LUA_SCRIPT_VERSION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.LuaState"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_LUA_STATE_OFFSET: usize = 440;
  #[doc = "source-name: PublicContentDirector.LuaState"]
  pub unsafe fn base_public_content_director_lua_state_ptr(&self) -> *const *mut crate::native::common::lua::LuaState {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_LUA_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.LuaStatus"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_LUA_STATUS_OFFSET: usize = 148;
  #[doc = "source-name: PublicContentDirector.LuaStatus"]
  pub unsafe fn base_public_content_director_lua_status_ptr(&self) -> *const crate::native::common::lua::LuaStatus {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_LUA_STATUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.LuaTexts"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_LUA_TEXTS_OFFSET: usize = 696;
  #[doc = "source-name: PublicContentDirector.LuaTexts"]
  pub unsafe fn base_public_content_director_lua_texts_ptr(
    &self
  ) -> *const crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_client_game_event_luaeventhandlerluatext {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_LUA_TEXTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.LuaThread"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_LUA_THREAD_OFFSET: usize = 712;
  #[doc = "source-name: PublicContentDirector.LuaThread"]
  pub unsafe fn base_public_content_director_lua_thread_ptr(
    &self
  ) -> *const *mut crate::native::common::lua::LuaThread {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_LUA_THREAD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.ManagedSharedGroups"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_MANAGED_SHARED_GROUPS_OFFSET: usize = 3428;
  #[doc = "source-name: PublicContentDirector.ManagedSharedGroups"]
  pub unsafe fn base_public_content_director_managed_shared_groups_ptr(
    &self
  ) -> *const crate::native::client::game::instance_content::content_director_members::MapEffectList {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_MANAGED_SHARED_GROUPS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.MapEffects"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_MAP_EFFECTS_OFFSET: usize = 3216;
  #[doc = "source-name: PublicContentDirector.MapEffects"]
  pub unsafe fn base_public_content_director_map_effects_ptr(
    &self
  ) -> *const *mut crate::native::client::game::instance_content::content_director_members::MapEffectList {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_MAP_EFFECTS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.MapIcon"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_MAP_ICON_OFFSET: usize = 3380;
  #[doc = "source-name: PublicContentDirector.MapIcon"]
  pub unsafe fn base_public_content_director_map_icon_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_MAP_ICON_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.NameOffset"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_NAME_OFFSET_OFFSET: usize = 3376;
  #[doc = "source-name: PublicContentDirector.NameOffset"]
  pub unsafe fn base_public_content_director_name_offset_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_NAME_OFFSET_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.Objective"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_OBJECTIVE_OFFSET: usize = 864;
  #[doc = "source-name: PublicContentDirector.Objective"]
  pub unsafe fn base_public_content_director_objective_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_OBJECTIVE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.ReliefText"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_RELIEF_TEXT_OFFSET: usize = 968;
  #[doc = "source-name: PublicContentDirector.ReliefText"]
  pub unsafe fn base_public_content_director_relief_text_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_RELIEF_TEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.Scene"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_SCENE_OFFSET: usize = 120;
  #[doc = "source-name: PublicContentDirector.Scene"]
  pub unsafe fn base_public_content_director_scene_ptr(&self) -> *const i16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_SCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.SceneFlags"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_SCENE_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: PublicContentDirector.SceneFlags"]
  pub unsafe fn base_public_content_director_scene_flags_ptr(
    &self
  ) -> *const crate::native::client::game::event::SceneFlag {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_SCENE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.SceneGameObject"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_SCENE_GAME_OBJECT_OFFSET: usize = 128;
  #[doc = "source-name: PublicContentDirector.SceneGameObject"]
  pub unsafe fn base_public_content_director_scene_game_object_ptr(
    &self
  ) -> *const *mut crate::native::client::game::object::GameObject {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_SCENE_GAME_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.Sequence"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_SEQUENCE_OFFSET: usize = 744;
  #[doc = "source-name: PublicContentDirector.Sequence"]
  pub unsafe fn base_public_content_director_sequence_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_SEQUENCE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.StartCutscene"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_START_CUTSCENE_OFFSET: usize = 3392;
  #[doc = "source-name: PublicContentDirector.StartCutscene"]
  pub unsafe fn base_public_content_director_start_cutscene_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_START_CUTSCENE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.TextDataEnd"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_TEXT_DATA_END_OFFSET: usize = 3388;
  #[doc = "source-name: PublicContentDirector.TextDataEnd"]
  pub unsafe fn base_public_content_director_text_data_end_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_TEXT_DATA_END_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.TextDataStart"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_TEXT_DATA_START_OFFSET: usize = 3384;
  #[doc = "source-name: PublicContentDirector.TextDataStart"]
  pub unsafe fn base_public_content_director_text_data_start_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_TEXT_DATA_START_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.Timelimit"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_TIMELIMIT_OFFSET: usize = 3408;
  #[doc = "source-name: PublicContentDirector.Timelimit"]
  pub unsafe fn base_public_content_director_timelimit_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_TIMELIMIT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.Title"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_TITLE_OFFSET: usize = 760;
  #[doc = "source-name: PublicContentDirector.Title"]
  pub unsafe fn base_public_content_director_title_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_TITLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.Type"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_TYPE__OFFSET: usize = 3424;
  #[doc = "source-name: PublicContentDirector.Type"]
  pub unsafe fn base_public_content_director_type__ptr(
    &self
  ) -> *const crate::native::client::game::instance_content::PublicContentDirectorType {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_TYPE__OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.Unknown0"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_UNKNOWN0_OFFSET: usize = 3414;
  #[doc = "source-name: PublicContentDirector.Unknown0"]
  pub unsafe fn base_public_content_director_unknown0_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_UNKNOWN0_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.Unknown1"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_UNKNOWN1_OFFSET: usize = 3416;
  #[doc = "source-name: PublicContentDirector.Unknown1"]
  pub unsafe fn base_public_content_director_unknown1_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_UNKNOWN1_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.Unknown2"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_UNKNOWN2_OFFSET: usize = 3418;
  #[doc = "source-name: PublicContentDirector.Unknown2"]
  pub unsafe fn base_public_content_director_unknown2_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_UNKNOWN2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.Unknown3"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_UNKNOWN3_OFFSET: usize = 3420;
  #[doc = "source-name: PublicContentDirector.Unknown3"]
  pub unsafe fn base_public_content_director_unknown3_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_UNKNOWN3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.Unknown4"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_UNKNOWN4_OFFSET: usize = 3425;
  #[doc = "source-name: PublicContentDirector.Unknown4"]
  pub unsafe fn base_public_content_director_unknown4_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_UNKNOWN4_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.Unknown5"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_UNKNOWN5_OFFSET: usize = 3422;
  #[doc = "source-name: PublicContentDirector.Unknown5"]
  pub unsafe fn base_public_content_director_unknown5_ptr(&self) -> *const u16 {
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_UNKNOWN5_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PublicContentOccultCrescent {
  #[doc = "source-name: PublicContentDirector.VirtualTable"]
  pub const BASE_PUBLIC_CONTENT_DIRECTOR_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: PublicContentDirector.VirtualTable"]  pub unsafe fn base_public_content_director_virtual_table_ptr(&self) -> *const *mut crate::native::client::game::instance_content::public_content_director_members::PublicContentDirectorVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_PUBLIC_CONTENT_DIRECTOR_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::PublicContentOccultCrescent {
  /// source-name: ChangeSupportJob
  /// Generated native callable for ChangeSupportJob.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn change_support_job_f662583ee7<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    id: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f662583ee74a>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::PublicContentOccultCrescent {
  /// source-name: GetInstance
  /// Generated native callable for GetInstance.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_instance_b790fa57c4<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<
    *mut crate::native::client::game::instance_content::PublicContentOccultCrescent,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_b790fa57c48f>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> *mut crate::native::client::game::instance_content::PublicContentOccultCrescent = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::PublicContentOccultCrescent {
  /// source-name: GetMKDData
  /// Generated native callable for GetMKDData.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_mkd_data_030003182b<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<
    *mut crate::native::client::game::instance_content::OccultCrescentMKDData,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_030003182b0a>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> *mut crate::native::client::game::instance_content::OccultCrescentMKDData = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::PublicContentOccultCrescent {
  /// source-name: GetState
  /// Generated native callable for GetState.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_state_406c41801e<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<*mut crate::native::client::game::instance_content::OccultCrescentState, crate::native::support::CallError>
  {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_406c41801e11>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn() -> *mut crate::native::client::game::instance_content::OccultCrescentState = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function() });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::game::instance_content::PublicContentOccultCrescent {
  /// source-name: IsChainTarget
  /// Generated native callable for IsChainTarget.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_chain_target_3742f58bb3<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    chara: *mut crate::native::client::game::character::Character
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3742f58bb3d1>(0)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut crate::native::client::game::character::Character) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(chara) });
    }
  }
}