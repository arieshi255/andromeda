// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct StreamingPlayer {
  pub __storage: [u8; 64]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StreamingPlayer {
  #[doc = "source-name: Ctrl"]
  pub const CTRL_OFFSET: usize = 56;
  #[doc = "source-name: Ctrl"]
  pub unsafe fn ctrl(&self) -> *mut crate::native::client::system::streaming::StreamingCtrl {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::CTRL_OFFSET).cast())
  }
  #[doc = "source-name: Ctrl"]
  pub unsafe fn set_ctrl(&mut self, value: *mut crate::native::client::system::streaming::StreamingCtrl) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::CTRL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StreamingPlayer {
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
impl StreamingPlayer {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::system::streaming::streaming_player_members::StreamingPlayerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::streaming::streaming_player_members::StreamingPlayerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl StreamingPlayer {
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
impl StreamingPlayer {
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
impl StreamingPlayer {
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
impl StreamingPlayer {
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
impl StreamingPlayer {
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
impl StreamingPlayer {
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
impl StreamingPlayer {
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
impl crate::native::client::system::streaming::StreamingPlayer {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_383a5de858<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_383a5de8585f>()?;
    __andromeda_prepared.revalidate(context)
  }
}