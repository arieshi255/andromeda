// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct JobQueue {
  pub __storage: [u8; 19504]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobQueue {
  #[doc = "source-name: Lock"]
  pub const LOCK_OFFSET: usize = 8;
  #[doc = "source-name: Lock"]
  pub unsafe fn lock(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOCK_OFFSET).cast())
  }
  #[doc = "source-name: Lock"]
  pub unsafe fn set_lock(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOCK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobQueue {
  #[doc = "source-name: ReadIndex"]
  pub const READ_INDEX_OFFSET: usize = 4;
  #[doc = "source-name: ReadIndex"]
  pub unsafe fn read_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::READ_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: ReadIndex"]
  pub unsafe fn set_read_index(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::READ_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobQueue {
  #[doc = "source-name: WriteIndex"]
  pub const WRITE_INDEX_OFFSET: usize = 0;
  #[doc = "source-name: WriteIndex"]
  pub unsafe fn write_index(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WRITE_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: WriteIndex"]
  pub unsafe fn set_write_index(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WRITE_INDEX_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl JobQueue {
  #[doc = "source-name: _entries"]
  pub const _ENTRIES_OFFSET: usize = 48;
  #[doc = "source-name: _entries"]
  pub unsafe fn _entries(
    &self
  ) -> [crate::native::client::system::framework::job_queue_members::JobQueueListData; 128] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_ENTRIES_OFFSET).cast())
  }
  #[doc = "source-name: _entries"]
  pub unsafe fn set__entries(
    &mut self,
    value: [crate::native::client::system::framework::job_queue_members::JobQueueListData; 128]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_ENTRIES_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::framework::JobQueue {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_6442f36829<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_6442f36829cf>()?;
    __andromeda_prepared.revalidate(context)
  }
}