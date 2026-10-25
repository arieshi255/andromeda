// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AgentLobby {
  pub __storage: [u8; 9176]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: AgentInterface"]
  pub const AGENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn agent_interface(&self) -> crate::native::client::ui::agent::AgentInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AgentInterface"]
  pub unsafe fn set_agent_interface(&mut self, value: crate::native::client::ui::agent::AgentInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AGENT_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: AtkMessageBoxEvent"]
  pub const ATK_MESSAGE_BOX_EVENT_OFFSET: usize = 40;
  #[doc = "source-name: AtkMessageBoxEvent"]
  pub unsafe fn atk_message_box_event(
    &self
  ) -> crate::native::component::gui::atk_message_box_manager_members::AtkMessageBoxEvent {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_MESSAGE_BOX_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: AtkMessageBoxEvent"]
  pub unsafe fn set_atk_message_box_event(
    &mut self,
    value: crate::native::component::gui::atk_message_box_manager_members::AtkMessageBoxEvent
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_MESSAGE_BOX_EVENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: CharaMakeDataImportAddonId"]
  pub const CHARA_MAKE_DATA_IMPORT_ADDON_ID_OFFSET: usize = 4732;
  #[doc = "source-name: CharaMakeDataImportAddonId"]
  pub unsafe fn chara_make_data_import_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CHARA_MAKE_DATA_IMPORT_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CharaMakeDataImportAddonId"]
  pub unsafe fn set_chara_make_data_import_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARA_MAKE_DATA_IMPORT_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: CharaSelectAddonId"]
  pub const CHARA_SELECT_ADDON_ID_OFFSET: usize = 4728;
  #[doc = "source-name: CharaSelectAddonId"]
  pub unsafe fn chara_select_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CHARA_SELECT_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: CharaSelectAddonId"]
  pub unsafe fn set_chara_select_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CHARA_SELECT_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: ConnectingToDatacenterString"]
  pub const CONNECTING_TO_DATACENTER_STRING_OFFSET: usize = 3168;
  #[doc = "source-name: ConnectingToDatacenterString"]
  pub unsafe fn connecting_to_datacenter_string(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CONNECTING_TO_DATACENTER_STRING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ConnectingToDatacenterString"]
  pub unsafe fn set_connecting_to_datacenter_string(
    &mut self,
    value: crate::native::client::system::string::Utf8String
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CONNECTING_TO_DATACENTER_STRING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: CreateNewCharacterDialogAddonId"]
  pub const CREATE_NEW_CHARACTER_DIALOG_ADDON_ID_OFFSET: usize = 4744;
  #[doc = "source-name: CreateNewCharacterDialogAddonId"]
  pub unsafe fn create_new_character_dialog_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CREATE_NEW_CHARACTER_DIALOG_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CreateNewCharacterDialogAddonId"]
  pub unsafe fn set_create_new_character_dialog_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CREATE_NEW_CHARACTER_DIALOG_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: DataCenter"]
  pub const DATA_CENTER_OFFSET: usize = 4688;
  #[doc = "source-name: DataCenter"]
  pub unsafe fn data_center(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_CENTER_OFFSET).cast())
  }
  #[doc = "source-name: DataCenter"]
  pub unsafe fn set_data_center(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_CENTER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: DialogAddonId"]
  pub const DIALOG_ADDON_ID_OFFSET: usize = 4696;
  #[doc = "source-name: DialogAddonId"]
  pub unsafe fn dialog_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIALOG_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: DialogAddonId"]
  pub unsafe fn set_dialog_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DIALOG_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: DialogAddonId2"]
  pub const DIALOG_ADDON_ID2_OFFSET: usize = 4700;
  #[doc = "source-name: DialogAddonId2"]
  pub unsafe fn dialog_addon_id2(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIALOG_ADDON_ID2_OFFSET).cast())
  }
  #[doc = "source-name: DialogAddonId2"]
  pub unsafe fn set_dialog_addon_id2(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DIALOG_ADDON_ID2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: DisplayedCharacterIndex"]
  pub const DISPLAYED_CHARACTER_INDEX_OFFSET: usize = 4673;
  #[doc = "source-name: DisplayedCharacterIndex"]
  pub unsafe fn displayed_character_index(&self) -> i8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DISPLAYED_CHARACTER_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DisplayedCharacterIndex"]
  pub unsafe fn set_displayed_character_index(&mut self, value: i8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DISPLAYED_CHARACTER_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: DisplayedVersionString"]
  pub const DISPLAYED_VERSION_STRING_OFFSET: usize = 3400;
  #[doc = "source-name: DisplayedVersionString"]
  pub unsafe fn displayed_version_string(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::DISPLAYED_VERSION_STRING_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: DisplayedVersionString"]
  pub unsafe fn set_displayed_version_string(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DISPLAYED_VERSION_STRING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: ErrorSheet"]
  pub const ERROR_SHEET_OFFSET: usize = 2688;
  #[doc = "source-name: ErrorSheet"]
  pub unsafe fn error_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ERROR_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: ErrorSheet"]
  pub unsafe fn set_error_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ERROR_SHEET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: FramesUntilLogout"]
  pub const FRAMES_UNTIL_LOGOUT_OFFSET: usize = 4813;
  #[doc = "source-name: FramesUntilLogout"]
  pub unsafe fn frames_until_logout(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FRAMES_UNTIL_LOGOUT_OFFSET).cast())
  }
  #[doc = "source-name: FramesUntilLogout"]
  pub unsafe fn set_frames_until_logout(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::FRAMES_UNTIL_LOGOUT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: GameSession"]
  pub const GAME_SESSION_OFFSET: usize = 3528;
  #[doc = "source-name: GameSession"]
  pub unsafe fn game_session(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GAME_SESSION_OFFSET).cast())
  }
  #[doc = "source-name: GameSession"]
  pub unsafe fn set_game_session(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GAME_SESSION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: HasShownCharacterNotFound"]
  pub const HAS_SHOWN_CHARACTER_NOT_FOUND_OFFSET: usize = 9084;
  #[doc = "source-name: HasShownCharacterNotFound"]
  pub unsafe fn has_shown_character_not_found(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HAS_SHOWN_CHARACTER_NOT_FOUND_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HasShownCharacterNotFound"]
  pub unsafe fn set_has_shown_character_not_found(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HAS_SHOWN_CHARACTER_NOT_FOUND_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: HoveredCharacterContentId"]
  pub const HOVERED_CHARACTER_CONTENT_ID_OFFSET: usize = 4680;
  #[doc = "source-name: HoveredCharacterContentId"]
  pub unsafe fn hovered_character_content_id(&self) -> u64 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HOVERED_CHARACTER_CONTENT_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HoveredCharacterContentId"]
  pub unsafe fn set_hovered_character_content_id(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HOVERED_CHARACTER_CONTENT_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: HoveredCharacterIndex"]
  pub const HOVERED_CHARACTER_INDEX_OFFSET: usize = 4813;
  #[doc = "source-name: HoveredCharacterIndex"]
  pub unsafe fn hovered_character_index(&self) -> i8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOVERED_CHARACTER_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: HoveredCharacterIndex"]
  pub unsafe fn set_hovered_character_index(&mut self, value: i8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HOVERED_CHARACTER_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: IdleTime"]
  pub const IDLE_TIME_OFFSET: usize = 4776;
  #[doc = "source-name: IdleTime"]
  pub unsafe fn idle_time(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IDLE_TIME_OFFSET).cast())
  }
  #[doc = "source-name: IdleTime"]
  pub unsafe fn set_idle_time(&mut self, value: i64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IDLE_TIME_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: IsLoggedIn"]
  pub const IS_LOGGED_IN_OFFSET: usize = 4824;
  #[doc = "source-name: IsLoggedIn"]
  pub unsafe fn is_logged_in(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_LOGGED_IN_OFFSET).cast())
  }
  #[doc = "source-name: IsLoggedIn"]
  pub unsafe fn set_is_logged_in(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_LOGGED_IN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: IsLoggedIntoZone"]
  pub const IS_LOGGED_INTO_ZONE_OFFSET: usize = 4825;
  #[doc = "source-name: IsLoggedIntoZone"]
  pub unsafe fn is_logged_into_zone(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_LOGGED_INTO_ZONE_OFFSET).cast())
  }
  #[doc = "source-name: IsLoggedIntoZone"]
  pub unsafe fn set_is_logged_into_zone(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_LOGGED_INTO_ZONE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: LoadPreviouslySavedAppearanceDataDialogAddonId"]
  pub const LOAD_PREVIOUSLY_SAVED_APPEARANCE_DATA_DIALOG_ADDON_ID_OFFSET: usize = 4736;
  #[doc = "source-name: LoadPreviouslySavedAppearanceDataDialogAddonId"]
  pub unsafe fn load_previously_saved_appearance_data_dialog_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LOAD_PREVIOUSLY_SAVED_APPEARANCE_DATA_DIALOG_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LoadPreviouslySavedAppearanceDataDialogAddonId"]
  pub unsafe fn set_load_previously_saved_appearance_data_dialog_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LOAD_PREVIOUSLY_SAVED_APPEARANCE_DATA_DIALOG_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: LoadSavedCharacterCreationDataDialogAddonId"]
  pub const LOAD_SAVED_CHARACTER_CREATION_DATA_DIALOG_ADDON_ID_OFFSET: usize = 4740;
  #[doc = "source-name: LoadSavedCharacterCreationDataDialogAddonId"]
  pub unsafe fn load_saved_character_creation_data_dialog_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LOAD_SAVED_CHARACTER_CREATION_DATA_DIALOG_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LoadSavedCharacterCreationDataDialogAddonId"]
  pub unsafe fn set_load_saved_character_creation_data_dialog_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LOAD_SAVED_CHARACTER_CREATION_DATA_DIALOG_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: LobbyData"]
  pub const LOBBY_DATA_OFFSET: usize = 64;
  #[doc = "source-name: LobbyData"]
  pub unsafe fn lobby_data(&self) -> crate::native::client::ui::agent::LobbyData {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOBBY_DATA_OFFSET).cast())
  }
  #[doc = "source-name: LobbyData"]
  pub unsafe fn set_lobby_data(&mut self, value: crate::native::client::ui::agent::LobbyData) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOBBY_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: LobbyScreenTextAddonId"]
  pub const LOBBY_SCREEN_TEXT_ADDON_ID_OFFSET: usize = 4704;
  #[doc = "source-name: LobbyScreenTextAddonId"]
  pub unsafe fn lobby_screen_text_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LOBBY_SCREEN_TEXT_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LobbyScreenTextAddonId"]
  pub unsafe fn set_lobby_screen_text_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LOBBY_SCREEN_TEXT_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: LobbySheet"]
  pub const LOBBY_SHEET_OFFSET: usize = 2696;
  #[doc = "source-name: LobbySheet"]
  pub unsafe fn lobby_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOBBY_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: LobbySheet"]
  pub unsafe fn set_lobby_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOBBY_SHEET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: LobbyTextParameters"]
  pub const LOBBY_TEXT_PARAMETERS_OFFSET: usize = 2712;
  #[doc = "source-name: LobbyTextParameters"]
  pub unsafe fn lobby_text_parameters(
    &self
  ) -> crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOBBY_TEXT_PARAMETERS_OFFSET).cast())
  }
  #[doc = "source-name: LobbyTextParameters"]
  pub unsafe fn set_lobby_text_parameters(
    &mut self,
    value: crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LOBBY_TEXT_PARAMETERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: LobbyUIStage"]
  pub const LOBBY_UI_STAGE_OFFSET: usize = 4767;
  #[doc = "source-name: LobbyUIStage"]
  pub unsafe fn lobby_ui_stage(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOBBY_UI_STAGE_OFFSET).cast())
  }
  #[doc = "source-name: LobbyUIStage"]
  pub unsafe fn set_lobby_ui_stage(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOBBY_UI_STAGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: LobbyUpdateStage"]
  pub const LOBBY_UPDATE_STAGE_OFFSET: usize = 4764;
  #[doc = "source-name: LobbyUpdateStage"]
  pub unsafe fn lobby_update_stage(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOBBY_UPDATE_STAGE_OFFSET).cast())
  }
  #[doc = "source-name: LobbyUpdateStage"]
  pub unsafe fn set_lobby_update_stage(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOBBY_UPDATE_STAGE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: LobbyWKTAddonId"]
  pub const LOBBY_WKT_ADDON_ID_OFFSET: usize = 4748;
  #[doc = "source-name: LobbyWKTAddonId"]
  pub unsafe fn lobby_wkt_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOBBY_WKT_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: LobbyWKTAddonId"]
  pub unsafe fn set_lobby_wkt_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOBBY_WKT_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: LogoAddonId"]
  pub const LOGO_ADDON_ID_OFFSET: usize = 4708;
  #[doc = "source-name: LogoAddonId"]
  pub unsafe fn logo_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOGO_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: LogoAddonId"]
  pub unsafe fn set_logo_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOGO_ADDON_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: LogoutCallbackInterface"]
  pub const LOGOUT_CALLBACK_INTERFACE_OFFSET: usize = 48;
  #[doc = "source-name: LogoutCallbackInterface"]
  pub unsafe fn logout_callback_interface(&self) -> crate::native::application::network::LogoutCallbackInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LOGOUT_CALLBACK_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LogoutCallbackInterface"]
  pub unsafe fn set_logout_callback_interface(
    &mut self,
    value: crate::native::application::network::LogoutCallbackInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LOGOUT_CALLBACK_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: LogoutParams"]
  pub const LOGOUT_PARAMS_OFFSET: usize = 5136;
  #[doc = "source-name: LogoutParams"]
  pub unsafe fn logout_params(
    &self
  ) -> crate::native::application::network::logout_callback_interface_members::LogoutParams {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOGOUT_PARAMS_OFFSET).cast())
  }
  #[doc = "source-name: LogoutParams"]
  pub unsafe fn set_logout_params(
    &mut self,
    value: crate::native::application::network::logout_callback_interface_members::LogoutParams
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LOGOUT_PARAMS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: LogoutShouldCloseGame"]
  pub const LOGOUT_SHOULD_CLOSE_GAME_OFFSET: usize = 4827;
  #[doc = "source-name: LogoutShouldCloseGame"]
  pub unsafe fn logout_should_close_game(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::LOGOUT_SHOULD_CLOSE_GAME_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: LogoutShouldCloseGame"]
  pub unsafe fn set_logout_should_close_game(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LOGOUT_SHOULD_CLOSE_GAME_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: NetworkModuleProxy"]
  pub const NETWORK_MODULE_PROXY_OFFSET: usize = 2704;
  #[doc = "source-name: NetworkModuleProxy"]
  pub unsafe fn network_module_proxy(&self) -> *mut crate::native::client::network::NetworkModuleProxy {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NETWORK_MODULE_PROXY_OFFSET).cast())
  }
  #[doc = "source-name: NetworkModuleProxy"]
  pub unsafe fn set_network_module_proxy(&mut self, value: *mut crate::native::client::network::NetworkModuleProxy) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::NETWORK_MODULE_PROXY_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: QueuePosition"]
  pub const QUEUE_POSITION_OFFSET: usize = 4808;
  #[doc = "source-name: QueuePosition"]
  pub unsafe fn queue_position(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::QUEUE_POSITION_OFFSET).cast())
  }
  #[doc = "source-name: QueuePosition"]
  pub unsafe fn set_queue_position(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::QUEUE_POSITION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: QueueTimeSinceLastUpdate"]
  pub const QUEUE_TIME_SINCE_LAST_UPDATE_OFFSET: usize = 4792;
  #[doc = "source-name: QueueTimeSinceLastUpdate"]
  pub unsafe fn queue_time_since_last_update(&self) -> i64 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::QUEUE_TIME_SINCE_LAST_UPDATE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: QueueTimeSinceLastUpdate"]
  pub unsafe fn set_queue_time_since_last_update(&mut self, value: i64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::QUEUE_TIME_SINCE_LAST_UPDATE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: RequestContentId"]
  pub const REQUEST_CONTENT_ID_OFFSET: usize = 5104;
  #[doc = "source-name: RequestContentId"]
  pub unsafe fn request_content_id(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REQUEST_CONTENT_ID_OFFSET).cast())
  }
  #[doc = "source-name: RequestContentId"]
  pub unsafe fn set_request_content_id(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::REQUEST_CONTENT_ID_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: SelectedCharacterContentId"]
  pub const SELECTED_CHARACTER_CONTENT_ID_OFFSET: usize = 4816;
  #[doc = "source-name: SelectedCharacterContentId"]
  pub unsafe fn selected_character_content_id(&self) -> u64 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_CHARACTER_CONTENT_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedCharacterContentId"]
  pub unsafe fn set_selected_character_content_id(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_CHARACTER_CONTENT_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: SelectedCharacterIndex"]
  pub const SELECTED_CHARACTER_INDEX_OFFSET: usize = 4673;
  #[doc = "source-name: SelectedCharacterIndex"]
  pub unsafe fn selected_character_index(&self) -> u8 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SELECTED_CHARACTER_INDEX_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: SelectedCharacterIndex"]
  pub unsafe fn set_selected_character_index(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SELECTED_CHARACTER_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: ServiceAccountIndex"]
  pub const SERVICE_ACCOUNT_INDEX_OFFSET: usize = 4672;
  #[doc = "source-name: ServiceAccountIndex"]
  pub unsafe fn service_account_index(&self) -> i8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SERVICE_ACCOUNT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ServiceAccountIndex"]
  pub unsafe fn set_service_account_index(&mut self, value: i8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SERVICE_ACCOUNT_INDEX_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: TemporaryLocked"]
  pub const TEMPORARY_LOCKED_OFFSET: usize = 5080;
  #[doc = "source-name: TemporaryLocked"]
  pub unsafe fn temporary_locked(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEMPORARY_LOCKED_OFFSET).cast())
  }
  #[doc = "source-name: TemporaryLocked"]
  pub unsafe fn set_temporary_locked(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEMPORARY_LOCKED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: TitleConnectAddonId"]
  pub const TITLE_CONNECT_ADDON_ID_OFFSET: usize = 4724;
  #[doc = "source-name: TitleConnectAddonId"]
  pub unsafe fn title_connect_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TITLE_CONNECT_ADDON_ID_OFFSET).cast())
  }
  #[doc = "source-name: TitleConnectAddonId"]
  pub unsafe fn set_title_connect_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TITLE_CONNECT_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: TitleDCWorldMapAddonId"]
  pub const TITLE_DC_WORLD_MAP_ADDON_ID_OFFSET: usize = 4712;
  #[doc = "source-name: TitleDCWorldMapAddonId"]
  pub unsafe fn title_dc_world_map_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TITLE_DC_WORLD_MAP_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TitleDCWorldMapAddonId"]
  pub unsafe fn set_title_dc_world_map_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TITLE_DC_WORLD_MAP_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: TitleGameVersionAddonId"]
  pub const TITLE_GAME_VERSION_ADDON_ID_OFFSET: usize = 4720;
  #[doc = "source-name: TitleGameVersionAddonId"]
  pub unsafe fn title_game_version_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TITLE_GAME_VERSION_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TitleGameVersionAddonId"]
  pub unsafe fn set_title_game_version_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TITLE_GAME_VERSION_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: TitleMovieSelectorAddonId"]
  pub const TITLE_MOVIE_SELECTOR_ADDON_ID_OFFSET: usize = 4716;
  #[doc = "source-name: TitleMovieSelectorAddonId"]
  pub unsafe fn title_movie_selector_addon_id(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::TITLE_MOVIE_SELECTOR_ADDON_ID_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: TitleMovieSelectorAddonId"]
  pub unsafe fn set_title_movie_selector_addon_id(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TITLE_MOVIE_SELECTOR_ADDON_ID_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: UnkStringCC8"]
  pub const UNK_STRING_CC8_OFFSET: usize = 3272;
  #[doc = "source-name: UnkStringCC8"]
  pub unsafe fn unk_string_cc8(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_STRING_CC8_OFFSET).cast())
  }
  #[doc = "source-name: UnkStringCC8"]
  pub unsafe fn set_unk_string_cc8(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UNK_STRING_CC8_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: VersionStrings"]
  pub const VERSION_STRINGS_OFFSET: usize = 3376;
  #[doc = "source-name: VersionStrings"]
  pub unsafe fn version_strings(
    &self
  ) -> crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_string_utf8string {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VERSION_STRINGS_OFFSET).cast())
  }
  #[doc = "source-name: VersionStrings"]
  pub unsafe fn set_version_strings(
    &mut self,
    value: crate::native::std::StdVector__ffxivclientstructs_ffxiv_client_system_string_utf8string
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VERSION_STRINGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::agent::agent_lobby_members::AgentLobbyVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::agent::agent_lobby_members::AgentLobbyVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: WorldId"]
  pub const WORLD_ID_OFFSET: usize = 4692;
  #[doc = "source-name: WorldId"]
  pub unsafe fn world_id(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WORLD_ID_OFFSET).cast())
  }
  #[doc = "source-name: WorldId"]
  pub unsafe fn set_world_id(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WORLD_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: WorldIndex"]
  pub const WORLD_INDEX_OFFSET: usize = 4690;
  #[doc = "source-name: WorldIndex"]
  pub unsafe fn world_index(&self) -> i16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WORLD_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: WorldIndex"]
  pub unsafe fn set_world_index(&mut self, value: i16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WORLD_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: ZoneLoginCallbackInterface"]
  pub const ZONE_LOGIN_CALLBACK_INTERFACE_OFFSET: usize = 56;
  #[doc = "source-name: ZoneLoginCallbackInterface"]
  pub unsafe fn zone_login_callback_interface(
    &self
  ) -> crate::native::application::network::ZoneLoginCallbackInterface {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ZONE_LOGIN_CALLBACK_INTERFACE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ZoneLoginCallbackInterface"]
  pub unsafe fn set_zone_login_callback_interface(
    &mut self,
    value: crate::native::application::network::ZoneLoginCallbackInterface
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ZONE_LOGIN_CALLBACK_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: _tempUtf8Strings"]
  pub const _TEMP_UTF8_STRINGS_OFFSET: usize = 2752;
  #[doc = "source-name: _tempUtf8Strings"]
  pub unsafe fn _temp_utf8_strings(&self) -> [crate::native::client::system::string::Utf8String; 4] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TEMP_UTF8_STRINGS_OFFSET).cast())
  }
  #[doc = "source-name: _tempUtf8Strings"]
  pub unsafe fn set__temp_utf8_strings(&mut self, value: [crate::native::client::system::string::Utf8String; 4]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TEMP_UTF8_STRINGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: _unkUtf8Strings"]
  pub const _UNK_UTF8_STRINGS_OFFSET: usize = 3632;
  #[doc = "source-name: _unkUtf8Strings"]
  pub unsafe fn _unk_utf8_strings(&self) -> [crate::native::client::system::string::Utf8String; 7] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK_UTF8_STRINGS_OFFSET).cast())
  }
  #[doc = "source-name: _unkUtf8Strings"]
  pub unsafe fn set__unk_utf8_strings(&mut self, value: [crate::native::client::system::string::Utf8String; 7]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_UNK_UTF8_STRINGS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: AgentInterface.AddonId"]
  pub const BASE_AGENT_INTERFACE_ADDON_ID_OFFSET: usize = 32;
  #[doc = "source-name: AgentInterface.AddonId"]
  pub unsafe fn base_agent_interface_addon_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ADDON_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub const BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.AtkEventInterface"]
  pub unsafe fn base_agent_interface_atk_event_interface_ptr(
    &self
  ) -> *const crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_ATK_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub const BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET: usize = 24;
  #[doc = "source-name: AgentInterface.OpenerEventInterface"]
  pub unsafe fn base_agent_interface_opener_event_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkEventInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_OPENER_EVENT_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub const BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET: usize = 16;
  #[doc = "source-name: AgentInterface.UIModuleInterface"]
  pub unsafe fn base_agent_interface_ui_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::UIModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_UI_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub const BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AgentInterface.VirtualTable"]
  pub unsafe fn base_agent_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::agent::agent_interface_members::AgentInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_AGENT_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: LogoutCallbackInterface.VirtualTable"]
  pub const BASE_LOGOUT_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 48;
  #[doc = "source-name: LogoutCallbackInterface.VirtualTable"]  pub unsafe fn base_logout_callback_interface_virtual_table_ptr(&self) -> *const *mut crate::native::application::network::logout_callback_interface_members::LogoutCallbackInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_LOGOUT_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AgentLobby {
  #[doc = "source-name: ZoneLoginCallbackInterface.VirtualTable"]
  pub const BASE_ZONE_LOGIN_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 56;
  #[doc = "source-name: ZoneLoginCallbackInterface.VirtualTable"]  pub unsafe fn base_zone_login_callback_interface_virtual_table_ptr(&self) -> *const *mut crate::native::application::network::zone_login_callback_interface_members::ZoneLoginCallbackInterfaceVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_ZONE_LOGIN_CALLBACK_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharaSelectCharacterEntry {
    pub __pad_0: [u8; 8],
    #[doc = "source-name: ContentId"]
    pub content_id: u64,
    #[doc = "source-name: Index"]
    pub index: u8,
    #[doc = "source-name: LoginFlags"]
    pub login_flags: crate::native::client::ui::agent::CharaSelectCharacterEntryLoginFlags,
    pub __pad_1: [u8; 6],
    #[doc = "source-name: CurrentWorldId"]
    pub current_world_id: u16,
    #[doc = "source-name: HomeWorldId"]
    pub home_world_id: u16,
    pub __pad_2: [u8; 16],
    #[doc = "source-name: _name"]
    pub _name: [u8; 32],
    #[doc = "source-name: _currentWorldName"]
    pub _current_world_name: [u8; 32],
    #[doc = "source-name: _homeWorldName"]
    pub _home_world_name: [u8; 32],
    #[doc = "source-name: _rawJson"]
    pub _raw_json: [u8; 1024],
    pub __pad_3: [u8; 20],
    #[doc = "source-name: RetainerInfo"]
    pub retainer_info: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_charaselectretainerinfo,
    pub __pad_4: [u8; 8],
    #[doc = "source-name: ClientSelectData"]
    pub client_select_data: crate::native::application::network::work_definitions::ClientSelectData,
    pub __tail: [u8; 248],
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CharaSelectCharacterEntryLoginFlags(pub u8);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaSelectCharacterEntryLoginFlags {
  #[doc = "source-name: DCTraveling"]
  pub const DC_TRAVELING: Self = Self(16);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaSelectCharacterEntryLoginFlags {
  #[doc = "source-name: Locked"]
  pub const LOCKED: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaSelectCharacterEntryLoginFlags {
  #[doc = "source-name: MissingExVersionForCharacterEdit"]
  pub const MISSING_EX_VERSION_FOR_CHARACTER_EDIT: Self = Self(8);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaSelectCharacterEntryLoginFlags {
  #[doc = "source-name: MissingExVersionForLogin"]
  pub const MISSING_EX_VERSION_FOR_LOGIN: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaSelectCharacterEntryLoginFlags {
  #[doc = "source-name: NameChangeRequired"]
  pub const NAME_CHANGE_REQUIRED: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaSelectCharacterEntryLoginFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaSelectCharacterEntryLoginFlags {
  #[doc = "source-name: Unk32"]
  pub const UNK32: Self = Self(32);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaSelectCharacterEntryLoginFlags {
  pub const fn from_raw(value: u8) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u8 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct CharaSelectRetainerInfo {
  #[doc = "source-name: RetainerId"]
  pub retainer_id: u64,
  #[doc = "source-name: OwnerContentId"]
  pub owner_content_id: u64,
  #[doc = "source-name: Index"]
  pub index: u16,
  #[doc = "source-name: LoginFlags"]
  pub login_flags: crate::native::client::ui::agent::CharaSelectRetainerInfoLoginFlags,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: _name"]
  pub _name: [u8; 32],
  pub __tail: [u8; 32]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CharaSelectRetainerInfoLoginFlags(pub u16);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaSelectRetainerInfoLoginFlags {
  #[doc = "source-name: NameChangeRequired"]
  pub const NAME_CHANGE_REQUIRED: Self = Self(4);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaSelectRetainerInfoLoginFlags {
  #[doc = "source-name: None"]
  pub const NONE: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl CharaSelectRetainerInfoLoginFlags {
  pub const fn from_raw(value: u16) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u16 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct LobbyData {
    #[doc = "source-name: AgentLobby"]
    pub agent_lobby: *mut crate::native::client::ui::agent::AgentLobby,
    #[doc = "source-name: LobbyUIClient"]
    pub lobby_ui_client: crate::native::client::ui::agent::LobbyUIClient,
    pub __pad_0: [u8; 8],
    #[doc = "source-name: CharaSelectEntries"]
    pub chara_select_entries: crate::native::std::StdVector__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_client_ui_agent_charaselectcharacterentry,
    pub __pad_1: [u8; 4],
    #[doc = "source-name: SessionId"]
    pub session_id: u32,
    #[doc = "source-name: ContentId"]
    pub content_id: u64,
    #[doc = "source-name: HomeWorldName"]
    pub home_world_name: crate::native::client::system::string::Utf8String,
    #[doc = "source-name: HomeWorldName2"]
    pub home_world_name2: crate::native::client::system::string::Utf8String,
    #[doc = "source-name: CurrentWorldName"]
    pub current_world_name: crate::native::client::system::string::Utf8String,
    pub __pad_2: [u8; 4],
    #[doc = "source-name: CurrentWorldId"]
    pub current_world_id: u16,
    #[doc = "source-name: HomeWorldId"]
    pub home_world_id: u16,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentLobby {
  /// source-name: HandleLogout
  /// Generated native callable for HandleLogout.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_logout_c47078dd2c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    is_exiting: u8,
    frames_until_logout: u8
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c47078dd2cef>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u8) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, is_exiting, frames_until_logout) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentLobby {
  /// source-name: OpenLoginWaitDialog
  /// Generated native callable for OpenLoginWaitDialog.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn open_login_wait_dialog_f26de4744d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    position: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f26de4744d85>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, position) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentLobby {
  /// source-name: SendLoginRequestPacket
  /// Generated native callable for SendLoginRequestPacket.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn send_login_request_packet_f50503974b<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    character_entry_idx: i32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f50503974bda>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, character_entry_idx) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentLobby {
  /// source-name: UpdateCharaSelectDisplay
  /// Generated native callable for UpdateCharaSelectDisplay.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_chara_select_display_0d870091c9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: i8,
    a2: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0d870091c9bc>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i8, u8) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, a2) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentLobby {
  /// source-name: UpdateLobbyUIStage
  /// Generated native callable for UpdateLobbyUIStage.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_lobby_ui_stage_446f96ef90<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_446f96ef901c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::AgentLobby {
  /// source-name: UpdateLoginPosition
  /// Generated native callable for UpdateLoginPosition.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_login_position_6af35e5e21<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    new_position: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6af35e5e21e2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, new_position) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::CharaSelectCharacterEntry {
  /// source-name: IsInDifferentRegion
  /// Generated native callable for IsInDifferentRegion.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_in_different_region_44a870653d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_44a870653d0f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::CharaSelectCharacterEntry {
  /// source-name: IsNotLocked
  /// Generated native callable for IsNotLocked.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_not_locked_456a497b85<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_456a497b851d>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::LobbyData {
  /// source-name: GetCharacterEntryByIndex
  /// Generated native callable for GetCharacterEntryByIndex.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_character_entry_by_index_098c726268<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    a2: i32,
    world_index: i32,
    character_mapping_index: i32
  ) -> Result<*mut crate::native::client::ui::agent::CharaSelectCharacterEntry, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_098c7262686b>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, i32, i32, i32) -> *mut crate::native::client::ui::agent::CharaSelectCharacterEntry = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, a2, world_index, character_mapping_index) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::agent::LobbyData {
  /// source-name: GetCharacterEntryFromServer
  /// Generated native callable for GetCharacterEntryFromServer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_character_entry_from_server_e717f84390<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    index: u8,
    content_id: u64
  ) -> Result<*mut crate::native::client::ui::agent::CharaSelectCharacterEntry, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e717f84390a5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u8, u64) -> *mut crate::native::client::ui::agent::CharaSelectCharacterEntry = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, index, content_id) });
    }
  }
}