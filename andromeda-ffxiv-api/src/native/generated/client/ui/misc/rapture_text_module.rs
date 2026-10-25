// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RaptureTextModule {
  pub __storage: [u8; 3688]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: AchievementSheet"]
  pub const ACHIEVEMENT_SHEET_OFFSET: usize = 3608;
  #[doc = "source-name: AchievementSheet"]
  pub unsafe fn achievement_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ACHIEVEMENT_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: AchievementSheet"]
  pub unsafe fn set_achievement_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ACHIEVEMENT_SHEET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: AddonRowCache"]
  pub const ADDON_ROW_CACHE_OFFSET: usize = 3352;
  #[doc = "source-name: AddonRowCache"]
  pub unsafe fn addon_row_cache(&self) -> *mut *mut crate::native::component::excel::IExcelRowWrapper {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_ROW_CACHE_OFFSET).cast())
  }
  #[doc = "source-name: AddonRowCache"]
  pub unsafe fn set_addon_row_cache(&mut self, value: *mut *mut crate::native::component::excel::IExcelRowWrapper) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADDON_ROW_CACHE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: AddonSheet"]
  pub const ADDON_SHEET_OFFSET: usize = 1568;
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
impl RaptureTextModule {
  #[doc = "source-name: AddonTransientSheet"]
  pub const ADDON_TRANSIENT_SHEET_OFFSET: usize = 1576;
  #[doc = "source-name: AddonTransientSheet"]
  pub unsafe fn addon_transient_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDON_TRANSIENT_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: AddonTransientSheet"]
  pub unsafe fn set_addon_transient_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ADDON_TRANSIENT_SHEET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: AkatsukiNoteStringSheet"]
  pub const AKATSUKI_NOTE_STRING_SHEET_OFFSET: usize = 3632;
  #[doc = "source-name: AkatsukiNoteStringSheet"]
  pub unsafe fn akatsuki_note_string_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::AKATSUKI_NOTE_STRING_SHEET_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: AkatsukiNoteStringSheet"]
  pub unsafe fn set_akatsuki_note_string_sheet(
    &mut self,
    value: *mut crate::native::common::component::excel::ExcelSheet
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AKATSUKI_NOTE_STRING_SHEET_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: AkatsukiNoteTitleIds"]
  pub const AKATSUKI_NOTE_TITLE_IDS_OFFSET: usize = 3672;
  #[doc = "source-name: AkatsukiNoteTitleIds"]
  pub unsafe fn akatsuki_note_title_ids(&self) -> *mut u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AKATSUKI_NOTE_TITLE_IDS_OFFSET).cast())
  }
  #[doc = "source-name: AkatsukiNoteTitleIds"]
  pub unsafe fn set_akatsuki_note_title_ids(&mut self, value: *mut u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::AKATSUKI_NOTE_TITLE_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: ExcelLanguageEvent"]
  pub const EXCEL_LANGUAGE_EVENT_OFFSET: usize = 1304;
  #[doc = "source-name: ExcelLanguageEvent"]
  pub unsafe fn excel_language_event(&self) -> crate::native::component::excel::ExcelLanguageEvent {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXCEL_LANGUAGE_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: ExcelLanguageEvent"]
  pub unsafe fn set_excel_language_event(&mut self, value: crate::native::component::excel::ExcelLanguageEvent) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::EXCEL_LANGUAGE_EVENT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: ExecNonMacroFunc"]
  pub const EXEC_NON_MACRO_FUNC_OFFSET: usize = 1296;
  #[doc = "source-name: ExecNonMacroFunc"]
  pub unsafe fn exec_non_macro_func(&self) -> crate::native::component::text::text_checker_members::ExecNonMacroFunc {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EXEC_NON_MACRO_FUNC_OFFSET).cast())
  }
  #[doc = "source-name: ExecNonMacroFunc"]
  pub unsafe fn set_exec_non_macro_func(
    &mut self,
    value: crate::native::component::text::text_checker_members::ExecNonMacroFunc
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EXEC_NON_MACRO_FUNC_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: HowToSheet"]
  pub const HOW_TO_SHEET_OFFSET: usize = 3624;
  #[doc = "source-name: HowToSheet"]
  pub unsafe fn how_to_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HOW_TO_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: HowToSheet"]
  pub unsafe fn set_how_to_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HOW_TO_SHEET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: IsJingle"]
  pub const IS_JINGLE_OFFSET: usize = 3644;
  #[doc = "source-name: IsJingle"]
  pub unsafe fn is_jingle(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::IS_JINGLE_OFFSET).cast())
  }
  #[doc = "source-name: IsJingle"]
  pub unsafe fn set_is_jingle(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::IS_JINGLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: ItemRarityParameters"]
  pub const ITEM_RARITY_PARAMETERS_OFFSET: usize = 2352;
  #[doc = "source-name: ItemRarityParameters"]
  pub unsafe fn item_rarity_parameters(
    &self
  ) -> crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ITEM_RARITY_PARAMETERS_OFFSET).cast())
  }
  #[doc = "source-name: ItemRarityParameters"]
  pub unsafe fn set_item_rarity_parameters(
    &mut self,
    value: crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ITEM_RARITY_PARAMETERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: LocalTextParameters"]
  pub const LOCAL_TEXT_PARAMETERS_OFFSET: usize = 2312;
  #[doc = "source-name: LocalTextParameters"]
  pub unsafe fn local_text_parameters(
    &self
  ) -> crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOCAL_TEXT_PARAMETERS_OFFSET).cast())
  }
  #[doc = "source-name: LocalTextParameters"]
  pub unsafe fn set_local_text_parameters(
    &mut self,
    value: crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::LOCAL_TEXT_PARAMETERS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: SoundId"]
  pub const SOUND_ID_OFFSET: usize = 3640;
  #[doc = "source-name: SoundId"]
  pub unsafe fn sound_id(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SOUND_ID_OFFSET).cast())
  }
  #[doc = "source-name: SoundId"]
  pub unsafe fn set_sound_id(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SOUND_ID_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: StatusSheet"]
  pub const STATUS_SHEET_OFFSET: usize = 3616;
  #[doc = "source-name: StatusSheet"]
  pub unsafe fn status_sheet(&self) -> *mut crate::native::common::component::excel::ExcelSheet {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATUS_SHEET_OFFSET).cast())
  }
  #[doc = "source-name: StatusSheet"]
  pub unsafe fn set_status_sheet(&mut self, value: *mut crate::native::common::component::excel::ExcelSheet) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATUS_SHEET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: TextChecker"]
  pub const TEXT_CHECKER_OFFSET: usize = 1320;
  #[doc = "source-name: TextChecker"]
  pub unsafe fn text_checker(&self) -> crate::native::component::text::TextChecker {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_CHECKER_OFFSET).cast())
  }
  #[doc = "source-name: TextChecker"]
  pub unsafe fn set_text_checker(&mut self, value: crate::native::component::text::TextChecker) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXT_CHECKER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: TextModule"]
  pub const TEXT_MODULE_OFFSET: usize = 0;
  #[doc = "source-name: TextModule"]
  pub unsafe fn text_module(&self) -> crate::native::component::text::TextModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXT_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: TextModule"]
  pub unsafe fn set_text_module(&mut self, value: crate::native::component::text::TextModule) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXT_MODULE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: UIModule"]
  pub const UI_MODULE_OFFSET: usize = 1312;
  #[doc = "source-name: UIModule"]
  pub unsafe fn ui_module(&self) -> *mut crate::native::client::ui::UIModule {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UI_MODULE_OFFSET).cast())
  }
  #[doc = "source-name: UIModule"]
  pub unsafe fn set_ui_module(&mut self, value: *mut crate::native::client::ui::UIModule) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UI_MODULE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::ui::misc::rapture_text_module_members::RaptureTextModuleVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::ui::misc::rapture_text_module_members::RaptureTextModuleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: WeatherReportReplaceIds"]
  pub const WEATHER_REPORT_REPLACE_IDS_OFFSET: usize = 3656;
  #[doc = "source-name: WeatherReportReplaceIds"]
  pub unsafe fn weather_report_replace_ids(&self) -> *mut u16 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::WEATHER_REPORT_REPLACE_IDS_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: WeatherReportReplaceIds"]
  pub unsafe fn set_weather_report_replace_ids(&mut self, value: *mut u16) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::WEATHER_REPORT_REPLACE_IDS_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: _unkStrings0"]
  pub const _UNK_STRINGS0_OFFSET: usize = 1584;
  #[doc = "source-name: _unkStrings0"]
  pub unsafe fn _unk_strings0(&self) -> [crate::native::client::system::string::Utf8String; 7] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK_STRINGS0_OFFSET).cast())
  }
  #[doc = "source-name: _unkStrings0"]
  pub unsafe fn set__unk_strings0(&mut self, value: [crate::native::client::system::string::Utf8String; 7]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_UNK_STRINGS0_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: _unkStrings1"]
  pub const _UNK_STRINGS1_OFFSET: usize = 2392;
  #[doc = "source-name: _unkStrings1"]
  pub unsafe fn _unk_strings1(&self) -> [crate::native::client::system::string::Utf8String; 9] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_UNK_STRINGS1_OFFSET).cast())
  }
  #[doc = "source-name: _unkStrings1"]
  pub unsafe fn set__unk_strings1(&mut self, value: [crate::native::client::system::string::Utf8String; 9]) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_UNK_STRINGS1_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: TextModule.DecoderFuncs"]
  pub const BASE_TEXT_MODULE_DECODER_FUNCS_OFFSET: usize = 16;
  #[doc = "source-name: TextModule.DecoderFuncs"]
  pub unsafe fn base_text_module_decoder_funcs_ptr(&self) -> *const crate::native::std::StdVector__nint {
    (self as *const Self as *const u8)
      .add(Self::BASE_TEXT_MODULE_DECODER_FUNCS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: TextModule.ExcelModuleInterface"]
  pub const BASE_TEXT_MODULE_EXCEL_MODULE_INTERFACE_OFFSET: usize = 104;
  #[doc = "source-name: TextModule.ExcelModuleInterface"]
  pub unsafe fn base_text_module_excel_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::excel::ExcelModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_TEXT_MODULE_EXCEL_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: TextModule.FixedSheetInterface"]
  pub const BASE_TEXT_MODULE_FIXED_SHEET_INTERFACE_OFFSET: usize = 1144;
  #[doc = "source-name: TextModule.FixedSheetInterface"]
  pub unsafe fn base_text_module_fixed_sheet_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::text::text_module_interface_members::FixedSheetInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_TEXT_MODULE_FIXED_SHEET_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: TextModule.GlobalParameters"]
  pub const BASE_TEXT_MODULE_GLOBAL_PARAMETERS_OFFSET: usize = 64;
  #[doc = "source-name: TextModule.GlobalParameters"]
  pub unsafe fn base_text_module_global_parameters_ptr(
    &self
  ) -> *const crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter {
    (self as *const Self as *const u8)
      .add(Self::BASE_TEXT_MODULE_GLOBAL_PARAMETERS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: TextModule.Localize"]
  pub const BASE_TEXT_MODULE_LOCALIZE_OFFSET: usize = 112;
  #[doc = "source-name: TextModule.Localize"]
  pub unsafe fn base_text_module_localize_ptr(&self) -> *const crate::native::component::text::Localize {
    (self as *const Self as *const u8)
      .add(Self::BASE_TEXT_MODULE_LOCALIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: TextModule.MacroDecoder"]
  pub const BASE_TEXT_MODULE_MACRO_DECODER_OFFSET: usize = 8;
  #[doc = "source-name: TextModule.MacroDecoder"]
  pub unsafe fn base_text_module_macro_decoder_ptr(&self) -> *const crate::native::component::text::MacroDecoder {
    (self as *const Self as *const u8)
      .add(Self::BASE_TEXT_MODULE_MACRO_DECODER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: TextModule.MacroEncoder"]
  pub const BASE_TEXT_MODULE_MACRO_ENCODER_OFFSET: usize = 152;
  #[doc = "source-name: TextModule.MacroEncoder"]
  pub unsafe fn base_text_module_macro_encoder_ptr(&self) -> *const crate::native::component::text::MacroEncoder {
    (self as *const Self as *const u8)
      .add(Self::BASE_TEXT_MODULE_MACRO_ENCODER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: TextModule.MacroEncoderResult"]
  pub const BASE_TEXT_MODULE_MACRO_ENCODER_RESULT_OFFSET: usize = 1040;
  #[doc = "source-name: TextModule.MacroEncoderResult"]
  pub unsafe fn base_text_module_macro_encoder_result_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_TEXT_MODULE_MACRO_ENCODER_RESULT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: TextModule.TextModuleInterface"]
  pub const BASE_TEXT_MODULE_TEXT_MODULE_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: TextModule.TextModuleInterface"]
  pub unsafe fn base_text_module_text_module_interface_ptr(
    &self
  ) -> *const crate::native::component::text::TextModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_TEXT_MODULE_TEXT_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: TextModule.VirtualTable"]
  pub const BASE_TEXT_MODULE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: TextModule.VirtualTable"]
  pub unsafe fn base_text_module_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::component::text::text_module_members::TextModuleVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_TEXT_MODULE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: TextModule._tempSheetCellString"]
  pub const BASE_TEXT_MODULE__TEMP_SHEET_CELL_STRING_OFFSET: usize = 1152;
  #[doc = "source-name: TextModule._tempSheetCellString"]
  pub unsafe fn base_text_module__temp_sheet_cell_string_ptr(&self) -> *const [u8; 64] {
    (self as *const Self as *const u8)
      .add(Self::BASE_TEXT_MODULE__TEMP_SHEET_CELL_STRING_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureTextModule {
  #[doc = "source-name: ExecNonMacroFunc.VirtualTable"]
  pub const BASE_EXEC_NON_MACRO_FUNC_VIRTUAL_TABLE_OFFSET: usize = 1296;
  #[doc = "source-name: ExecNonMacroFunc.VirtualTable"]  pub unsafe fn base_exec_non_macro_func_virtual_table_ptr(&self) -> *const *mut crate::native::component::text::text_checker_members::exec_non_macro_func_members::ExecNonMacroFuncVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_EXEC_NON_MACRO_FUNC_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::RaptureTextModule {
  /// source-name: CreateSheetLink
  /// Generated native callable for CreateSheetLink.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_sheet_link_c7b4681762<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    sheet: *mut crate::native::common::component::excel::ExcelSheet,
    text: *mut crate::native::client::system::string::Utf8String,
    row_id: i32,
    col_param: i32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c7b468176226>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::component::excel::ExcelSheet,
        *mut crate::native::client::system::string::Utf8String,
        i32,
        i32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, sheet, text, row_id, col_param) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::RaptureTextModule {
  /// source-name: SetGlobalTempEntity1Utf8
  /// Generated native callable for SetGlobalTempEntity1Utf8.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_global_temp_entity1_utf8_70d531b285<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    name: *mut crate::native::client::system::string::Utf8String,
    sex: i32,
    obj_str_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_70d531b28522>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String,
        i32,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, name, sex, obj_str_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::misc::RaptureTextModule {
  /// source-name: SetGlobalTempEntity2Utf8
  /// Generated native callable for SetGlobalTempEntity2Utf8.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_global_temp_entity2_utf8_8b61610188<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    name: *mut crate::native::client::system::string::Utf8String,
    sex: i32,
    obj_str_id: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_8b6161018824>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String,
        i32,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, name, sex, obj_str_id) });
    }
  }
}