// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct InnerThread {
  pub __storage: [u8; 72]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InnerThread {
  #[doc = "source-name: EventHandle2"]
  pub const EVENT_HANDLE2_OFFSET: usize = 64;
  #[doc = "source-name: EventHandle2"]
  pub unsafe fn event_handle2(&self) -> isize {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::EVENT_HANDLE2_OFFSET).cast())
  }
  #[doc = "source-name: EventHandle2"]
  pub unsafe fn set_event_handle2(&mut self, value: isize) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::EVENT_HANDLE2_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InnerThread {
  #[doc = "source-name: Index"]
  pub const INDEX_OFFSET: usize = 48;
  #[doc = "source-name: Index"]
  pub unsafe fn index(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INDEX_OFFSET).cast())
  }
  #[doc = "source-name: Index"]
  pub unsafe fn set_index(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InnerThread {
  #[doc = "source-name: PendingWakes"]
  pub const PENDING_WAKES_OFFSET: usize = 56;
  #[doc = "source-name: PendingWakes"]
  pub unsafe fn pending_wakes(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::PENDING_WAKES_OFFSET).cast())
  }
  #[doc = "source-name: PendingWakes"]
  pub unsafe fn set_pending_wakes(&mut self, value: i32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::PENDING_WAKES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InnerThread {
  #[doc = "source-name: Pool"]
  pub const POOL_OFFSET: usize = 40;
  #[doc = "source-name: Pool"]
  pub unsafe fn pool(&self) -> *mut crate::native::client::system::framework::task_manager_members::JobPool {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::POOL_OFFSET).cast())
  }
  #[doc = "source-name: Pool"]
  pub unsafe fn set_pool(
    &mut self,
    value: *mut crate::native::client::system::framework::task_manager_members::JobPool
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::POOL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InnerThread {
  #[doc = "source-name: Thread"]
  pub const THREAD_OFFSET: usize = 0;
  #[doc = "source-name: Thread"]
  pub unsafe fn thread(&self) -> crate::native::client::system::threading::Thread {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::THREAD_OFFSET).cast())
  }
  #[doc = "source-name: Thread"]
  pub unsafe fn set_thread(&mut self, value: crate::native::client::system::threading::Thread) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::THREAD_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InnerThread {
  #[doc = "source-name: Unk34"]
  pub const UNK34_OFFSET: usize = 52;
  #[doc = "source-name: Unk34"]
  pub unsafe fn unk34(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK34_OFFSET).cast())
  }
  #[doc = "source-name: Unk34"]
  pub unsafe fn set_unk34(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK34_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InnerThread {
  #[doc = "source-name: Unk35"]
  pub const UNK35_OFFSET: usize = 53;
  #[doc = "source-name: Unk35"]
  pub unsafe fn unk35(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK35_OFFSET).cast())
  }
  #[doc = "source-name: Unk35"]
  pub unsafe fn set_unk35(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK35_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InnerThread {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::system::framework::task_manager_members::job_pool_members::inner_thread_members::InnerThreadVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::framework::task_manager_members::job_pool_members::inner_thread_members::InnerThreadVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InnerThread {
  #[doc = "source-name: Thread.AffinityMask"]
  pub const BASE_THREAD_AFFINITY_MASK_OFFSET: usize = 28;
  #[doc = "source-name: Thread.AffinityMask"]
  pub unsafe fn base_thread_affinity_mask_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_AFFINITY_MASK_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InnerThread {
  #[doc = "source-name: Thread.EventHandle"]
  pub const BASE_THREAD_EVENT_HANDLE_OFFSET: usize = 8;
  #[doc = "source-name: Thread.EventHandle"]
  pub unsafe fn base_thread_event_handle_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_EVENT_HANDLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InnerThread {
  #[doc = "source-name: Thread.HasRequestedStop"]
  pub const BASE_THREAD_HAS_REQUESTED_STOP_OFFSET: usize = 32;
  #[doc = "source-name: Thread.HasRequestedStop"]
  pub unsafe fn base_thread_has_requested_stop_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_HAS_REQUESTED_STOP_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InnerThread {
  #[doc = "source-name: Thread.ThreadHandle"]
  pub const BASE_THREAD_THREAD_HANDLE_OFFSET: usize = 16;
  #[doc = "source-name: Thread.ThreadHandle"]
  pub unsafe fn base_thread_thread_handle_ptr(&self) -> *const isize {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_THREAD_HANDLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InnerThread {
  #[doc = "source-name: Thread.ThreadId"]
  pub const BASE_THREAD_THREAD_ID_OFFSET: usize = 24;
  #[doc = "source-name: Thread.ThreadId"]
  pub unsafe fn base_thread_thread_id_ptr(&self) -> *const i32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_THREAD_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl InnerThread {
  #[doc = "source-name: Thread.VirtualTable"]
  pub const BASE_THREAD_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: Thread.VirtualTable"]
  pub unsafe fn base_thread_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::threading::thread_members::ThreadVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_THREAD_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
