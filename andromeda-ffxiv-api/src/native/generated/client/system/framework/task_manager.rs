// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
// rejected T:FFXIVClientStructs.FFXIV.Client.System.Framework.TaskManager: by-value-address-copy-type:T:FFXIVClientStructs.FFXIV.Client.System.Framework.TaskManager.JobPool
#[doc = "Source fields preserved; native extent/alignment witness is pending"]
pub struct TaskManager;
pub struct TaskManagerView<'a> {
  bytes: &'a [u8]
}
impl<'a> TaskManagerView<'a> {
  pub fn new(bytes: &'a [u8]) -> Self {
    Self { bytes }
  }
  pub fn as_bytes(&self) -> &'a [u8] {
    self.bytes
  }
}
// pending field OsData at source offset 8; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/TaskManager.cs
impl<'a> TaskManagerView<'a> {
  pub fn os_data(&self) -> Option<crate::native::client::system::framework::TaskManagerOsDataBytes> {
    let bytes = self.bytes.get(8..8 + 76)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field Pool at source offset 8; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/TaskManager.cs
impl<'a> TaskManagerView<'a> {
  pub fn pool(&self) -> Option<crate::native::client::system::framework::task_manager_members::JobPoolBytes> {
    let bytes = self.bytes.get(8..8 + 76)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TaskCount at source offset 96; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/TaskManager.cs
impl<'a> TaskManagerView<'a> {
  pub fn task_count(&self) -> Option<u32> {
    let bytes = self.bytes.get(96..96 + 4)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field TaskList at source offset 88; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/TaskManager.cs
impl<'a> TaskManagerView<'a> {
  pub fn task_list(&self) -> Option<*mut crate::native::client::system::framework::task_manager_members::RootTask> {
    let bytes = self.bytes.get(88..88 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}
// pending field UserData at source offset 104; provenance: FFXIVClientStructs/FFXIV/Client/System/Framework/TaskManager.cs
impl<'a> TaskManagerView<'a> {
  pub fn user_data(&self) -> Option<*mut core::ffi::c_void> {
    let bytes = self.bytes.get(104..104 + 8)?;
    Some(unsafe { core::ptr::read_unaligned(bytes.as_ptr().cast()) })
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C)]
pub struct TaskManagerOsData {
  _descriptor: [u8; 0]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TaskManagerOsData {
  pub unsafe fn from_address(address: *mut u8) -> *mut Self {
    address.cast()
  }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TaskManagerOsDataBytes {
  pub __storage: [u8; 76]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TaskManagerOsDataBytes {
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
impl TaskManagerOsDataBytes {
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
