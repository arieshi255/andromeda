// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct EmjModule {
  pub __storage: [u8; 208]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: DisableCharacterVoices"]
  pub const DISABLE_CHARACTER_VOICES_OFFSET: usize = 83;
  #[doc = "source-name: DisableCharacterVoices"]
  pub unsafe fn disable_character_voices(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DISABLE_CHARACTER_VOICES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DisableCharacterVoices"]
  pub unsafe fn set_disable_character_voices(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DISABLE_CHARACTER_VOICES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: EmjCostumeId"]
  pub const EMJ_COSTUME_ID_OFFSET: usize = 85;
  #[doc = "source-name: EmjCostumeId"]
  pub unsafe fn emj_costume_id(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EMJ_COSTUME_ID_OFFSET).cast())
  }
  #[doc = "source-name: EmjCostumeId"]
  pub unsafe fn set_emj_costume_id(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EMJ_COSTUME_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: EmjVoiceNpc"]
  pub const EMJ_VOICE_NPC_OFFSET: usize = 84;
  #[doc = "source-name: EmjVoiceNpc"]
  pub unsafe fn emj_voice_npc(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EMJ_VOICE_NPC_OFFSET).cast())
  }
  #[doc = "source-name: EmjVoiceNpc"]
  pub unsafe fn set_emj_voice_npc(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EMJ_VOICE_NPC_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: HideChatLog"]
  pub const HIDE_CHAT_LOG_OFFSET: usize = 75;
  #[doc = "source-name: HideChatLog"]
  pub unsafe fn hide_chat_log(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HIDE_CHAT_LOG_OFFSET).cast())
  }
  #[doc = "source-name: HideChatLog"]
  pub unsafe fn set_hide_chat_log(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HIDE_CHAT_LOG_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: HideDangerousTileMarker"]
  pub const HIDE_DANGEROUS_TILE_MARKER_OFFSET: usize = 74;
  #[doc = "source-name: HideDangerousTileMarker"]
  pub unsafe fn hide_dangerous_tile_marker(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HIDE_DANGEROUS_TILE_MARKER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HideDangerousTileMarker"]
  pub unsafe fn set_hide_dangerous_tile_marker(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HIDE_DANGEROUS_TILE_MARKER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: HideHints"]
  pub const HIDE_HINTS_OFFSET: usize = 73;
  #[doc = "source-name: HideHints"]
  pub unsafe fn hide_hints(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HIDE_HINTS_OFFSET).cast())
  }
  #[doc = "source-name: HideHints"]
  pub unsafe fn set_hide_hints(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HIDE_HINTS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: HideTileNames"]
  pub const HIDE_TILE_NAMES_OFFSET: usize = 78;
  #[doc = "source-name: HideTileNames"]
  pub unsafe fn hide_tile_names(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HIDE_TILE_NAMES_OFFSET).cast())
  }
  #[doc = "source-name: HideTileNames"]
  pub unsafe fn set_hide_tile_names(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HIDE_TILE_NAMES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: OthersPlayerNameSetting"]
  pub const OTHERS_PLAYER_NAME_SETTING_OFFSET: usize = 82;
  #[doc = "source-name: OthersPlayerNameSetting"]
  pub unsafe fn others_player_name_setting(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::OTHERS_PLAYER_NAME_SETTING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: OthersPlayerNameSetting"]
  pub unsafe fn set_others_player_name_setting(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::OTHERS_PLAYER_NAME_SETTING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: OwnPlayerNameSetting"]
  pub const OWN_PLAYER_NAME_SETTING_OFFSET: usize = 81;
  #[doc = "source-name: OwnPlayerNameSetting"]
  pub unsafe fn own_player_name_setting(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OWN_PLAYER_NAME_SETTING_OFFSET).cast())
  }
  #[doc = "source-name: OwnPlayerNameSetting"]
  pub unsafe fn set_own_player_name_setting(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::OWN_PLAYER_NAME_SETTING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: ShowHighResolutionLayout"]
  pub const SHOW_HIGH_RESOLUTION_LAYOUT_OFFSET: usize = 79;
  #[doc = "source-name: ShowHighResolutionLayout"]
  pub unsafe fn show_high_resolution_layout(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SHOW_HIGH_RESOLUTION_LAYOUT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ShowHighResolutionLayout"]
  pub unsafe fn set_show_high_resolution_layout(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOW_HIGH_RESOLUTION_LAYOUT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: ShowTraditionalDoraIndicator"]
  pub const SHOW_TRADITIONAL_DORA_INDICATOR_OFFSET: usize = 80;
  #[doc = "source-name: ShowTraditionalDoraIndicator"]
  pub unsafe fn show_traditional_dora_indicator(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SHOW_TRADITIONAL_DORA_INDICATOR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ShowTraditionalDoraIndicator"]
  pub unsafe fn set_show_traditional_dora_indicator(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHOW_TRADITIONAL_DORA_INDICATOR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: TileSet"]
  pub const TILE_SET_OFFSET: usize = 72;
  #[doc = "source-name: TileSet"]
  pub unsafe fn tile_set(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TILE_SET_OFFSET).cast())
  }
  #[doc = "source-name: TileSet"]
  pub unsafe fn set_tile_set(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TILE_SET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: Unk4C"]
  pub const UNK4C_OFFSET: usize = 76;
  #[doc = "source-name: Unk4C"]
  pub unsafe fn unk4c(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK4C_OFFSET).cast())
  }
  #[doc = "source-name: Unk4C"]
  pub unsafe fn set_unk4c(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK4C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: Unk4D"]
  pub const UNK4D_OFFSET: usize = 77;
  #[doc = "source-name: Unk4D"]
  pub unsafe fn unk4d(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK4D_OFFSET).cast())
  }
  #[doc = "source-name: Unk4D"]
  pub unsafe fn set_unk4d(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK4D_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: Unk58"]
  pub const UNK58_OFFSET: usize = 88;
  #[doc = "source-name: Unk58"]
  pub unsafe fn unk58(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK58_OFFSET).cast())
  }
  #[doc = "source-name: Unk58"]
  pub unsafe fn set_unk58(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK58_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: Unk5C"]
  pub const UNK5C_OFFSET: usize = 92;
  #[doc = "source-name: Unk5C"]
  pub unsafe fn unk5c(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK5C_OFFSET).cast())
  }
  #[doc = "source-name: Unk5C"]
  pub unsafe fn set_unk5c(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK5C_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: UserFileEvent"]
  pub const USER_FILE_EVENT_OFFSET: usize = 0;
  #[doc = "source-name: UserFileEvent"]
  pub unsafe fn user_file_event(&self) -> crate::native::client::ui::misc::user_file_manager_members::UserFileEvent {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::USER_FILE_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: UserFileEvent"]
  pub unsafe fn set_user_file_event(
    &mut self,
    value: crate::native::client::ui::misc::user_file_manager_members::UserFileEvent
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::USER_FILE_EVENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::misc::emj_module_members::EmjModuleVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::misc::emj_module_members::EmjModuleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: _seenCostumeBitflags"]
  pub const _SEEN_COSTUME_BITFLAGS_OFFSET: usize = 204;
  #[doc = "source-name: _seenCostumeBitflags"]
  pub unsafe fn _seen_costume_bitflags(&self) -> [u8; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SEEN_COSTUME_BITFLAGS_OFFSET).cast())
  }
  #[doc = "source-name: _seenCostumeBitflags"]
  pub unsafe fn set__seen_costume_bitflags(&mut self, value: [u8; 4]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_SEEN_COSTUME_BITFLAGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: _seenVoiceBitflags"]
  pub const _SEEN_VOICE_BITFLAGS_OFFSET: usize = 200;
  #[doc = "source-name: _seenVoiceBitflags"]
  pub unsafe fn _seen_voice_bitflags(&self) -> [u8; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_SEEN_VOICE_BITFLAGS_OFFSET).cast())
  }
  #[doc = "source-name: _seenVoiceBitflags"]
  pub unsafe fn set__seen_voice_bitflags(&mut self, value: [u8; 4]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_SEEN_VOICE_BITFLAGS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: _unk68"]
  pub const _UNK68_OFFSET: usize = 104;
  #[doc = "source-name: _unk68"]
  pub unsafe fn _unk68(&self) -> [i32; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK68_OFFSET).cast())
  }
  #[doc = "source-name: _unk68"]
  pub unsafe fn set__unk68(&mut self, value: [i32; 16]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UNK68_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: _unkA8"]
  pub const _UNK_A8_OFFSET: usize = 168;
  #[doc = "source-name: _unkA8"]
  pub unsafe fn _unk_a8(&self) -> [i16; 3] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK_A8_OFFSET).cast())
  }
  #[doc = "source-name: _unkA8"]
  pub unsafe fn set__unk_a8(&mut self, value: [i16; 3]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_UNK_A8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: UserFileEvent.CharacterContentId"]
  pub const BASE_USER_FILE_EVENT_CHARACTER_CONTENT_ID_OFFSET: usize = 8;
  #[doc = "source-name: UserFileEvent.CharacterContentId"]
  pub unsafe fn base_user_file_event_character_content_id_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_CHARACTER_CONTENT_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: UserFileEvent.HasChanges"]
  pub const BASE_USER_FILE_EVENT_HAS_CHANGES_OFFSET: usize = 68;
  #[doc = "source-name: UserFileEvent.HasChanges"]
  pub unsafe fn base_user_file_event_has_changes_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_HAS_CHANGES_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: UserFileEvent.IsSavePending"]
  pub const BASE_USER_FILE_EVENT_IS_SAVE_PENDING_OFFSET: usize = 69;
  #[doc = "source-name: UserFileEvent.IsSavePending"]
  pub unsafe fn base_user_file_event_is_save_pending_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_IS_SAVE_PENDING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: UserFileEvent.IsVirtual"]
  pub const BASE_USER_FILE_EVENT_IS_VIRTUAL_OFFSET: usize = 70;
  #[doc = "source-name: UserFileEvent.IsVirtual"]
  pub unsafe fn base_user_file_event_is_virtual_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_IS_VIRTUAL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: UserFileEvent.TempDataBytesWritten"]
  pub const BASE_USER_FILE_EVENT_TEMP_DATA_BYTES_WRITTEN_OFFSET: usize = 32;
  #[doc = "source-name: UserFileEvent.TempDataBytesWritten"]
  pub unsafe fn base_user_file_event_temp_data_bytes_written_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_TEMP_DATA_BYTES_WRITTEN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: UserFileEvent.TempDataPtr"]
  pub const BASE_USER_FILE_EVENT_TEMP_DATA_PTR_OFFSET: usize = 24;
  #[doc = "source-name: UserFileEvent.TempDataPtr"]
  pub unsafe fn base_user_file_event_temp_data_ptr_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_TEMP_DATA_PTR_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: UserFileEvent.Unk3C"]
  pub const BASE_USER_FILE_EVENT_UNK3C_OFFSET: usize = 60;
  #[doc = "source-name: UserFileEvent.Unk3C"]
  pub unsafe fn base_user_file_event_unk3c_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_UNK3C_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: UserFileEvent.Unk40"]
  pub const BASE_USER_FILE_EVENT_UNK40_OFFSET: usize = 64;
  #[doc = "source-name: UserFileEvent.Unk40"]
  pub unsafe fn base_user_file_event_unk40_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_UNK40_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: UserFileEvent.UserFileManager"]
  pub const BASE_USER_FILE_EVENT_USER_FILE_MANAGER_OFFSET: usize = 16;
  #[doc = "source-name: UserFileEvent.UserFileManager"]
  pub unsafe fn base_user_file_event_user_file_manager_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_USER_FILE_MANAGER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: UserFileEvent.VirtualTable"]
  pub const BASE_USER_FILE_EVENT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: UserFileEvent.VirtualTable"]  pub unsafe fn base_user_file_event_virtual_table_ptr(&self) -> *const *mut crate::native::client::ui::misc::user_file_manager_members::user_file_event_members::UserFileEventVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl EmjModule {
  #[doc = "source-name: UserFileEvent._fileName"]
  pub const BASE_USER_FILE_EVENT__FILE_NAME_OFFSET: usize = 48;
  #[doc = "source-name: UserFileEvent._fileName"]
  pub unsafe fn base_user_file_event__file_name_ptr(&self) -> *const [u8; 12] {
    (self as *const Self as *const u8)
      .add(Self::BASE_USER_FILE_EVENT__FILE_NAME_OFFSET)
      .cast()
  }
}
