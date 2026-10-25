// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ScreenShot {
  pub __storage: [u8; 648]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: CallbackParam"]
  pub const CALLBACK_PARAM_OFFSET: usize = 72;
  #[doc = "source-name: CallbackParam"]
  pub unsafe fn callback_param(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CALLBACK_PARAM_OFFSET).cast())
  }
  #[doc = "source-name: CallbackParam"]
  pub unsafe fn set_callback_param(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CALLBACK_PARAM_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: CanTakeScreenShot"]
  pub const CAN_TAKE_SCREEN_SHOT_OFFSET: usize = 64;
  #[doc = "source-name: CanTakeScreenShot"]
  pub unsafe fn can_take_screen_shot(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CAN_TAKE_SCREEN_SHOT_OFFSET).cast())
  }
  #[doc = "source-name: CanTakeScreenShot"]
  pub unsafe fn set_can_take_screen_shot(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::CAN_TAKE_SCREEN_SHOT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: EventHandle"]
  pub const EVENT_HANDLE_OFFSET: usize = 80;
  #[doc = "source-name: EventHandle"]
  pub unsafe fn event_handle(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: EventHandle"]
  pub unsafe fn set_event_handle(&mut self, value: isize) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::EVENT_HANDLE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: ScreenShotCallbackFunc"]
  pub const SCREEN_SHOT_CALLBACK_FUNC_OFFSET: usize = 104;
  #[doc = "source-name: ScreenShotCallbackFunc"]
  pub unsafe fn screen_shot_callback_func(&self) -> u64 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SCREEN_SHOT_CALLBACK_FUNC_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ScreenShotCallbackFunc"]
  pub unsafe fn set_screen_shot_callback_func(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SCREEN_SHOT_CALLBACK_FUNC_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: ScreenShotFileFormat"]
  pub const SCREEN_SHOT_FILE_FORMAT_OFFSET: usize = 112;
  #[doc = "source-name: ScreenShotFileFormat"]
  pub unsafe fn screen_shot_file_format(
    &self
  ) -> crate::native::client::system::photo::screen_shot_members::TargetFileFormat {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_SHOT_FILE_FORMAT_OFFSET).cast())
  }
  #[doc = "source-name: ScreenShotFileFormat"]
  pub unsafe fn set_screen_shot_file_format(
    &mut self,
    value: crate::native::client::system::photo::screen_shot_members::TargetFileFormat
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SCREEN_SHOT_FILE_FORMAT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: ScreenShotLocation"]
  pub const SCREEN_SHOT_LOCATION_OFFSET: usize = 120;
  #[doc = "source-name: ScreenShotLocation"]
  pub unsafe fn screen_shot_location(&self) -> crate::native::client::system::file::FileAccessPath {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_SHOT_LOCATION_OFFSET).cast())
  }
  #[doc = "source-name: ScreenShotLocation"]
  pub unsafe fn set_screen_shot_location(&mut self, value: crate::native::client::system::file::FileAccessPath) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SCREEN_SHOT_LOCATION_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: ScreenShotRequested"]
  pub const SCREEN_SHOT_REQUESTED_OFFSET: usize = 65;
  #[doc = "source-name: ScreenShotRequested"]
  pub unsafe fn screen_shot_requested(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_SHOT_REQUESTED_OFFSET).cast())
  }
  #[doc = "source-name: ScreenShotRequested"]
  pub unsafe fn set_screen_shot_requested(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SCREEN_SHOT_REQUESTED_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: ScreenShotResult"]
  pub const SCREEN_SHOT_RESULT_OFFSET: usize = 92;
  #[doc = "source-name: ScreenShotResult"]
  pub unsafe fn screen_shot_result(
    &self
  ) -> crate::native::client::system::photo::screen_shot_members::ScreenShotResultCode {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_SHOT_RESULT_OFFSET).cast())
  }
  #[doc = "source-name: ScreenShotResult"]
  pub unsafe fn set_screen_shot_result(
    &mut self,
    value: crate::native::client::system::photo::screen_shot_members::ScreenShotResultCode
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SCREEN_SHOT_RESULT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: ScreenShotTimestamp"]
  pub const SCREEN_SHOT_TIMESTAMP_OFFSET: usize = 96;
  #[doc = "source-name: ScreenShotTimestamp"]
  pub unsafe fn screen_shot_timestamp(&self) -> i64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SCREEN_SHOT_TIMESTAMP_OFFSET).cast())
  }
  #[doc = "source-name: ScreenShotTimestamp"]
  pub unsafe fn set_screen_shot_timestamp(&mut self, value: i64) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SCREEN_SHOT_TIMESTAMP_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: Task"]
  pub const TASK_OFFSET: usize = 0;
  #[doc = "source-name: Task"]
  pub unsafe fn task(&self) -> crate::native::client::system::framework::Task {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TASK_OFFSET).cast())
  }
  #[doc = "source-name: Task"]
  pub unsafe fn set_task(&mut self, value: crate::native::client::system::framework::Task) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TASK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: ThreadPtr"]
  pub const THREAD_PTR_OFFSET: usize = 56;
  #[doc = "source-name: ThreadPtr"]
  pub unsafe fn thread_ptr(&self) -> *mut crate::native::client::system::photo::screen_shot_members::ScreenShotThread {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::THREAD_PTR_OFFSET).cast())
  }
  #[doc = "source-name: ThreadPtr"]
  pub unsafe fn set_thread_ptr(
    &mut self,
    value: *mut crate::native::client::system::photo::screen_shot_members::ScreenShotThread
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::THREAD_PTR_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::system::photo::screen_shot_members::ScreenShotVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::photo::screen_shot_members::ScreenShotVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: Task.Framework"]
  pub const BASE_TASK_FRAMEWORK_OFFSET: usize = 16;
  #[doc = "source-name: Task.Framework"]
  pub unsafe fn base_task_framework_ptr(&self) -> *const *mut crate::native::client::system::framework::Framework {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_FRAMEWORK_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: Task.Func"]
  pub const BASE_TASK_FUNC_OFFSET: usize = 24;
  #[doc = "source-name: Task.Func"]
  pub unsafe fn base_task_func_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_FUNC_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: Task.Name"]
  pub const BASE_TASK_NAME_OFFSET: usize = 32;
  #[doc = "source-name: Task.Name"]
  pub unsafe fn base_task_name_ptr(&self) -> *const *mut u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: Task.Next"]
  pub const BASE_TASK_NEXT_OFFSET: usize = 48;
  #[doc = "source-name: Task.Next"]
  pub unsafe fn base_task_next_ptr(&self) -> *const *mut crate::native::client::system::framework::Task {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_NEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: Task.Previous"]
  pub const BASE_TASK_PREVIOUS_OFFSET: usize = 40;
  #[doc = "source-name: Task.Previous"]
  pub unsafe fn base_task_previous_ptr(&self) -> *const *mut crate::native::client::system::framework::Task {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_PREVIOUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: Task.Runner"]
  pub const BASE_TASK_RUNNER_OFFSET: usize = 8;
  #[doc = "source-name: Task.Runner"]
  pub unsafe fn base_task_runner_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_RUNNER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  #[doc = "source-name: Task.VirtualTable"]
  pub const BASE_TASK_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Task.VirtualTable"]
  pub unsafe fn base_task_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::framework::task_members::TaskVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShot {
  pub const SCREEN_SHOT_CALLBACK_FUNC_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(void),None:int)->void";
  pub const SCREEN_SHOT_CALLBACK_FUNC_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::photo::ScreenShot {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_15939208c7<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_15939208c70d>()?;
    __andromeda_prepared.revalidate(context)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::photo::ScreenShot {
  /// source-name: ScheduleScreenShot
  /// Generated native callable for ScheduleScreenShot.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  /// Function-pointer values are nullable Win64 callbacks; callback code, state, userdata, and backing modules must remain valid for every later native use, including uses after registration returns.
  /// The caller must explicitly unregister and quiesce native retention before releasing callback resources; no automatic lifetime or unwind guarantee is provided.
  pub unsafe fn schedule_screen_shot_c3bee097f1<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    callback: Option<unsafe extern "win64" fn(*mut core::ffi::c_void, i32) -> ()>,
    callback_param: *mut core::ffi::c_void
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_c3bee097f118>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        Option<unsafe extern "win64" fn(*mut core::ffi::c_void, i32) -> ()>,
        *mut core::ffi::c_void
      ) -> u8 = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, callback, callback_param) });
    }
  }
}