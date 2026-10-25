// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ShellCommandModule {
  pub __pad_0: [u8; 56],
  #[doc = "source-name: ExcelModuleInterface"]
  pub excel_module_interface: *mut crate::native::component::excel::ExcelModuleInterface,
  #[doc = "source-name: RaptureTextModule"]
  pub rapture_text_module: *mut crate::native::client::ui::misc::RaptureTextModule,
  #[doc = "source-name: TextChecker"]
  pub text_checker: crate::native::component::text::TextChecker,
  #[doc = "source-name: ShellCommands"]
  pub shell_commands: crate::native::component::shell::ShellCommands,
  #[doc = "source-name: CurrentChannel"]
  pub current_channel: crate::native::client::system::string::Utf8String,
  pub __pad_1: [u8; 16],
  #[doc = "source-name: CommandSheetName"]
  pub command_sheet_name: crate::native::client::system::string::Utf8String,
  #[doc = "source-name: CommandColumn"]
  pub command_column: u8,
  #[doc = "source-name: AliasColumn"]
  pub alias_column: u8,
  pub __tail: [u8; 6]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::shell::ShellCommandModule {
  /// source-name: EvaluateTextCommand
  /// Generated native callable for EvaluateTextCommand.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn evaluate_text_command_80d338fa25<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    command: *mut crate::native::client::system::string::Utf8String,
    result_context: *mut crate::native::component::shell::shell_command_interface_members::CommandContext,
    expected_command_id: i16
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_80d338fa2542>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String,
        *mut crate::native::component::shell::shell_command_interface_members::CommandContext,
        i16
      ) -> i32 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, command, result_context, expected_command_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::shell::ShellCommandModule {
  /// source-name: ExecuteCommandInner
  /// Generated native callable for ExecuteCommandInner.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn execute_command_inner_d3421df55c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    command: *mut crate::native::client::system::string::Utf8String,
    ui_module: *mut crate::native::client::ui::UIModule
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d3421df55cbf>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String,
        *mut crate::native::client::ui::UIModule
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, command, ui_module) });
    }
  }
}