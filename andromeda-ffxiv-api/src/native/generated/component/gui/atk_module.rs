// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct AtkModule {
  pub __storage: [u8; 33520]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AddonCallbackMapping"]
  pub const ADDON_CALLBACK_MAPPING_OFFSET: usize = 29368;
  #[doc = "source-name: AddonCallbackMapping"]
  pub unsafe fn addon_callback_mapping(
    &self
  ) -> crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_component_gui_atkmodule_addoncallbackentry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_CALLBACK_MAPPING_OFFSET).cast())
  }
  #[doc = "source-name: AddonCallbackMapping"]
  pub unsafe fn set_addon_callback_mapping(
    &mut self,
    value: crate::native::std::StdMap__uint__ffxivclientstructs_ffxiv_component_gui_atkmodule_addoncallbackentry
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ADDON_CALLBACK_MAPPING_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AddonSheet"]
  pub const ADDON_SHEET_OFFSET: usize = 32;
  #[doc = "source-name: AddonSheet"]
  pub unsafe fn addon_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: AddonSheet"]
  pub unsafe fn set_addon_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ADDON_SHEET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkArrayDataHolder"]
  pub const ATK_ARRAY_DATA_HOLDER_OFFSET: usize = 7080;
  #[doc = "source-name: AtkArrayDataHolder"]
  pub unsafe fn atk_array_data_holder(&self) -> crate::native::component::gui::AtkArrayDataHolder {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_ARRAY_DATA_HOLDER_OFFSET).cast())
  }
  #[doc = "source-name: AtkArrayDataHolder"]
  pub unsafe fn set_atk_array_data_holder(&mut self, value: crate::native::component::gui::AtkArrayDataHolder) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_ARRAY_DATA_HOLDER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkCollisionManager"]
  pub const ATK_COLLISION_MANAGER_OFFSET: usize = 7016;
  #[doc = "source-name: AtkCollisionManager"]
  pub unsafe fn atk_collision_manager(&self) -> crate::native::component::gui::AtkCollisionManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_COLLISION_MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: AtkCollisionManager"]
  pub unsafe fn set_atk_collision_manager(&mut self, value: crate::native::component::gui::AtkCollisionManager) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_COLLISION_MANAGER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkCrestManager"]
  pub const ATK_CREST_MANAGER_OFFSET: usize = 23584;
  #[doc = "source-name: AtkCrestManager"]
  pub unsafe fn atk_crest_manager(&self) -> crate::native::component::gui::AtkCrestManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_CREST_MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: AtkCrestManager"]
  pub unsafe fn set_atk_crest_manager(&mut self, value: crate::native::component::gui::AtkCrestManager) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_CREST_MANAGER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkExternalInterface"]
  pub const ATK_EXTERNAL_INTERFACE_OFFSET: usize = 8;
  #[doc = "source-name: AtkExternalInterface"]
  pub unsafe fn atk_external_interface(&self) -> crate::native::component::gui::AtkExternalInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_EXTERNAL_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AtkExternalInterface"]
  pub unsafe fn set_atk_external_interface(&mut self, value: crate::native::component::gui::AtkExternalInterface) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_EXTERNAL_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkFontCodeModule"]
  pub const ATK_FONT_CODE_MODULE_OFFSET: usize = 23832;
  #[doc = "source-name: AtkFontCodeModule"]
  pub unsafe fn atk_font_code_module(&self) -> crate::native::component::gui::AtkFontCodeModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_FONT_CODE_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: AtkFontCodeModule"]
  pub unsafe fn set_atk_font_code_module(&mut self, value: crate::native::component::gui::AtkFontCodeModule) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_FONT_CODE_MODULE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkFontManager"]
  pub const ATK_FONT_MANAGER_OFFSET: usize = 464;
  #[doc = "source-name: AtkFontManager"]
  pub unsafe fn atk_font_manager(&self) -> crate::native::component::gui::AtkFontManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_FONT_MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: AtkFontManager"]
  pub unsafe fn set_atk_font_manager(&mut self, value: crate::native::component::gui::AtkFontManager) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_FONT_MANAGER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkInputManager"]
  pub const ATK_INPUT_MANAGER_OFFSET: usize = 712;
  #[doc = "source-name: AtkInputManager"]
  pub unsafe fn atk_input_manager(&self) -> crate::native::component::gui::AtkInputManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_INPUT_MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: AtkInputManager"]
  pub unsafe fn set_atk_input_manager(&mut self, value: crate::native::component::gui::AtkInputManager) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_INPUT_MANAGER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkMessageBoxManager"]
  pub const ATK_MESSAGE_BOX_MANAGER_OFFSET: usize = 29384;
  #[doc = "source-name: AtkMessageBoxManager"]
  pub unsafe fn atk_message_box_manager(&self) -> *mut crate::native::component::gui::AtkMessageBoxManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_MESSAGE_BOX_MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: AtkMessageBoxManager"]
  pub unsafe fn set_atk_message_box_manager(
    &mut self,
    value: *mut crate::native::component::gui::AtkMessageBoxManager
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_MESSAGE_BOX_MANAGER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkModuleInterface"]
  pub const ATK_MODULE_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: AtkModuleInterface"]
  pub unsafe fn atk_module_interface(&self) -> crate::native::component::gui::AtkModuleInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_MODULE_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: AtkModuleInterface"]
  pub unsafe fn set_atk_module_interface(&mut self, value: crate::native::component::gui::AtkModuleInterface) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_MODULE_INTERFACE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkServer"]
  pub const ATK_SERVER_OFFSET: usize = 304;
  #[doc = "source-name: AtkServer"]
  pub unsafe fn atk_server(&self) -> *mut crate::native::component::gui::AtkServer {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_SERVER_OFFSET).cast())
  }
  #[doc = "source-name: AtkServer"]
  pub unsafe fn set_atk_server(&mut self, value: *mut crate::native::component::gui::AtkServer) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATK_SERVER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkSimpleTweenHolder"]
  pub const ATK_SIMPLE_TWEEN_HOLDER_OFFSET: usize = 7192;
  #[doc = "source-name: AtkSimpleTweenHolder"]
  pub unsafe fn atk_simple_tween_holder(&self) -> crate::native::component::gui::AtkSimpleTweenHolder {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_SIMPLE_TWEEN_HOLDER_OFFSET).cast())
  }
  #[doc = "source-name: AtkSimpleTweenHolder"]
  pub unsafe fn set_atk_simple_tween_holder(&mut self, value: crate::native::component::gui::AtkSimpleTweenHolder) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_SIMPLE_TWEEN_HOLDER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkStage"]
  pub const ATK_STAGE_OFFSET: usize = 296;
  #[doc = "source-name: AtkStage"]
  pub unsafe fn atk_stage(&self) -> *mut crate::native::component::gui::AtkStage {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_STAGE_OFFSET).cast())
  }
  #[doc = "source-name: AtkStage"]
  pub unsafe fn set_atk_stage(&mut self, value: *mut crate::native::component::gui::AtkStage) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATK_STAGE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkTextureResourceManager"]
  pub const ATK_TEXTURE_RESOURCE_MANAGER_OFFSET: usize = 616;
  #[doc = "source-name: AtkTextureResourceManager"]
  pub unsafe fn atk_texture_resource_manager(&self) -> crate::native::component::gui::AtkTextureResourceManager {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::ATK_TEXTURE_RESOURCE_MANAGER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AtkTextureResourceManager"]
  pub unsafe fn set_atk_texture_resource_manager(
    &mut self,
    value: crate::native::component::gui::AtkTextureResourceManager
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ATK_TEXTURE_RESOURCE_MANAGER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkTimerHolder"]
  pub const ATK_TIMER_HOLDER_OFFSET: usize = 7160;
  #[doc = "source-name: AtkTimerHolder"]
  pub unsafe fn atk_timer_holder(&self) -> crate::native::component::gui::AtkTimerHolder {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_TIMER_HOLDER_OFFSET).cast())
  }
  #[doc = "source-name: AtkTimerHolder"]
  pub unsafe fn set_atk_timer_holder(&mut self, value: crate::native::component::gui::AtkTimerHolder) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_TIMER_HOLDER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkUIColorHolder"]
  pub const ATK_UI_COLOR_HOLDER_OFFSET: usize = 23656;
  #[doc = "source-name: AtkUIColorHolder"]
  pub unsafe fn atk_ui_color_holder(&self) -> crate::native::component::gui::AtkUIColorHolder {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_UI_COLOR_HOLDER_OFFSET).cast())
  }
  #[doc = "source-name: AtkUIColorHolder"]
  pub unsafe fn set_atk_ui_color_holder(&mut self, value: crate::native::component::gui::AtkUIColorHolder) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_UI_COLOR_HOLDER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkUnitManager"]
  pub const ATK_UNIT_MANAGER_OFFSET: usize = 704;
  #[doc = "source-name: AtkUnitManager"]
  pub unsafe fn atk_unit_manager(&self) -> *mut crate::native::component::gui::AtkUnitManager {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATK_UNIT_MANAGER_OFFSET).cast())
  }
  #[doc = "source-name: AtkUnitManager"]
  pub unsafe fn set_atk_unit_manager(&mut self, value: *mut crate::native::component::gui::AtkUnitManager) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATK_UNIT_MANAGER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: CallbackHandlerFunctions"]
  pub const CALLBACK_HANDLER_FUNCTIONS_OFFSET: usize = 29336;
  #[doc = "source-name: CallbackHandlerFunctions"]
  pub unsafe fn callback_handler_functions(&self) -> crate::native::std::StdVector__nint {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::CALLBACK_HANDLER_FUNCTIONS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: CallbackHandlerFunctions"]
  pub unsafe fn set_callback_handler_functions(&mut self, value: crate::native::std::StdVector__nint) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CALLBACK_HANDLER_FUNCTIONS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: EnableUiDraw"]
  pub const ENABLE_UI_DRAW_OFFSET: usize = 33500;
  #[doc = "source-name: EnableUiDraw"]
  pub unsafe fn enable_ui_draw(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENABLE_UI_DRAW_OFFSET).cast())
  }
  #[doc = "source-name: EnableUiDraw"]
  pub unsafe fn set_enable_ui_draw(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ENABLE_UI_DRAW_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: EnableUiInput"]
  pub const ENABLE_UI_INPUT_OFFSET: usize = 33504;
  #[doc = "source-name: EnableUiInput"]
  pub unsafe fn enable_ui_input(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENABLE_UI_INPUT_OFFSET).cast())
  }
  #[doc = "source-name: EnableUiInput"]
  pub unsafe fn set_enable_ui_input(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ENABLE_UI_INPUT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: IsHudInitialized"]
  pub const IS_HUD_INITIALIZED_OFFSET: usize = 33505;
  #[doc = "source-name: IsHudInitialized"]
  pub unsafe fn is_hud_initialized(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_HUD_INITIALIZED_OFFSET).cast())
  }
  #[doc = "source-name: IsHudInitialized"]
  pub unsafe fn set_is_hud_initialized(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::IS_HUD_INITIALIZED_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: ScreenHeight"]
  pub const SCREEN_HEIGHT_OFFSET: usize = 33498;
  #[doc = "source-name: ScreenHeight"]
  pub unsafe fn screen_height(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_HEIGHT_OFFSET).cast())
  }
  #[doc = "source-name: ScreenHeight"]
  pub unsafe fn set_screen_height(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCREEN_HEIGHT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: ScreenWidth"]
  pub const SCREEN_WIDTH_OFFSET: usize = 33496;
  #[doc = "source-name: ScreenWidth"]
  pub unsafe fn screen_width(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: ScreenWidth"]
  pub unsafe fn set_screen_width(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SCREEN_WIDTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: SoftKeyboardDevice"]
  pub const SOFT_KEYBOARD_DEVICE_OFFSET: usize = 33176;
  #[doc = "source-name: SoftKeyboardDevice"]
  pub unsafe fn soft_keyboard_device(
    &self
  ) -> crate::native::client::system::input::soft_keyboards::SteamGamepadSoftKeyboard {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOFT_KEYBOARD_DEVICE_OFFSET).cast())
  }
  #[doc = "source-name: SoftKeyboardDevice"]
  pub unsafe fn set_soft_keyboard_device(
    &mut self,
    value: crate::native::client::system::input::soft_keyboards::SteamGamepadSoftKeyboard
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SOFT_KEYBOARD_DEVICE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: TextInput"]
  pub const TEXT_INPUT_OFFSET: usize = 29440;
  #[doc = "source-name: TextInput"]
  pub unsafe fn text_input(&self) -> crate::native::component::gui::AtkTextInput {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_INPUT_OFFSET).cast())
  }
  #[doc = "source-name: TextInput"]
  pub unsafe fn set_text_input(&mut self, value: crate::native::component::gui::AtkTextInput) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXT_INPUT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: TextService"]
  pub const TEXT_SERVICE_OFFSET: usize = 29392;
  #[doc = "source-name: TextService"]
  pub unsafe fn text_service(&self) -> crate::native::client::system::input::TextService {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_SERVICE_OFFSET).cast())
  }
  #[doc = "source-name: TextService"]
  pub unsafe fn set_text_service(&mut self, value: crate::native::client::system::input::TextService) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXT_SERVICE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: TextServiceEvent"]
  pub const TEXT_SERVICE_EVENT_OFFSET: usize = 16;
  #[doc = "source-name: TextServiceEvent"]
  pub unsafe fn text_service_event(
    &self
  ) -> crate::native::client::system::input::text_service_interface_members::TextServiceEvent {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_SERVICE_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: TextServiceEvent"]
  pub unsafe fn set_text_service_event(
    &mut self,
    value: crate::native::client::system::input::text_service_interface_members::TextServiceEvent
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEXT_SERVICE_EVENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: UIModuleEvent"]
  pub const UI_MODULE_EVENT_OFFSET: usize = 29360;
  #[doc = "source-name: UIModuleEvent"]
  pub unsafe fn ui_module_event(&self) -> *mut crate::native::component::gui::AtkModuleEvent {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UI_MODULE_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: UIModuleEvent"]
  pub unsafe fn set_ui_module_event(&mut self, value: *mut crate::native::component::gui::AtkModuleEvent) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::UI_MODULE_EVENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: Unk7FE8"]
  pub const UNK7FE8_OFFSET: usize = 32752;
  #[doc = "source-name: Unk7FE8"]
  pub unsafe fn unk7fe8(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK7FE8_OFFSET).cast())
  }
  #[doc = "source-name: Unk7FE8"]
  pub unsafe fn set_unk7fe8(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK7FE8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: Unk8050"]
  pub const UNK8050_OFFSET: usize = 32856;
  #[doc = "source-name: Unk8050"]
  pub unsafe fn unk8050(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK8050_OFFSET).cast())
  }
  #[doc = "source-name: Unk8050"]
  pub unsafe fn set_unk8050(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK8050_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: Unk80B8"]
  pub const UNK80B8_OFFSET: usize = 32960;
  #[doc = "source-name: Unk80B8"]
  pub unsafe fn unk80b8(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK80B8_OFFSET).cast())
  }
  #[doc = "source-name: Unk80B8"]
  pub unsafe fn set_unk80b8(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK80B8_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: Unk8120"]
  pub const UNK8120_OFFSET: usize = 33064;
  #[doc = "source-name: Unk8120"]
  pub unsafe fn unk8120(&self) -> crate::native::client::system::string::Utf8String {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK8120_OFFSET).cast())
  }
  #[doc = "source-name: Unk8120"]
  pub unsafe fn set_unk8120(&mut self, value: crate::native::client::system::string::Utf8String) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK8120_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::component::gui::atk_module_members::AtkModuleVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::component::gui::atk_module_members::AtkModuleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: _currentUIScene"]
  pub const _CURRENT_UI_SCENE_OFFSET: usize = 33456;
  #[doc = "source-name: _currentUIScene"]
  pub unsafe fn _current_ui_scene(&self) -> [u8; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_CURRENT_UI_SCENE_OFFSET).cast())
  }
  #[doc = "source-name: _currentUIScene"]
  pub unsafe fn set__current_ui_scene(&mut self, value: [u8; 16]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_CURRENT_UI_SCENE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: _loadingUIScene"]
  pub const _LOADING_UI_SCENE_OFFSET: usize = 33472;
  #[doc = "source-name: _loadingUIScene"]
  pub unsafe fn _loading_ui_scene(&self) -> [u8; 16] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LOADING_UI_SCENE_OFFSET).cast())
  }
  #[doc = "source-name: _loadingUIScene"]
  pub unsafe fn set__loading_ui_scene(&mut self, value: [u8; 16]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_LOADING_UI_SCENE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkModuleInterface.VirtualTable"]
  pub const BASE_ATK_MODULE_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: AtkModuleInterface.VirtualTable"]
  pub unsafe fn base_atk_module_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_module_interface_members::AtkModuleInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_MODULE_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl AtkModule {
  #[doc = "source-name: AtkExternalInterface.VirtualTable"]
  pub const BASE_ATK_EXTERNAL_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 8;
  #[doc = "source-name: AtkExternalInterface.VirtualTable"]
  pub unsafe fn base_atk_external_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::gui::atk_external_interface_members::AtkExternalInterfaceVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_ATK_EXTERNAL_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkModule {
  /// source-name: HandleAddonAgentCallback
  /// Generated native callable for HandleAddonAgentCallback.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_addon_agent_callback_74e34cb1cd<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    return_value: *mut crate::native::component::gui::AtkValue,
    values: *mut crate::native::component::gui::AtkValue,
    value_count: u32
  ) -> Result<*mut crate::native::component::gui::AtkValue, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_74e34cb1cde8>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::component::gui::AtkValue,
        *mut crate::native::component::gui::AtkValue,
        u32
      ) -> *mut crate::native::component::gui::AtkValue = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, return_value, values, value_count) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkModule {
  /// source-name: HandleInput
  /// Generated native callable for HandleInput.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn handle_input_f873051ad8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    input_data: *mut crate::native::client::ui::UIInputData,
    is_pad_mouse_mode_enabled: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_f873051ad85a>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::UIInputData,
        u8
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, input_data, is_pad_mouse_mode_enabled) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkModule {
  /// source-name: IsAddonFocused
  /// Generated native callable for IsAddonFocused.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_addon_focused_01e3b0cfdf<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon_id: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_01e3b0cfdfe6>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, addon_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkModule {
  /// source-name: IsTextInputActive
  /// Generated native callable for IsTextInputActive.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn is_text_input_active_e688e87390<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e688e87390e1>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkModule {
  /// source-name: SetAddonDepthLayer
  /// Generated native callable for SetAddonDepthLayer.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_addon_depth_layer_6e17ecfe70<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    addon_id: u32,
    depth_layer_index: u32
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6e17ecfe70a5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, u32, u32) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_adjusted_receiver as *mut Self, addon_id, depth_layer_index)
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::gui::AtkModule {
  /// source-name: Update
  /// Generated native callable for Update.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn update_0675bd500c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    delta: f32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_0675bd500ca0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_adjusted_receiver = __andromeda_prepared.adjusted_receiver().ok_or(crate::native::support::ContextError::InvalidVirtualObject)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self, f32) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_adjusted_receiver as *mut Self, delta) });
    }
  }
}