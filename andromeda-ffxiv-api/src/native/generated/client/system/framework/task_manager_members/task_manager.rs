// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct JobPool {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobPool {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct JobPoolBytes {
  pub __storage: [u8; 76]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobPoolBytes {
  pub const SOURCE_EXTENT: usize = 76;
  pub const SOURCE_STRIDE: usize = 76;
  pub fn from_slice(bytes: &[u8]) -> Option<Self> {
    let source = bytes.get(..Self::SOURCE_EXTENT)?;
    let mut value = Self {
      __storage: [0; Self::SOURCE_EXTENT]
    };
    value.__storage.copy_from_slice(source);
    Some(value)
  }
  pub fn as_bytes(&self) -> &[u8] {
    &self.__storage
  }
  pub fn as_bytes_mut(&mut self) -> &mut [u8] {
    &mut self.__storage
  }
  pub fn element_at(bytes: &[u8], index: usize) -> Option<Self> {
    let start = index.checked_mul(Self::SOURCE_STRIDE)?;
    Self::from_slice(bytes.get(start..)?)
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobPoolBytes {
  #[doc = "source-name: Handle"]
  pub const HANDLE_OFFSET: usize = 64;
  #[doc = "source-name: Handle"]
  pub fn handle(&self) -> Option<isize> {
    let bytes = self.__storage.get(Self::HANDLE_OFFSET..Self::HANDLE_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Handle"]
  pub fn set_handle(&mut self, value: isize) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::HANDLE_OFFSET..Self::HANDLE_OFFSET + 8) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobPoolBytes {
  #[doc = "source-name: Initialized"]
  pub const INITIALIZED_OFFSET: usize = 0;
  #[doc = "source-name: Initialized"]
  pub fn initialized(&self) -> Option<u8> {
    let bytes = self
      .__storage
      .get(Self::INITIALIZED_OFFSET..Self::INITIALIZED_OFFSET + 1)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Initialized"]
  pub fn set_initialized(&mut self, value: u8) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::INITIALIZED_OFFSET..Self::INITIALIZED_OFFSET + 1)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobPoolBytes {
  #[doc = "source-name: ThreadCount"]
  pub const THREAD_COUNT_OFFSET: usize = 16;
  #[doc = "source-name: ThreadCount"]
  pub fn thread_count(&self) -> Option<i32> {
    let bytes = self
      .__storage
      .get(Self::THREAD_COUNT_OFFSET..Self::THREAD_COUNT_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: ThreadCount"]
  pub fn set_thread_count(&mut self, value: i32) -> bool {
    let Some(bytes) = self
      .__storage
      .get_mut(Self::THREAD_COUNT_OFFSET..Self::THREAD_COUNT_OFFSET + 4)
    else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobPoolBytes {
  #[doc = "source-name: Threads"]
  pub const THREADS_OFFSET: usize = 8;
  #[doc = "source-name: Threads"]
  pub fn threads(
    &self
  ) -> Option<*mut *mut crate::native::client::system::framework::task_manager_members::job_pool_members::InnerThread>
  {
    let bytes = self.__storage.get(Self::THREADS_OFFSET..Self::THREADS_OFFSET + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Threads"]
  pub fn set_threads(
    &mut self,
    value: *mut *mut crate::native::client::system::framework::task_manager_members::job_pool_members::InnerThread
  ) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::THREADS_OFFSET..Self::THREADS_OFFSET + 8) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobPoolBytes {
  #[doc = "source-name: Unk38"]
  pub const UNK38_OFFSET: usize = 56;
  #[doc = "source-name: Unk38"]
  pub fn unk38(&self) -> Option<i32> {
    let bytes = self.__storage.get(Self::UNK38_OFFSET..Self::UNK38_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk38"]
  pub fn set_unk38(&mut self, value: i32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK38_OFFSET..Self::UNK38_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobPoolBytes {
  #[doc = "source-name: Unk48"]
  pub const UNK48_OFFSET: usize = 72;
  #[doc = "source-name: Unk48"]
  pub fn unk48(&self) -> Option<i32> {
    let bytes = self.__storage.get(Self::UNK48_OFFSET..Self::UNK48_OFFSET + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
  #[doc = "source-name: Unk48"]
  pub fn set_unk48(&mut self, value: i32) -> bool {
    let Some(bytes) = self.__storage.get_mut(Self::UNK48_OFFSET..Self::UNK48_OFFSET + 4) else {
      return false;
    };
    unsafe {
      core::ptr::write_unaligned(bytes.as_mut_ptr().cast(), value);
    }
    true
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct RootTask {
  pub __storage: [u8; 120]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RootTask {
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
impl RootTask {
  #[doc = "source-name: UnkTask"]
  pub const UNK_TASK_OFFSET: usize = 56;
  #[doc = "source-name: UnkTask"]
  pub unsafe fn unk_task(&self) -> crate::native::client::system::framework::Task {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK_TASK_OFFSET).cast())
  }
  #[doc = "source-name: UnkTask"]
  pub unsafe fn set_unk_task(&mut self, value: crate::native::client::system::framework::Task) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK_TASK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RootTask {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::system::framework::task_manager_members::root_task_members::RootTaskVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::framework::task_manager_members::root_task_members::RootTaskVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl RootTask {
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
impl RootTask {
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
impl RootTask {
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
impl RootTask {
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
impl RootTask {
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
impl RootTask {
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
impl RootTask {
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
impl crate::native::client::system::framework::task_manager_members::JobPool {
  /// source-name: WakeAllThreads
  /// Generated native callable for WakeAllThreads.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn wake_all_threads_65f520cffb<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_65f520cffb49>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}