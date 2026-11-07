// Generated from accepted wrapper signatures; do not edit.
impl crate::native::client::sound::SoundManager {
  /// Readable binding for `set_voice_enabled_6deffd2afa`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_voice_enabled<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_voice_enabled_6deffd2afa::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::support_desk::HttpConnection {
  /// Readable binding for `close_session_87dc422201`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn close_session<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::close_session_87dc422201::<P>(receiver, context) }
  }
}
impl crate::native::client::support_desk::HttpConnection {
  /// Readable binding for `dtor_96101abe45`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::support_desk::HttpRequest, crate::native::support::CallError>
  {
    unsafe { Self::dtor_96101abe45::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::support_desk::HttpConnection {
  /// Readable binding for `open_session_6f040985ac`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn open_session<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::open_session_6f040985ac::<P>(receiver, context) }
  }
}
impl crate::native::client::support_desk::HttpRequest {
  /// Readable binding for `close_handle_45a2a4d3fb`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn close_handle<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::close_handle_45a2a4d3fb::<P>(receiver, context) }
  }
}
impl crate::native::client::support_desk::HttpRequest {
  /// Readable binding for `dtor_c71aed8728`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::support_desk::HttpRequest, crate::native::support::CallError>
  {
    unsafe { Self::dtor_c71aed8728::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::support_desk::HttpRequest {
  /// Readable binding for `update_5592ae9af6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn update<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::update_5592ae9af6::<P>(receiver, context) }
  }
}
impl crate::native::client::support_desk::HttpRequestImpl {
  /// Readable binding for `status_callback_8563d7033d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn status_callback<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: *mut crate::native::client::support_desk::HttpRequestImpl,
    arg2: u32,
    arg3: *mut core::ffi::c_void,
    arg4: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::status_callback_8563d7033d::<P>(context, arg0, arg1, arg2, arg3, arg4) }
  }
}
impl crate::native::client::system::configuration::SystemConfig {
  /// Readable binding for `get_last_world_id_d552553989`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_last_world_id<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_last_world_id_d552553989::<P>(receiver, context) }
  }
}
impl crate::native::client::system::crypt::Crc32 {
  /// Readable binding for `dtor_b458155b09`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::system::crypt::Crc32, crate::native::support::CallError> {
    unsafe { Self::dtor_b458155b09::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::crypt::Crc32 {
  /// Readable binding for `from_buffer_743f292eab`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn from_buffer<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: u64
  ) -> core::result::Result<*mut crate::native::client::system::crypt::Crc32, crate::native::support::CallError> {
    unsafe { Self::from_buffer_743f292eab::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::crypt::Crc32 {
  /// Readable binding for `get_digest_1a369a9026`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_digest<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u32, crate::native::support::CallError> {
    unsafe { Self::get_digest_1a369a9026::<P>(receiver, context) }
  }
}
impl crate::native::client::system::file::FileDescriptor {
  /// Readable binding for `read_f35c250196`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn read<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut u8,
    arg1: u64,
    arg2: u64,
    arg3: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::read_f35c250196::<P>(receiver, context, arg0, arg1, arg2, arg3) }
  }
}
impl crate::native::client::system::file::FileHandle {
  /// Readable binding for `reset_d5602496c0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::reset_d5602496c0::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::file::FileHandleIndex {
  /// Readable binding for `reset_370dd58da8`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn reset<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::reset_370dd58da8::<P>(receiver, context) }
  }
}
impl crate::native::client::system::file::FileHandleIndex {
  /// Readable binding for `return_80e222c1ae`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn return_<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::return_80e222c1ae::<P>(receiver, context) }
  }
}
impl crate::native::client::system::file::FileHandleManager {
  /// Readable binding for `instance_ae7883992d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_ae7883992d::<P>(context) }
  }
}
impl crate::native::client::system::file::FileInterface {
  /// Readable binding for `close_205f99038d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn close<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::close_205f99038d::<P>(receiver, context) }
  }
}
impl crate::native::client::system::file::FileInterface {
  /// Readable binding for `ctor_bd0e9e395e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn ctor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<*mut crate::native::client::system::file::FileInterface, crate::native::support::CallError>
  {
    unsafe { Self::ctor_bd0e9e395e::<P>(receiver, context) }
  }
}
impl crate::native::client::system::file::FileInterface {
  /// Readable binding for `dtor_9650ac5281`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn dtor<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u8
  ) -> core::result::Result<*mut crate::native::client::system::file::FileInterface, crate::native::support::CallError>
  {
    unsafe { Self::dtor_9650ac5281::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::file::FileInterface {
  /// Readable binding for `get_file_size_49471a46b3`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn get_file_size<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<u64, crate::native::support::CallError> {
    unsafe { Self::get_file_size_49471a46b3::<P>(receiver, context) }
  }
}
impl crate::native::client::system::file::FileInterface {
  /// Readable binding for `read_bfb33cc92e`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn read<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: u64
  ) -> core::result::Result<i8, crate::native::support::CallError> {
    unsafe { Self::read_bfb33cc92e::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::file::FileInterface {
  /// Readable binding for `read_at_0fa39cf6a2`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn read_at<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: u64,
    arg2: u64
  ) -> core::result::Result<i8, crate::native::support::CallError> {
    unsafe { Self::read_at_0fa39cf6a2::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::file::FileInterface {
  /// Readable binding for `write_46135c3fff`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn write<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut core::ffi::c_void,
    arg1: u64
  ) -> core::result::Result<i8, crate::native::support::CallError> {
    unsafe { Self::write_46135c3fff::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::file::FileThread {
  /// Readable binding for `do_file_job_d6851ba61d`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn do_file_job<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::file::FileDescriptor,
    arg1: i32,
    arg2: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::do_file_job_d6851ba61d::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::file::FileThread {
  /// Readable binding for `read_sq_pack_69a9441004`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn read_sq_pack<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: *mut crate::native::client::system::file::FileDescriptor,
    arg1: i32,
    arg2: u8
  ) -> core::result::Result<u8, crate::native::support::CallError> {
    unsafe { Self::read_sq_pack_69a9441004::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::framework::EnvironmentManager {
  /// Readable binding for `set_master_volume_e264fa5c31`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_master_volume<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i32,
    arg1: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_master_volume_e264fa5c31::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::framework::EnvironmentManager {
  /// Readable binding for `set_volume_a8d674cdd0`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_volume<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32,
    arg1: i32,
    arg2: u8
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_volume_a8d674cdd0::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::framework::EnvironmentManager {
  /// Readable binding for `set_window_mode_632e5958ee`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_window_mode<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: u32
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_window_mode_632e5958ee::<P>(receiver, context, arg0) }
  }
}
impl crate::native::client::system::framework::EnvironmentManager {
  /// Readable binding for `set_window_mode_fullscreen_a563b12da6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_window_mode_fullscreen<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16,
    arg1: i16,
    arg2: i16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_window_mode_fullscreen_a563b12da6::<P>(receiver, context, arg0, arg1, arg2) }
  }
}
impl crate::native::client::system::framework::EnvironmentManager {
  /// Readable binding for `set_window_mode_windowed_3d48f4111f`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn set_window_mode_windowed<P: crate::native::support::NativeProvider>(
    receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    arg0: i16,
    arg1: i16
  ) -> core::result::Result<(), crate::native::support::CallError> {
    unsafe { Self::set_window_mode_windowed_3d48f4111f::<P>(receiver, context, arg0, arg1) }
  }
}
impl crate::native::client::system::framework::GameWindow {
  /// Readable binding for `instance_5a2edf4bc6`.
  /// # Safety
  /// The underlying native binding's receiver, pointer, thread, and callback-lifetime requirements apply.
  pub unsafe fn instance<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> core::result::Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError>
  {
    unsafe { Self::instance_5a2edf4bc6::<P>(context) }
  }
}
