// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharaViewContainer {
  pub __storage: [u8; 824]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: ContainerState"]
  pub const CONTAINER_STATE_OFFSET: usize = 816;
  #[doc = "source-name: ContainerState"]
  pub unsafe fn container_state(
    &self
  ) -> crate::native::client::ui::agent::agent_emj_members::emj_game_members::chara_view_container_members::LoadState
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTAINER_STATE_OFFSET).cast())
  }
  #[doc = "source-name: ContainerState"]
  pub unsafe fn set_container_state(
    &mut self,
    value: crate::native::client::ui::agent::agent_emj_members::emj_game_members::chara_view_container_members::LoadState
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTAINER_STATE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView"]
  pub const EMJ_CHARA_VIEW_OFFSET: usize = 0;
  #[doc = "source-name: EmjCharaView"]
  pub unsafe fn emj_chara_view(&self) -> crate::native::client::ui::agent::agent_emj_members::EmjCharaView {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EMJ_CHARA_VIEW_OFFSET).cast())
  }
  #[doc = "source-name: EmjCharaView"]
  pub unsafe fn set_emj_chara_view(
    &mut self,
    value: crate::native::client::ui::agent::agent_emj_members::EmjCharaView
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EMJ_CHARA_VIEW_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: SeatOffset"]
  pub const SEAT_OFFSET_OFFSET: usize = 820;
  #[doc = "source-name: SeatOffset"]
  pub unsafe fn seat_offset(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SEAT_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: SeatOffset"]
  pub unsafe fn set_seat_offset(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SEAT_OFFSET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_emj_members::emj_game_members::chara_view_container_members::CharaViewContainerVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_emj_members::emj_game_members::chara_view_container_members::CharaViewContainerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.Agent"]
  pub const BASE_EMJ_CHARA_VIEW_AGENT_OFFSET: usize = 48;
  #[doc = "source-name: EmjCharaView.Agent"]
  pub unsafe fn base_emj_chara_view_agent_ptr(&self) -> *const *mut crate::native::client::ui::agent::AgentInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_AGENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.AgentCallbackGetCharacter"]
  pub const BASE_EMJ_CHARA_VIEW_AGENT_CALLBACK_GET_CHARACTER_OFFSET: usize = 64;
  #[doc = "source-name: EmjCharaView.AgentCallbackGetCharacter"]
  pub unsafe fn base_emj_chara_view_agent_callback_get_character_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_AGENT_CALLBACK_GET_CHARACTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.AgentCallbackReady"]
  pub const BASE_EMJ_CHARA_VIEW_AGENT_CALLBACK_READY_OFFSET: usize = 56;
  #[doc = "source-name: EmjCharaView.AgentCallbackReady"]
  pub unsafe fn base_emj_chara_view_agent_callback_ready_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_AGENT_CALLBACK_READY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.Camera"]
  pub const BASE_EMJ_CHARA_VIEW_CAMERA_OFFSET: usize = 32;
  #[doc = "source-name: EmjCharaView.Camera"]
  pub unsafe fn base_emj_chara_view_camera_ptr(&self) -> *const *mut crate::native::client::graphics::scene::Camera {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_CAMERA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.CameraManager"]
  pub const BASE_EMJ_CHARA_VIEW_CAMERA_MANAGER_OFFSET: usize = 24;
  #[doc = "source-name: EmjCharaView.CameraManager"]
  pub unsafe fn base_emj_chara_view_camera_manager_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_CAMERA_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.CameraType"]
  pub const BASE_EMJ_CHARA_VIEW_CAMERA_TYPE_OFFSET: usize = 20;
  #[doc = "source-name: EmjCharaView.CameraType"]
  pub unsafe fn base_emj_chara_view_camera_type_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_CAMERA_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.CharaView"]
  pub const BASE_EMJ_CHARA_VIEW_CHARA_VIEW_OFFSET: usize = 0;
  #[doc = "source-name: EmjCharaView.CharaView"]
  pub unsafe fn base_emj_chara_view_chara_view_ptr(&self) -> *const crate::native::client::ui::misc::CharaView {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_CHARA_VIEW_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.CharacterDataCopied"]
  pub const BASE_EMJ_CHARA_VIEW_CHARACTER_DATA_COPIED_OFFSET: usize = 777;
  #[doc = "source-name: EmjCharaView.CharacterDataCopied"]
  pub unsafe fn base_emj_chara_view_character_data_copied_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_CHARACTER_DATA_COPIED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.CharacterLoaded"]
  pub const BASE_EMJ_CHARA_VIEW_CHARACTER_LOADED_OFFSET: usize = 778;
  #[doc = "source-name: EmjCharaView.CharacterLoaded"]
  pub unsafe fn base_emj_chara_view_character_loaded_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_CHARACTER_LOADED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.ClientObjectId"]
  pub const BASE_EMJ_CHARA_VIEW_CLIENT_OBJECT_ID_OFFSET: usize = 12;
  #[doc = "source-name: EmjCharaView.ClientObjectId"]
  pub unsafe fn base_emj_chara_view_client_object_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_CLIENT_OBJECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.ClientObjectIndex"]
  pub const BASE_EMJ_CHARA_VIEW_CLIENT_OBJECT_INDEX_OFFSET: usize = 16;
  #[doc = "source-name: EmjCharaView.ClientObjectIndex"]
  pub unsafe fn base_emj_chara_view_client_object_index_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_CLIENT_OBJECT_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.EntityId"]
  pub const BASE_EMJ_CHARA_VIEW_ENTITY_ID_OFFSET: usize = 792;
  #[doc = "source-name: EmjCharaView.EntityId"]
  pub unsafe fn base_emj_chara_view_entity_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_ENTITY_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.FreeCompanyCrestBitfield"]
  pub const BASE_EMJ_CHARA_VIEW_FREE_COMPANY_CREST_BITFIELD_OFFSET: usize = 776;
  #[doc = "source-name: EmjCharaView.FreeCompanyCrestBitfield"]
  pub unsafe fn base_emj_chara_view_free_company_crest_bitfield_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_FREE_COMPANY_CREST_BITFIELD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.IsInSanctumOfTheTwelve"]
  pub const BASE_EMJ_CHARA_VIEW_IS_IN_SANCTUM_OF_THE_TWELVE_OFFSET: usize = 779;
  #[doc = "source-name: EmjCharaView.IsInSanctumOfTheTwelve"]
  pub unsafe fn base_emj_chara_view_is_in_sanctum_of_the_twelve_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_IS_IN_SANCTUM_OF_THE_TWELVE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.ModelData"]
  pub const BASE_EMJ_CHARA_VIEW_MODEL_DATA_OFFSET: usize = 72;
  #[doc = "source-name: EmjCharaView.ModelData"]
  pub unsafe fn base_emj_chara_view_model_data_ptr(
    &self
  ) -> *const crate::native::client::ui::misc::CharaViewModelData {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_MODEL_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.Race"]
  pub const BASE_EMJ_CHARA_VIEW_RACE_OFFSET: usize = 224;
  #[doc = "source-name: EmjCharaView.Race"]
  pub unsafe fn base_emj_chara_view_race_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_RACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.Sex"]
  pub const BASE_EMJ_CHARA_VIEW_SEX_OFFSET: usize = 228;
  #[doc = "source-name: EmjCharaView.Sex"]
  pub unsafe fn base_emj_chara_view_sex_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_SEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.State"]
  pub const BASE_EMJ_CHARA_VIEW_STATE_OFFSET: usize = 8;
  #[doc = "source-name: EmjCharaView.State"]
  pub unsafe fn base_emj_chara_view_state_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.Unk328"]
  pub const BASE_EMJ_CHARA_VIEW_UNK328_OFFSET: usize = 808;
  #[doc = "source-name: EmjCharaView.Unk328"]
  pub unsafe fn base_emj_chara_view_unk328_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_UNK328_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.VirtualTable"]
  pub const BASE_EMJ_CHARA_VIEW_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: EmjCharaView.VirtualTable"]
  pub unsafe fn base_emj_chara_view_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_emj_members::emj_chara_view_members::EmjCharaViewVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaViewContainer {
  #[doc = "source-name: EmjCharaView.ZoomRatio"]
  pub const BASE_EMJ_CHARA_VIEW_ZOOM_RATIO_OFFSET: usize = 236;
  #[doc = "source-name: EmjCharaView.ZoomRatio"]
  pub unsafe fn base_emj_chara_view_zoom_ratio_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_EMJ_CHARA_VIEW_ZOOM_RATIO_OFFSET)
      .cast()
  }
}
