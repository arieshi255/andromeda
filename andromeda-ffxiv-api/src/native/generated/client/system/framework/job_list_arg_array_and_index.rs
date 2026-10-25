// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct JobListArgArrayAndIndex {
  pub __storage: [u8; 168]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: Args"]
  pub const ARGS_OFFSET: usize = 112;
  #[doc = "source-name: Args"]
  pub unsafe fn args(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ARGS_OFFSET).cast())
  }
  #[doc = "source-name: Args"]
  pub unsafe fn set_args(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ARGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: ClaimLimit"]
  pub const CLAIM_LIMIT_OFFSET: usize = 120;
  #[doc = "source-name: ClaimLimit"]
  pub unsafe fn claim_limit(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLAIM_LIMIT_OFFSET).cast())
  }
  #[doc = "source-name: ClaimLimit"]
  pub unsafe fn set_claim_limit(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CLAIM_LIMIT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: ClaimedTasks"]
  pub const CLAIMED_TASKS_OFFSET: usize = 124;
  #[doc = "source-name: ClaimedTasks"]
  pub unsafe fn claimed_tasks(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CLAIMED_TASKS_OFFSET).cast())
  }
  #[doc = "source-name: ClaimedTasks"]
  pub unsafe fn set_claimed_tasks(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::CLAIMED_TASKS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: Function"]
  pub const FUNCTION_OFFSET: usize = 128;
  #[doc = "source-name: Function"]
  pub unsafe fn function(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::FUNCTION_OFFSET).cast())
  }
  #[doc = "source-name: Function"]
  pub unsafe fn set_function(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::FUNCTION_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: JobListInterface"]
  pub const JOB_LIST_INTERFACE_OFFSET: usize = 0;
  #[doc = "source-name: JobListInterface"]
  pub unsafe fn job_list_interface(&self) -> crate::native::client::system::framework::JobListInterface {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::JOB_LIST_INTERFACE_OFFSET).cast())
  }
  #[doc = "source-name: JobListInterface"]
  pub unsafe fn set_job_list_interface(&mut self, value: crate::native::client::system::framework::JobListInterface) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::JOB_LIST_INTERFACE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: NextIndex"]
  pub const NEXT_INDEX_OFFSET: usize = 160;
  #[doc = "source-name: NextIndex"]
  pub unsafe fn next_index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::NEXT_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: NextIndex"]
  pub unsafe fn set_next_index(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::NEXT_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: Object"]
  pub const OBJECT_OFFSET: usize = 136;
  #[doc = "source-name: Object"]
  pub unsafe fn object(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: Object"]
  pub unsafe fn set_object(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::OBJECT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: Task"]
  pub const TASK_OFFSET: usize = 56;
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
impl JobListArgArrayAndIndex {
  #[doc = "source-name: Thunk"]
  pub const THUNK_OFFSET: usize = 144;
  #[doc = "source-name: Thunk"]
  pub unsafe fn thunk(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::THUNK_OFFSET).cast())
  }
  #[doc = "source-name: Thunk"]
  pub unsafe fn set_thunk(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::THUNK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::system::framework::job_list_arg_array_and_index_members::JobListArgArrayAndIndexVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::framework::job_list_arg_array_and_index_members::JobListArgArrayAndIndexVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: JobListInterface.CompletionFunction"]
  pub const BASE_JOB_LIST_INTERFACE_COMPLETION_FUNCTION_OFFSET: usize = 24;
  #[doc = "source-name: JobListInterface.CompletionFunction"]
  pub unsafe fn base_job_list_interface_completion_function_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_LIST_INTERFACE_COMPLETION_FUNCTION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: JobListInterface.CompletionObject"]
  pub const BASE_JOB_LIST_INTERFACE_COMPLETION_OBJECT_OFFSET: usize = 32;
  #[doc = "source-name: JobListInterface.CompletionObject"]
  pub unsafe fn base_job_list_interface_completion_object_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_LIST_INTERFACE_COMPLETION_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: JobListInterface.DoneEvent"]
  pub const BASE_JOB_LIST_INTERFACE_DONE_EVENT_OFFSET: usize = 16;
  #[doc = "source-name: JobListInterface.DoneEvent"]
  pub unsafe fn base_job_list_interface_done_event_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_LIST_INTERFACE_DONE_EVENT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: JobListInterface.PendingTasks"]
  pub const BASE_JOB_LIST_INTERFACE_PENDING_TASKS_OFFSET: usize = 12;
  #[doc = "source-name: JobListInterface.PendingTasks"]
  pub unsafe fn base_job_list_interface_pending_tasks_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_LIST_INTERFACE_PENDING_TASKS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: JobListInterface.TaskCount"]
  pub const BASE_JOB_LIST_INTERFACE_TASK_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: JobListInterface.TaskCount"]
  pub unsafe fn base_job_list_interface_task_count_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_LIST_INTERFACE_TASK_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: JobListInterface.VirtualTable"]
  pub const BASE_JOB_LIST_INTERFACE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: JobListInterface.VirtualTable"]
  pub unsafe fn base_job_list_interface_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::framework::job_list_interface_members::JobListInterfaceVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_JOB_LIST_INTERFACE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: Task.Framework"]
  pub const BASE_TASK_FRAMEWORK_OFFSET: usize = 72;
  #[doc = "source-name: Task.Framework"]
  pub unsafe fn base_task_framework_ptr(&self) -> *const *mut crate::native::client::system::framework::Framework {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_FRAMEWORK_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: Task.Func"]
  pub const BASE_TASK_FUNC_OFFSET: usize = 80;
  #[doc = "source-name: Task.Func"]
  pub unsafe fn base_task_func_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_FUNC_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: Task.Name"]
  pub const BASE_TASK_NAME_OFFSET: usize = 88;
  #[doc = "source-name: Task.Name"]
  pub unsafe fn base_task_name_ptr(&self) -> *const *mut u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: Task.Next"]
  pub const BASE_TASK_NEXT_OFFSET: usize = 104;
  #[doc = "source-name: Task.Next"]
  pub unsafe fn base_task_next_ptr(&self) -> *const *mut crate::native::client::system::framework::Task {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_NEXT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: Task.Previous"]
  pub const BASE_TASK_PREVIOUS_OFFSET: usize = 96;
  #[doc = "source-name: Task.Previous"]
  pub unsafe fn base_task_previous_ptr(&self) -> *const *mut crate::native::client::system::framework::Task {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_PREVIOUS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: Task.Runner"]
  pub const BASE_TASK_RUNNER_OFFSET: usize = 64;
  #[doc = "source-name: Task.Runner"]
  pub unsafe fn base_task_runner_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_RUNNER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobListArgArrayAndIndex {
  #[doc = "source-name: Task.VirtualTable"]
  pub const BASE_TASK_VIRTUAL_TABLE_OFFSET: usize = 56;
  #[doc = "source-name: Task.VirtualTable"]
  pub unsafe fn base_task_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::framework::task_members::TaskVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_TASK_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
