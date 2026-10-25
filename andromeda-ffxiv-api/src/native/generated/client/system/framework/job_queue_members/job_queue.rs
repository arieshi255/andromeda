// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct JobQueueListData {
  pub __storage: [u8; 152]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobQueueListData {
  #[doc = "source-name: CompletionEvent"]
  pub const COMPLETION_EVENT_OFFSET: usize = 136;
  #[doc = "source-name: CompletionEvent"]
  pub unsafe fn completion_event(&self) -> *mut isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COMPLETION_EVENT_OFFSET).cast())
  }
  #[doc = "source-name: CompletionEvent"]
  pub unsafe fn set_completion_event(&mut self, value: *mut isize) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COMPLETION_EVENT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobQueueListData {
  #[doc = "source-name: ContextOverride"]
  pub const CONTEXT_OVERRIDE_OFFSET: usize = 128;
  #[doc = "source-name: ContextOverride"]
  pub unsafe fn context_override(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CONTEXT_OVERRIDE_OFFSET).cast())
  }
  #[doc = "source-name: ContextOverride"]
  pub unsafe fn set_context_override(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CONTEXT_OVERRIDE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobQueueListData {
  #[doc = "source-name: DirectFunction"]
  pub const DIRECT_FUNCTION_OFFSET: usize = 88;
  #[doc = "source-name: DirectFunction"]
  pub unsafe fn direct_function(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIRECT_FUNCTION_OFFSET).cast())
  }
  #[doc = "source-name: DirectFunction"]
  pub unsafe fn set_direct_function(&mut self, value: u64) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DIRECT_FUNCTION_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobQueueListData {
  #[doc = "source-name: DirectObject"]
  pub const DIRECT_OBJECT_OFFSET: usize = 96;
  #[doc = "source-name: DirectObject"]
  pub unsafe fn direct_object(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DIRECT_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: DirectObject"]
  pub unsafe fn set_direct_object(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DIRECT_OBJECT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobQueueListData {
  #[doc = "source-name: Job"]
  pub const JOB_OFFSET: usize = 56;
  #[doc = "source-name: Job"]
  pub unsafe fn job(&self) -> crate::native::client::system::framework::job_list_interface_members::JobDescriptor {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_OFFSET).cast())
  }
  #[doc = "source-name: Job"]
  pub unsafe fn set_job(
    &mut self,
    value: crate::native::client::system::framework::job_list_interface_members::JobDescriptor
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::JOB_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobQueueListData {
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
impl JobQueueListData {
  #[doc = "source-name: UseContextOverride"]
  pub const USE_CONTEXT_OVERRIDE_OFFSET: usize = 144;
  #[doc = "source-name: UseContextOverride"]
  pub unsafe fn use_context_override(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::USE_CONTEXT_OVERRIDE_OFFSET).cast())
  }
  #[doc = "source-name: UseContextOverride"]
  pub unsafe fn set_use_context_override(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::USE_CONTEXT_OVERRIDE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobQueueListData {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::system::framework::job_queue_members::job_queue_list_data_members::JobQueueListDataVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::framework::job_queue_members::job_queue_list_data_members::JobQueueListDataVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobQueueListData {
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
impl JobQueueListData {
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
impl JobQueueListData {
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
impl JobQueueListData {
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
impl JobQueueListData {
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
impl JobQueueListData {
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
impl JobQueueListData {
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
impl JobQueueListData {
  pub const DIRECT_FUNCTION_FUNCTION_POINTER_SIGNATURE: &'static str =
    "function-pointer(Unmanaged;None:pointer(void),None:pointer(void),None:pointer(void))->void";
  pub const DIRECT_FUNCTION_FUNCTION_POINTER_CALLING_CONVENTION: &'static str = "Unmanaged";
}
