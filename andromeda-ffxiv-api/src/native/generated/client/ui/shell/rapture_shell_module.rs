// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RaptureShellModule {
  #[doc = "source-name: ShellCommandModule"]
  pub shell_command_module: crate::native::component::shell::ShellCommandModule,
  #[doc = "source-name: ShellCommandInterface"]
  pub shell_command_interface: crate::native::component::shell::ShellCommandInterface,
  #[doc = "source-name: UIModule"]
  pub ui_module: *mut crate::native::client::ui::UIModule,
  #[doc = "source-name: ShellCommandEmote"]
  pub shell_command_emote: crate::native::component::shell::ShellCommandInterface,
  #[doc = "source-name: ShellCommandLinkshellIndex"]
  pub shell_command_linkshell_index: *mut crate::native::component::shell::ShellCommandInterface,
  #[doc = "source-name: ShellCommandChatCrossWorldLinkshell"]
  pub shell_command_chat_cross_world_linkshell: *mut crate::native::component::shell::ShellCommandInterface,
  #[doc = "source-name: ShellCommandConfigToggle"]
  pub shell_command_config_toggle: *mut crate::native::component::shell::ShellCommandInterface,
  #[doc = "source-name: ShellCommandGraphicPresets"]
  pub shell_command_graphic_presets: *mut crate::native::component::shell::ShellCommandInterface,
  #[doc = "source-name: ShellCommandAgent"]
  pub shell_command_agent: *mut crate::native::component::shell::ShellCommandInterface,
  #[doc = "source-name: WaitStartTime"]
  pub wait_start_time: crate::native::common::TimePoint,
  #[doc = "source-name: WaitTimeMs"]
  pub wait_time_ms: u32,
  pub __pad_0: [u8; 1],
  #[doc = "source-name: ShowCommandErrors"]
  pub show_command_errors: u8,
  pub __pad_1: [u8; 4],
  #[doc = "source-name: SuppressMacroErrors"]
  pub suppress_macro_errors: u8,
  #[doc = "source-name: MacroLocked"]
  pub macro_locked: u8,
  pub __pad_2: [u8; 12],
  #[doc = "source-name: MacroCurrentLine"]
  pub macro_current_line: i32,
  pub __pad_3: [u8; 4],
  #[doc = "source-name: MacroLineText"]
  pub macro_line_text: crate::native::client::system::string::Utf8String,
  pub __pad_4: [u8; 8],
  #[doc = "source-name: MacroName"]
  pub macro_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: _macroLines"]
  pub _macro_lines: [crate::native::client::system::string::Utf8String; 15],
  #[doc = "source-name: _skippedMacroLines"]
  pub _skipped_macro_lines: [crate::native::client::system::string::Utf8String; 15],
  #[doc = "source-name: ChatType"]
  pub chat_type: i32,
  pub __pad_5: [u8; 4],
  #[doc = "source-name: TellName"]
  pub tell_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: TellWorld"]
  pub tell_world: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: ContentId"]
  pub content_id: u64,
  #[doc = "source-name: AccountId"]
  pub account_id: u64,
  #[doc = "source-name: TellWorldId"]
  pub tell_world_id: u16,
  #[doc = "source-name: TellReason"]
  pub tell_reason: u16,
  #[doc = "source-name: TempChatType"]
  pub temp_chat_type: i32,
  #[doc = "source-name: TempChatCommand"]
  pub temp_chat_command: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: TempTellName"]
  pub temp_tell_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: TempTellWorld"]
  pub temp_tell_world: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: TempContentId"]
  pub temp_content_id: u64,
  #[doc = "source-name: TempAccountId"]
  pub temp_account_id: u64,
  #[doc = "source-name: TempTellWorldId"]
  pub temp_tell_world_id: u16,
  #[doc = "source-name: TempTellReason"]
  pub temp_tell_reason: u16,
  pub __pad_6: [u8; 60],
  #[doc = "source-name: Flags"]
  pub flags: u32,
  #[doc = "source-name: ErrorData"]
  pub error_data: u32
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureShellModule {
  #[doc = "source-name: ShellCommandModule.AliasColumn"]
  pub const BASE_SHELL_COMMAND_MODULE_ALIAS_COLUMN_OFFSET: usize = 585;
  #[doc = "source-name: ShellCommandModule.AliasColumn"]
  pub unsafe fn base_shell_command_module_alias_column_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_SHELL_COMMAND_MODULE_ALIAS_COLUMN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureShellModule {
  #[doc = "source-name: ShellCommandModule.CommandColumn"]
  pub const BASE_SHELL_COMMAND_MODULE_COMMAND_COLUMN_OFFSET: usize = 584;
  #[doc = "source-name: ShellCommandModule.CommandColumn"]
  pub unsafe fn base_shell_command_module_command_column_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_SHELL_COMMAND_MODULE_COMMAND_COLUMN_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureShellModule {
  #[doc = "source-name: ShellCommandModule.CommandSheetName"]
  pub const BASE_SHELL_COMMAND_MODULE_COMMAND_SHEET_NAME_OFFSET: usize = 480;
  #[doc = "source-name: ShellCommandModule.CommandSheetName"]
  pub unsafe fn base_shell_command_module_command_sheet_name_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_SHELL_COMMAND_MODULE_COMMAND_SHEET_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureShellModule {
  #[doc = "source-name: ShellCommandModule.CurrentChannel"]
  pub const BASE_SHELL_COMMAND_MODULE_CURRENT_CHANNEL_OFFSET: usize = 360;
  #[doc = "source-name: ShellCommandModule.CurrentChannel"]
  pub unsafe fn base_shell_command_module_current_channel_ptr(
    &self
  ) -> *const crate::native::client::system::string::Utf8String {
    (self as *const Self as *const u8)
      .add(Self::BASE_SHELL_COMMAND_MODULE_CURRENT_CHANNEL_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureShellModule {
  #[doc = "source-name: ShellCommandModule.ExcelModuleInterface"]
  pub const BASE_SHELL_COMMAND_MODULE_EXCEL_MODULE_INTERFACE_OFFSET: usize = 56;
  #[doc = "source-name: ShellCommandModule.ExcelModuleInterface"]
  pub unsafe fn base_shell_command_module_excel_module_interface_ptr(
    &self
  ) -> *const *mut crate::native::component::excel::ExcelModuleInterface {
    (self as *const Self as *const u8)
      .add(Self::BASE_SHELL_COMMAND_MODULE_EXCEL_MODULE_INTERFACE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureShellModule {
  #[doc = "source-name: ShellCommandModule.RaptureTextModule"]
  pub const BASE_SHELL_COMMAND_MODULE_RAPTURE_TEXT_MODULE_OFFSET: usize = 64;
  #[doc = "source-name: ShellCommandModule.RaptureTextModule"]
  pub unsafe fn base_shell_command_module_rapture_text_module_ptr(
    &self
  ) -> *const *mut crate::native::client::ui::misc::RaptureTextModule {
    (self as *const Self as *const u8)
      .add(Self::BASE_SHELL_COMMAND_MODULE_RAPTURE_TEXT_MODULE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureShellModule {
  #[doc = "source-name: ShellCommandModule.ShellCommands"]
  pub const BASE_SHELL_COMMAND_MODULE_SHELL_COMMANDS_OFFSET: usize = 320;
  #[doc = "source-name: ShellCommandModule.ShellCommands"]
  pub unsafe fn base_shell_command_module_shell_commands_ptr(
    &self
  ) -> *const crate::native::component::shell::ShellCommands {
    (self as *const Self as *const u8)
      .add(Self::BASE_SHELL_COMMAND_MODULE_SHELL_COMMANDS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RaptureShellModule {
  #[doc = "source-name: ShellCommandModule.TextChecker"]
  pub const BASE_SHELL_COMMAND_MODULE_TEXT_CHECKER_OFFSET: usize = 72;
  #[doc = "source-name: ShellCommandModule.TextChecker"]
  pub unsafe fn base_shell_command_module_text_checker_ptr(
    &self
  ) -> *const crate::native::component::text::TextChecker {
    (self as *const Self as *const u8)
      .add(Self::BASE_SHELL_COMMAND_MODULE_TEXT_CHECKER_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::shell::RaptureShellModule {
  /// source-name: CancelMacro
  /// Generated native callable for CancelMacro.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn cancel_macro_702cd41e83<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_702cd41e83aa>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::shell::RaptureShellModule {
  /// source-name: ChangeChatChannel
  /// Generated native callable for ChangeChatChannel.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn change_chat_channel_bdda169ff1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    channel: i32,
    linkshell_index: u32,
    target: *mut crate::native::client::system::string::Utf8String,
    set_chat_type: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_bdda169ff19e>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        i32,
        u32,
        *mut crate::native::client::system::string::Utf8String,
        u8
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_receiver, channel, linkshell_index, target, set_chat_type)
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::shell::RaptureShellModule {
  /// source-name: ExecuteMacro
  /// Generated native callable for ExecuteMacro.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn execute_macro_66ea42f1e3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    r#macro: *mut crate::native::client::ui::misc::rapture_macro_module_members::Macro
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_66ea42f1e389>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::rapture_macro_module_members::Macro
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, r#macro) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::shell::RaptureShellModule {
  /// source-name: ReplyInSelectedChatMode
  /// Generated native callable for ReplyInSelectedChatMode.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn reply_in_selected_chat_mode_96d408f2cd<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_96d408f2cd9c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::shell::RaptureShellModule {
  /// source-name: SetContextTellTarget
  /// Generated native callable for SetContextTellTarget.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_context_tell_target_810de1c750<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    player_name: *mut crate::native::client::system::string::Utf8String,
    world_name: *mut crate::native::client::system::string::Utf8String,
    world_id: u16,
    account_id: u64,
    content_id: u64,
    reason: u16,
    set_chat_type: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_810de1c75001>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String,
        *mut crate::native::client::system::string::Utf8String,
        u16,
        u64,
        u64,
        u16,
        u8
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          player_name,
          world_name,
          world_id,
          account_id,
          content_id,
          reason,
          set_chat_type
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::shell::RaptureShellModule {
  /// source-name: SetContextTellTargetInForay
  /// Generated native callable for SetContextTellTargetInForay.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_context_tell_target_in_foray_d8cce7b144<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    player_name: *mut crate::native::client::system::string::Utf8String,
    world_name: *mut crate::native::client::system::string::Utf8String,
    world_id: u16,
    account_id: u64,
    content_id: u64,
    reason: u16
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d8cce7b14435>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String,
        *mut crate::native::client::system::string::Utf8String,
        u16,
        u64,
        u64,
        u16
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          player_name,
          world_name,
          world_id,
          account_id,
          content_id,
          reason
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::shell::RaptureShellModule {
  /// source-name: SetTellTargetInForay
  /// Generated native callable for SetTellTargetInForay.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn set_tell_target_in_foray_cfd3990a85<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    player_name: *mut crate::native::client::system::string::Utf8String,
    world_name: *mut crate::native::client::system::string::Utf8String,
    world_id: u16,
    account_id: u64,
    content_id: u64,
    reason: u16,
    set_chat_type: u8
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_cfd3990a85fe>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String,
        *mut crate::native::client::system::string::Utf8String,
        u16,
        u64,
        u64,
        u16,
        u8
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(
          __andromeda_receiver,
          player_name,
          world_name,
          world_id,
          account_id,
          content_id,
          reason,
          set_chat_type
        )
      });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::ui::shell::RaptureShellModule {
  /// source-name: TryGetMacroIconCommand
  /// Generated native callable for TryGetMacroIconCommand.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn try_get_macro_icon_command_3f160c508d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    r#macro: *mut crate::native::client::ui::misc::rapture_macro_module_members::Macro,
    results_out: *mut core::ffi::c_void
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_3f160c508d2f>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::ui::misc::rapture_macro_module_members::Macro,
        *mut core::ffi::c_void
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, r#macro, results_out) });
    }
  }
}