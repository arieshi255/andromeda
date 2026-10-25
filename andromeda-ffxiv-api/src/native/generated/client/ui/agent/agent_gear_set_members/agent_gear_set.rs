// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct ContextMenuParam {
  #[doc = "source-name: Unk0"]
  pub unk0: i32,
  #[doc = "source-name: EventId"]
  pub event_id: i32,
  #[doc = "source-name: GearSetId"]
  pub gear_set_id: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct GearsetCharaView {
  pub __storage: [u8; 816]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetCharaView {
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
impl GearsetCharaView {
  #[doc = "source-name: CharacterDisplayMode"]
  pub const CHARACTER_DISPLAY_MODE_OFFSET: usize = 800;
  #[doc = "source-name: CharacterDisplayMode"]
  pub unsafe fn character_display_mode(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARACTER_DISPLAY_MODE_OFFSET).cast())
  }
  #[doc = "source-name: CharacterDisplayMode"]
  pub unsafe fn set_character_display_mode(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARACTER_DISPLAY_MODE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetCharaView {
  #[doc = "source-name: CloseVisor"]
  pub const CLOSE_VISOR_OFFSET: usize = 796;
  #[doc = "source-name: CloseVisor"]
  pub unsafe fn close_visor(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLOSE_VISOR_OFFSET).cast())
  }
  #[doc = "source-name: CloseVisor"]
  pub unsafe fn set_close_visor(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CLOSE_VISOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetCharaView {
  #[doc = "source-name: DrawWeapon"]
  pub const DRAW_WEAPON_OFFSET: usize = 799;
  #[doc = "source-name: DrawWeapon"]
  pub unsafe fn draw_weapon(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAW_WEAPON_OFFSET).cast())
  }
  #[doc = "source-name: DrawWeapon"]
  pub unsafe fn set_draw_weapon(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAW_WEAPON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetCharaView {
  #[doc = "source-name: Gearset"]
  pub const GEARSET_OFFSET: usize = 808;
  #[doc = "source-name: Gearset"]
  pub unsafe fn gearset(&self) -> *mut crate::native::client::ui::misc::rapture_gearset_module_members::GearsetEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GEARSET_OFFSET).cast())
  }
  #[doc = "source-name: Gearset"]
  pub unsafe fn set_gearset(
    &mut self,
    value: *mut crate::native::client::ui::misc::rapture_gearset_module_members::GearsetEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GEARSET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetCharaView {
  #[doc = "source-name: HeadgearHidden"]
  pub const HEADGEAR_HIDDEN_OFFSET: usize = 794;
  #[doc = "source-name: HeadgearHidden"]
  pub unsafe fn headgear_hidden(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HEADGEAR_HIDDEN_OFFSET).cast())
  }
  #[doc = "source-name: HeadgearHidden"]
  pub unsafe fn set_headgear_hidden(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HEADGEAR_HIDDEN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetCharaView {
  #[doc = "source-name: HideVisor"]
  pub const HIDE_VISOR_OFFSET: usize = 794;
  #[doc = "source-name: HideVisor"]
  pub unsafe fn hide_visor(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HIDE_VISOR_OFFSET).cast())
  }
  #[doc = "source-name: HideVisor"]
  pub unsafe fn set_hide_visor(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HIDE_VISOR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetCharaView {
  #[doc = "source-name: HideWeapon"]
  pub const HIDE_WEAPON_OFFSET: usize = 795;
  #[doc = "source-name: HideWeapon"]
  pub unsafe fn hide_weapon(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HIDE_WEAPON_OFFSET).cast())
  }
  #[doc = "source-name: HideWeapon"]
  pub unsafe fn set_hide_weapon(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HIDE_WEAPON_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetCharaView {
  #[doc = "source-name: UpdateItems"]
  pub const UPDATE_ITEMS_OFFSET: usize = 793;
  #[doc = "source-name: UpdateItems"]
  pub unsafe fn update_items(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_ITEMS_OFFSET).cast())
  }
  #[doc = "source-name: UpdateItems"]
  pub unsafe fn set_update_items(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UPDATE_ITEMS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetCharaView {
  #[doc = "source-name: UpdateVisibility"]
  pub const UPDATE_VISIBILITY_OFFSET: usize = 792;
  #[doc = "source-name: UpdateVisibility"]
  pub unsafe fn update_visibility(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UPDATE_VISIBILITY_OFFSET).cast())
  }
  #[doc = "source-name: UpdateVisibility"]
  pub unsafe fn set_update_visibility(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UPDATE_VISIBILITY_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetCharaView {
  #[doc = "source-name: VieraEarsHidden"]
  pub const VIERA_EARS_HIDDEN_OFFSET: usize = 797;
  #[doc = "source-name: VieraEarsHidden"]
  pub unsafe fn viera_ears_hidden(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIERA_EARS_HIDDEN_OFFSET).cast())
  }
  #[doc = "source-name: VieraEarsHidden"]
  pub unsafe fn set_viera_ears_hidden(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIERA_EARS_HIDDEN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetCharaView {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::ui::agent::agent_gear_set_members::gearset_chara_view_members::GearsetCharaViewVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_gear_set_members::gearset_chara_view_members::GearsetCharaViewVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetCharaView {
  #[doc = "source-name: VisorClosed"]
  pub const VISOR_CLOSED_OFFSET: usize = 796;
  #[doc = "source-name: VisorClosed"]
  pub unsafe fn visor_closed(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VISOR_CLOSED_OFFSET).cast())
  }
  #[doc = "source-name: VisorClosed"]
  pub unsafe fn set_visor_closed(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::VISOR_CLOSED_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetCharaView {
  #[doc = "source-name: WeaponHidden"]
  pub const WEAPON_HIDDEN_OFFSET: usize = 795;
  #[doc = "source-name: WeaponHidden"]
  pub unsafe fn weapon_hidden(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WEAPON_HIDDEN_OFFSET).cast())
  }
  #[doc = "source-name: WeaponHidden"]
  pub unsafe fn set_weapon_hidden(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WEAPON_HIDDEN_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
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
impl GearsetCharaView {
  #[doc = "source-name: CharaView._items"]
  pub const BASE_CHARA_VIEW__ITEMS_OFFSET: usize = 248;
  #[doc = "source-name: CharaView._items"]
  pub unsafe fn base_chara_view__items_ptr(&self) -> *const [crate::native::client::ui::misc::CharaViewItem; 14] {
    (self as *const Self as *const u8)
      .add(Self::BASE_CHARA_VIEW__ITEMS_OFFSET)
      .cast()
  }
}
