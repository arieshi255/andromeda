// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MiragePrismMiragePlateCharaView {
  pub __storage: [u8; 808]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView"]
  pub const CHARA_VIEW_OFFSET: usize = 0;
  #[doc = "source-name: CharaView"]
  pub unsafe fn chara_view(&self) -> crate::native::client::ui::misc::CharaView {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARA_VIEW_OFFSET).cast())
  }
  #[doc = "source-name: CharaView"]
  pub unsafe fn set_chara_view(&mut self, value: crate::native::client::ui::misc::CharaView) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CHARA_VIEW_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: Flags"]
  pub const FLAGS_OFFSET: usize = 796;
  #[doc = "source-name: Flags"]
  pub unsafe fn flags(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FLAGS_OFFSET).cast())
  }
  #[doc = "source-name: Flags"]
  pub unsafe fn set_flags(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FLAGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: IsUpdatePending"]
  pub const IS_UPDATE_PENDING_OFFSET: usize = 792;
  #[doc = "source-name: IsUpdatePending"]
  pub unsafe fn is_update_pending(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_UPDATE_PENDING_OFFSET).cast())
  }
  #[doc = "source-name: IsUpdatePending"]
  pub unsafe fn set_is_update_pending(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_UPDATE_PENDING_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_members::mirage_prism_mirage_plate_chara_view_members::MiragePrismMiragePlateCharaViewVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_mirage_prism_mirage_plate_members::mirage_prism_mirage_plate_chara_view_members::MiragePrismMiragePlateCharaViewVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.Agent"]
  pub const BASE_CHARA_VIEW_AGENT_OFFSET: usize = 48;
  #[doc = "source-name: CharaView.Agent"]
  pub unsafe fn base_chara_view_agent_ptr(&self) -> *const *mut crate::native::client::ui::agent::AgentInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_AGENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.AgentCallbackGetCharacter"]
  pub const BASE_CHARA_VIEW_AGENT_CALLBACK_GET_CHARACTER_OFFSET: usize = 64;
  #[doc = "source-name: CharaView.AgentCallbackGetCharacter"]
  pub unsafe fn base_chara_view_agent_callback_get_character_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_AGENT_CALLBACK_GET_CHARACTER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.AgentCallbackReady"]
  pub const BASE_CHARA_VIEW_AGENT_CALLBACK_READY_OFFSET: usize = 56;
  #[doc = "source-name: CharaView.AgentCallbackReady"]
  pub unsafe fn base_chara_view_agent_callback_ready_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_AGENT_CALLBACK_READY_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.Camera"]
  pub const BASE_CHARA_VIEW_CAMERA_OFFSET: usize = 32;
  #[doc = "source-name: CharaView.Camera"]
  pub unsafe fn base_chara_view_camera_ptr(&self) -> *const *mut crate::native::client::graphics::scene::Camera {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CAMERA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.CameraManager"]
  pub const BASE_CHARA_VIEW_CAMERA_MANAGER_OFFSET: usize = 24;
  #[doc = "source-name: CharaView.CameraManager"]
  pub unsafe fn base_chara_view_camera_manager_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CAMERA_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.CameraType"]
  pub const BASE_CHARA_VIEW_CAMERA_TYPE_OFFSET: usize = 20;
  #[doc = "source-name: CharaView.CameraType"]
  pub unsafe fn base_chara_view_camera_type_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CAMERA_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.CharacterDataCopied"]
  pub const BASE_CHARA_VIEW_CHARACTER_DATA_COPIED_OFFSET: usize = 777;
  #[doc = "source-name: CharaView.CharacterDataCopied"]
  pub unsafe fn base_chara_view_character_data_copied_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CHARACTER_DATA_COPIED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.CharacterLoaded"]
  pub const BASE_CHARA_VIEW_CHARACTER_LOADED_OFFSET: usize = 778;
  #[doc = "source-name: CharaView.CharacterLoaded"]
  pub unsafe fn base_chara_view_character_loaded_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CHARACTER_LOADED_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.ClientObjectId"]
  pub const BASE_CHARA_VIEW_CLIENT_OBJECT_ID_OFFSET: usize = 12;
  #[doc = "source-name: CharaView.ClientObjectId"]
  pub unsafe fn base_chara_view_client_object_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CLIENT_OBJECT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.ClientObjectIndex"]
  pub const BASE_CHARA_VIEW_CLIENT_OBJECT_INDEX_OFFSET: usize = 16;
  #[doc = "source-name: CharaView.ClientObjectIndex"]
  pub unsafe fn base_chara_view_client_object_index_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_CLIENT_OBJECT_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.FreeCompanyCrestBitfield"]
  pub const BASE_CHARA_VIEW_FREE_COMPANY_CREST_BITFIELD_OFFSET: usize = 776;
  #[doc = "source-name: CharaView.FreeCompanyCrestBitfield"]
  pub unsafe fn base_chara_view_free_company_crest_bitfield_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_FREE_COMPANY_CREST_BITFIELD_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.IsInSanctumOfTheTwelve"]
  pub const BASE_CHARA_VIEW_IS_IN_SANCTUM_OF_THE_TWELVE_OFFSET: usize = 779;
  #[doc = "source-name: CharaView.IsInSanctumOfTheTwelve"]
  pub unsafe fn base_chara_view_is_in_sanctum_of_the_twelve_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_IS_IN_SANCTUM_OF_THE_TWELVE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.ModelData"]
  pub const BASE_CHARA_VIEW_MODEL_DATA_OFFSET: usize = 72;
  #[doc = "source-name: CharaView.ModelData"]
  pub unsafe fn base_chara_view_model_data_ptr(&self) -> *const crate::native::client::ui::misc::CharaViewModelData {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_MODEL_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.Race"]
  pub const BASE_CHARA_VIEW_RACE_OFFSET: usize = 224;
  #[doc = "source-name: CharaView.Race"]
  pub unsafe fn base_chara_view_race_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_RACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.Sex"]
  pub const BASE_CHARA_VIEW_SEX_OFFSET: usize = 228;
  #[doc = "source-name: CharaView.Sex"]
  pub unsafe fn base_chara_view_sex_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_SEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.State"]
  pub const BASE_CHARA_VIEW_STATE_OFFSET: usize = 8;
  #[doc = "source-name: CharaView.State"]
  pub unsafe fn base_chara_view_state_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.UnkE8"]
  pub const BASE_CHARA_VIEW_UNK_E8_OFFSET: usize = 232;
  #[doc = "source-name: CharaView.UnkE8"]
  pub unsafe fn base_chara_view_unk_e8_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_UNK_E8_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.VirtualTable"]
  pub const BASE_CHARA_VIEW_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: CharaView.VirtualTable"]
  pub unsafe fn base_chara_view_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::misc::chara_view_members::CharaViewVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView.ZoomRatio"]
  pub const BASE_CHARA_VIEW_ZOOM_RATIO_OFFSET: usize = 236;
  #[doc = "source-name: CharaView.ZoomRatio"]
  pub unsafe fn base_chara_view_zoom_ratio_ptr(&self) -> *const f32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW_ZOOM_RATIO_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MiragePrismMiragePlateCharaView {
  #[doc = "source-name: CharaView._items"]
  pub const BASE_CHARA_VIEW__ITEMS_OFFSET: usize = 248;
  #[doc = "source-name: CharaView._items"]
  pub unsafe fn base_chara_view__items_ptr(&self) -> *const [crate::native::client::ui::misc::CharaViewItem; 14] {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW__ITEMS_OFFSET)
      .cast()
  }
}
