// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileHandleManager {
  pub __storage: [u8; 184]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileHandleManager {
  #[doc = "source-name: Lock"]
  pub const LOCK_OFFSET: usize = 8;
  #[doc = "source-name: Lock"]
  pub unsafe fn lock(&self) -> crate::native::common::Spinlock {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LOCK_OFFSET).cast())
  }
  #[doc = "source-name: Lock"]
  pub unsafe fn set_lock(&mut self, value: crate::native::common::Spinlock) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LOCK_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileHandleManager {
  #[doc = "source-name: _firstFreeHandles"]
  pub const _FIRST_FREE_HANDLES_OFFSET: usize = 72;
  #[doc = "source-name: _firstFreeHandles"]
  pub unsafe fn _first_free_handles(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_file_filehandle; 7] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_FIRST_FREE_HANDLES_OFFSET).cast())
  }
  #[doc = "source-name: _firstFreeHandles"]
  pub unsafe fn set__first_free_handles(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_file_filehandle; 7]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_FIRST_FREE_HANDLES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileHandleManager {
  #[doc = "source-name: _lastHandles"]
  pub const _LAST_HANDLES_OFFSET: usize = 128;
  #[doc = "source-name: _lastHandles"]
  pub unsafe fn _last_handles(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_file_filehandle; 7] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_LAST_HANDLES_OFFSET).cast())
  }
  #[doc = "source-name: _lastHandles"]
  pub unsafe fn set__last_handles(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_file_filehandle; 7]
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_LAST_HANDLES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl FileHandleManager {
  #[doc = "source-name: _pages"]
  pub const _PAGES_OFFSET: usize = 16;
  #[doc = "source-name: _pages"]
  pub unsafe fn _pages(
    &self
  ) -> [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_file_filehandlepage; 7] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PAGES_OFFSET).cast())
  }
  #[doc = "source-name: _pages"]
  pub unsafe fn set__pages(
    &mut self,
    value: [crate::native::interop::Pointer__ffxivclientstructs_ffxiv_client_system_file_filehandlepage; 7]
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_PAGES_OFFSET).cast(), value);
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.System.File.FileHandlePage: missing-layout-oracle
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct FileHandlePage;
pub struct FileHandlePageView<'a> {
  bytes: &'a [u8]
}
impl<'a> FileHandlePageView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field _handles at source offset 0; provenance: FFXIVClientStructs/FFXIV/Client/System/File/FileHandleManager.cs
impl<'a> FileHandlePageView<'a> {
  pub fn _handles(&self) -> Option<[crate::native::client::system::file::FileHandle; 8704]> {
    let bytes = self.bytes.get(0..0 + 278528)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::file::FileHandleManager {
  /// source-name: Instance
  /// Generated static data accessor for Instance.
  /// # Safety
  /// The caller must keep the returned foreign data address and its backing module alive.
  pub unsafe fn instance_ae7883992d<P: crate::native::support::NativeProvider>(
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<Option<crate::native::support::ValidatedDataAddress>, crate::native::support::ContextError> {
    let __andromeda_prepared = context.prepare_data::<crate::native::binding_metadata::Binding_ae7883992d46>()?;
    __andromeda_prepared.revalidate(context)
  }
}