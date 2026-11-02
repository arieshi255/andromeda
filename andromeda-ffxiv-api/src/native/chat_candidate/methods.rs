//! Generated callable wrapper for the candidate `PrintMessage` member.

impl crate::native::client::ui::misc::RaptureLogModule {
  /// source-name: PrintMessage
  /// Generated native callable for the candidate-only PrintMessage binding.
  ///
  /// # Safety
  /// The receiver and UTF-8 string pointers must remain valid for the native
  /// call, and the caller must satisfy the native thread and exclusivity rules.
  pub unsafe fn print_message_bbac454dc9<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    log_info: crate::native::client::ui::misc::LogInfo,
    sender_name: *mut crate::native::client::system::string::Utf8String,
    message: *mut crate::native::client::system::string::Utf8String,
    timestamp: i32,
    silent: u8
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let prepared = context
        .prepare::<crate::native::chat_candidate::metadata::Binding_bbac454dc957>(__andromeda_receiver as u64)?;
      let address = prepared.revalidate(context)?;
      let function: unsafe extern "win64" fn(
        *mut Self,
        u16,
        *mut crate::native::client::system::string::Utf8String,
        *mut crate::native::client::system::string::Utf8String,
        i32,
        u8
      ) -> u32 = unsafe { core::mem::transmute_copy(&address) };
      Ok(unsafe {
        function(
          __andromeda_receiver,
          core::mem::transmute_copy(&log_info),
          sender_name,
          message,
          timestamp,
          silent
        )
      })
    }
  }
}
