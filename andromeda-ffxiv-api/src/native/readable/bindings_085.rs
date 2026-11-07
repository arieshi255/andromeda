// Generated from accepted wrapper signatures; do not edit.
impl crate::native::component::log::LogModule {
  /// Readable binding for `get_log_message_raw_string_438946fd9b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_log_message_raw_string<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: u32
  ) -> core::result::Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError>
  {
    unsafe { Self::get_log_message_raw_string_438946fd9b::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::log::LogModule {
  /// Readable binding for `set_content_id_4ac7761326`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_content_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_content_id_4ac7761326::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::shell::ShellCommandInterface {
  /// Readable binding for `execute_command_851bbc7dd7`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn execute_command<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::shell::shell_command_interface_members::CommandContext,
    arg1: *mut core::ffi::c_void
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::execute_command_851bbc7dd7::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::shell::ShellCommandModule {
  /// Readable binding for `evaluate_text_command_80d338fa25`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn evaluate_text_command<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: *mut crate::native::component::shell::shell_command_interface_members::CommandContext,
    arg2: i16
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::evaluate_text_command_80d338fa25::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::shell::ShellCommandModule {
  /// Readable binding for `execute_command_inner_d3421df55c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn execute_command_inner<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: *mut crate::native::client::ui::UIModule
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::execute_command_inner_d3421df55c::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::shell::ShellCommands {
  /// Readable binding for `try_invoke_debug_command_6a5bf4ede9`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn try_invoke_debug_command<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: *mut crate::native::client::ui::UIModule
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::try_invoke_debug_command_6a5bf4ede9::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::steam_api::interface::ISteamApps {
  /// Readable binding for `instance_5bd0fd7772`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_5bd0fd7772::<P>(context) }
  }
}
impl crate::native::component::steam_api::interface::ISteamFriends {
  /// Readable binding for `instance_2a30f54fca`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_2a30f54fca::<P>(context) }
  }
}
impl crate::native::component::steam_api::interface::ISteamUser {
  /// Readable binding for `instance_b5bc5c30a1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_b5bc5c30a1::<P>(context) }
  }
}
impl crate::native::component::steam_api::interface::ISteamUtils {
  /// Readable binding for `instance_a01957d5d1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_a01957d5d1::<P>(context) }
  }
}
impl crate::native::component::steam_api::SteamApi {
  /// Readable binding for `ctor_2d34c9cf01`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::component::steam_api::SteamApi, crate::native::support::CallError> {
    unsafe { Self::ctor_2d34c9cf01::<P>(receiver, context) }
  }
}
impl crate::native::component::steam_api::SteamApi {
  /// Readable binding for `dtor_a0593378ad`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::dtor_a0593378ad::<P>(receiver, context) }
  }
}
impl crate::native::component::steam_api::SteamApi {
  /// Readable binding for `get_steam_server_time_d0b8b7165a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_steam_server_time<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_steam_server_time_d0b8b7165a::<P>(receiver, context) }
  }
}
impl crate::native::component::steam_api::SteamApi {
  /// Readable binding for `is_running_on_steam_deck_fdec200197`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn is_running_on_steam_deck<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::is_running_on_steam_deck_fdec200197::<P>(receiver, context) }
  }
}
impl crate::native::component::steam_api::SteamApi {
  /// Readable binding for `show_floating_gamepad_text_input_933cf445dc`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn show_floating_gamepad_text_input<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32,
    arg2: i32,
    arg3: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::show_floating_gamepad_text_input_933cf445dc::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::component::steam_api::SteamApi {
  /// Readable binding for `show_gamepad_text_input_f401bf5995`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn show_gamepad_text_input<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::show_gamepad_text_input_f401bf5995::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::steam_api::SteamCallbackBase {
  /// Readable binding for `dtor_e85d17135f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::component::steam_api::SteamCallbackBase,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_e85d17135f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::steam_api::SteamCallbackBase {
  /// Readable binding for `get_size_6db5ce63e8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_size<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<isize, crate::native::support::CallError> {
    unsafe { Self::get_size_6db5ce63e8::<P>(receiver, context) }
  }
}
impl crate::native::component::steam_api::SteamCallbackBase {
  /// Readable binding for `run_e7053c969a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn run<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::run_e7053c969a::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::steam_api::SteamCallbackBase {
  /// Readable binding for `run_extended_444392e9cf`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn run_extended<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: u8,
    arg2: i64
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::run_extended_444392e9cf::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::text::localize_members::Noun {
  /// Readable binding for `dtor_fcb667bc91`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::component::text::localize_members::Noun,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_fcb667bc91::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::text::localize_members::Noun {
  /// Readable binding for `get_column_offset_b9e338c350`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_column_offset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::get_column_offset_b9e338c350::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::text::localize_members::Noun {
  /// Readable binding for `resolve_bdad795339`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn resolve<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::text::localize_members::NounParams,
    arg1: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::resolve_bdad795339::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::text::Localize {
  /// Readable binding for `process_noun_46c9f85388`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_noun<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::text::localize_members::NounParams,
    arg1: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::process_noun_46c9f85388::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::text::MacroDecoder {
  /// Readable binding for `get_macro_time_e061c7b55e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_macro_time<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::get_macro_time_e061c7b55e::<P>(context) }
  }
}
impl crate::native::component::text::MacroEncoder {
  /// Readable binding for `encode_parameter_7bd5515290`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn encode_parameter<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: *mut crate::native::client::system::string::Utf8String,
    arg2: u8,
    arg3: *mut i32
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::encode_parameter_7bd5515290::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::component::text::text_checker_members::ExecNonMacroFunc {
  /// Readable binding for `process_string_abca9d271b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_string<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError>
  {
    unsafe { Self::process_string_abca9d271b::<P>(receiver, context, arg0) }
  }
}
impl crate::native::component::text::TextModule {
  /// Readable binding for `format_sheet_value_7c5378c0c4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn format_sheet_value<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::common::component::excel::ExcelSheet,
    arg1: i32,
    arg2: i32,
    arg3: *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter,
    arg4: *mut crate::native::client::system::string::Utf8String,
    arg5: u8
  ) -> core::result::Result<i32, crate::native::support::CallError> {
    unsafe { Self::format_sheet_value_7c5378c0c4::<P>(receiver, context, arg0, arg1, arg2, arg3, arg4, arg5) }
  }
}
impl crate::native::component::text::TextModuleInterface {
  /// Readable binding for `encode_string_2f24205a90`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn encode_string<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError>
  {
    unsafe { Self::encode_string_2f24205a90::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::component::text::TextModuleInterface {
  /// Readable binding for `format_utf8_string_5e0e947d6d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn format_utf8_string<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter,
    arg2: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::format_utf8_string_5e0e947d6d::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::component::text::TextModuleInterface {
  /// Readable binding for `get_global_parameters_b02b2ba1f8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_global_parameters<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::std::StdDeque__ffxivclientstructs_ffxiv_component_text_textparameter,
    crate::native::support::CallError
  > {
    unsafe { Self::get_global_parameters_b02b2ba1f8::<P>(receiver, context) }
  }
}
impl crate::native::component::text::TextModuleInterface {
  /// Readable binding for `set_fixed_sheet_interface_02447f235c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_fixed_sheet_interface<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::component::text::text_module_interface_members::FixedSheetInterface
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_fixed_sheet_interface_02447f235c::<P>(receiver, context, arg0) }
  }
}
