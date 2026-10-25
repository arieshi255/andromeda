// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ShellCommands {
    pub __pad_0: [u8; 8],
    #[doc = "source-name: TextCommands"]
    pub text_commands: crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_component_shell_shellcommandinterface,
    #[doc = "source-name: DebugCommands"]
    pub debug_commands: crate::native::std::StdMap__ffxivclientstructs_ffxiv_client_system_string_utf8string__ffxivclientstructs_interop_pointer_ffxivclientstructs_ffxiv_co_97c36614,
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::component::shell::ShellCommands {
  /// source-name: TryInvokeDebugCommand
  /// Generated native callable for TryInvokeDebugCommand.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn try_invoke_debug_command_6a5bf4ede9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    message: *mut crate::native::client::system::string::Utf8String,
    ui_module: *mut crate::native::client::ui::UIModule
  ) -> Result<i32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6a5bf4ede911>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::client::system::string::Utf8String,
        *mut crate::native::client::ui::UIModule
      ) -> i32 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, message, ui_module) });
    }
  }
}