// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::system::framework::JobListInterface {
  /// Readable binding for `get_job_28ed21252f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_job<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::framework::job_list_interface_members::JobDescriptor
  ) -> core::result::Result<
    *mut crate::native::client::system::framework::job_list_interface_members::JobDescriptor,
    crate::native::support::CallError
  > {
    unsafe { Self::get_job_28ed21252f::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::framework::JobListInterface {
  /// Readable binding for `get_task_count_b5c623340d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_task_count<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_task_count_b5c623340d::<P>(receiver, context) }
  }
}
impl crate::native::client::system::framework::JobListInterface {
  /// Readable binding for `prepare_53760e04a5`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn prepare<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::prepare_53760e04a5::<P>(receiver, context) }
  }
}
impl crate::native::client::system::framework::JobListInterface {
  /// Readable binding for `wait_d7a69947e1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn wait<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::wait_d7a69947e1::<P>(receiver, context) }
  }
}
impl crate::native::client::system::framework::JobQueue {
  /// Readable binding for `instance_6442f36829`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_6442f36829::<P>(context) }
  }
}
impl crate::native::client::system::framework::Task {
  /// Readable binding for `execute_666452b7ab`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn execute<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::execute_666452b7ab::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::framework::task_manager_members::JobPool {
  /// Readable binding for `wake_all_threads_65f520cffb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn wake_all_threads<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::wake_all_threads_65f520cffb::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::ClipBoardInterface {
  /// Readable binding for `apply_copy_staging_text_11fe65a6ca`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn apply_copy_staging_text<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::apply_copy_staging_text_11fe65a6ca::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::ClipBoardInterface {
  /// Readable binding for `get_system_clipboard_text_a9f3394074`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_system_clipboard_text<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::system::string::Utf8String, crate::native::support::CallError>
  {
    unsafe { Self::get_system_clipboard_text_a9f3394074::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::ClipBoardInterface {
  /// Readable binding for `set_copy_staging_text_bbee852934`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_copy_staging_text<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_copy_staging_text_bbee852934::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::input::ClipBoardInterface {
  /// Readable binding for `write_to_system_clipboard_90db73b32b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn write_to_system_clipboard<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::string::Utf8String,
    arg1: *mut crate::native::client::system::string::Utf8String
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::write_to_system_clipboard_90db73b32b::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::input::Cursor {
  /// Readable binding for `instance_cbb0da1a84`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_cbb0da1a84::<P>(context) }
  }
}
impl crate::native::client::system::input::InputDeviceManager {
  /// Readable binding for `instance_66cbb1411a`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_66cbb1411a::<P>(context) }
  }
}
impl crate::native::client::system::input::KeyboardDevice {
  /// Readable binding for `process_keyboard_input_message_d171493adb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_keyboard_input_message<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: isize,
    arg1: u32,
    arg2: isize,
    arg3: isize
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_keyboard_input_message_d171493adb::<P>(context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::system::input::KeyboardDeviceInterface {
  /// Readable binding for `deinitialize_08b81eaf5d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn deinitialize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::deinitialize_08b81eaf5d::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::KeyboardDeviceInterface {
  /// Readable binding for `dtor_73564559ef`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::system::input::KeyboardDeviceInterface,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_73564559ef::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::input::KeyboardDeviceInterface {
  /// Readable binding for `get_data_b60bbc2b01`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<
    *mut crate::native::client::system::input::KeyboardInputData,
    crate::native::support::CallError
  > {
    unsafe { Self::get_data_b60bbc2b01::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::KeyboardDeviceInterface {
  /// Readable binding for `get_is_keyboard_connected_e56c1d4d5d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_is_keyboard_connected<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::get_is_keyboard_connected_e56c1d4d5d::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::KeyboardDeviceInterface {
  /// Readable binding for `initialize_1bac2a4a7e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn initialize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::initialize_1bac2a4a7e::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::KeyboardDeviceInterface {
  /// Readable binding for `reset_state_145f62754c`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_state<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_state_145f62754c::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::input::KeyboardDeviceInterface {
  /// Readable binding for `update_b476173445`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_b476173445::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::input::MouseDevice {
  /// Readable binding for `process_mouse_input_message_047581e928`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn process_mouse_input_message<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: isize,
    arg1: u32,
    arg2: isize
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::process_mouse_input_message_047581e928::<P>(context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::input::MouseDevice {
  /// Readable binding for `schedule_cursor_move_fcfe49a33b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn schedule_cursor_move<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: i32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::schedule_cursor_move_fcfe49a33b::<P>(context, arg0, arg1) }
  }
}
impl crate::native::client::system::input::MouseDeviceInterface {
  /// Readable binding for `deinitialize_c09d247f91`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn deinitialize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::deinitialize_c09d247f91::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::MouseDeviceInterface {
  /// Readable binding for `dtor_e2c6566c5e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<
    *mut crate::native::client::system::input::MouseDeviceInterface,
    crate::native::support::CallError
  > {
    unsafe { Self::dtor_e2c6566c5e::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::input::MouseDeviceInterface {
  /// Readable binding for `get_data_aeea3ad76b`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_data<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::system::input::CursorInputData, crate::native::support::CallError>
  {
    unsafe { Self::get_data_aeea3ad76b::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::MouseDeviceInterface {
  /// Readable binding for `initialize_106a7db861`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn initialize<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::initialize_106a7db861::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::MouseDeviceInterface {
  /// Readable binding for `reset_state_f7c874eec4`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset_state<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_state_f7c874eec4::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::MouseDeviceInterface {
  /// Readable binding for `set_acquired_1ad7ea27f0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_acquired<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_acquired_1ad7ea27f0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::input::MouseDeviceInterface {
  /// Readable binding for `update_57bdfc08e0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: f32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::update_57bdfc08e0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `apply_force_feedback_a968adc729`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn apply_force_feedback<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::apply_force_feedback_a968adc729::<P>(receiver, context) }
  }
}
impl crate::native::client::system::input::PadDeviceInterface {
  /// Readable binding for `apply_settings_60924713e1`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn apply_settings<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::apply_settings_60924713e1::<P>(receiver, context) }
  }
}
