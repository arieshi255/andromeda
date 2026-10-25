// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ScreenShotThread {
  pub __pad_0: [u8; 40],
  #[doc = "source-name: TargetFileFormat"]
  pub target_file_format: crate::native::client::system::photo::screen_shot_members::TargetFileFormat,
  pub __pad_1: [u8; 12],
  #[doc = "source-name: Parent"]
  pub parent: *mut crate::native::client::system::photo::ScreenShot,
  pub __pad_2: [u8; 8],
  #[doc = "source-name: EventHandle"]
  pub event_handle: isize,
  #[doc = "source-name: CriticalSection"]
  pub critical_section: *mut u8,
  pub __pad_3: [u8; 32],
  #[doc = "source-name: ScreenShotStorageDirectory"]
  pub screen_shot_storage_directory: crate::native::client::system::file::FileAccessPath
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ScreenShotThread {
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
impl ScreenShotThread {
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
impl ScreenShotThread {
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
impl ScreenShotThread {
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
impl ScreenShotThread {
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
impl ScreenShotThread {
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
