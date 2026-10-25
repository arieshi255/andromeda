// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct DefaultResourceHandle {
  pub __storage: [u8; 192]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: Data"]
  pub const DATA_OFFSET: usize = 176;
  #[doc = "source-name: Data"]
  pub unsafe fn data(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_OFFSET).cast())
  }
  #[doc = "source-name: Data"]
  pub unsafe fn set_data(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: Length"]
  pub const LENGTH_OFFSET: usize = 184;
  #[doc = "source-name: Length"]
  pub unsafe fn length(&self) -> u64 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LENGTH_OFFSET).cast())
  }
  #[doc = "source-name: Length"]
  pub unsafe fn set_length(&mut self, value: u64) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::LENGTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle"]
  pub const RESOURCE_HANDLE_OFFSET: usize = 0;
  #[doc = "source-name: ResourceHandle"]
  pub unsafe fn resource_handle(&self) -> crate::native::client::system::resource::handle::ResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: ResourceHandle"]
  pub unsafe fn set_resource_handle(&mut self, value: crate::native::client::system::resource::handle::ResourceHandle) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESOURCE_HANDLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::system::resource::handle::default_resource_handle_members::DefaultResourceHandleVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::default_resource_handle_members::DefaultResourceHandleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.Blob"]
  pub const BASE_RESOURCE_HANDLE_BLOB_OFFSET: usize = 64;
  #[doc = "source-name: ResourceHandle.Blob"]
  pub unsafe fn base_resource_handle_blob_ptr(&self) -> *const *mut u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_BLOB_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.FileHandleIndex"]
  pub const BASE_RESOURCE_HANDLE_FILE_HANDLE_INDEX_OFFSET: usize = 56;
  #[doc = "source-name: ResourceHandle.FileHandleIndex"]
  pub unsafe fn base_resource_handle_file_handle_index_ptr(
    &self
  ) -> *const crate::native::client::system::file::FileHandleIndex {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_FILE_HANDLE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.FileName"]
  pub const BASE_RESOURCE_HANDLE_FILE_NAME_OFFSET: usize = 72;
  #[doc = "source-name: ResourceHandle.FileName"]
  pub unsafe fn base_resource_handle_file_name_ptr(&self) -> *const crate::native::std::StdString {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_FILE_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.FileSize"]
  pub const BASE_RESOURCE_HANDLE_FILE_SIZE_OFFSET: usize = 40;
  #[doc = "source-name: ResourceHandle.FileSize"]
  pub unsafe fn base_resource_handle_file_size_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_FILE_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.FileSize2"]
  pub const BASE_RESOURCE_HANDLE_FILE_SIZE2_OFFSET: usize = 44;
  #[doc = "source-name: ResourceHandle.FileSize2"]
  pub unsafe fn base_resource_handle_file_size2_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_FILE_SIZE2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.FileSize3"]
  pub const BASE_RESOURCE_HANDLE_FILE_SIZE3_OFFSET: usize = 52;
  #[doc = "source-name: ResourceHandle.FileSize3"]
  pub unsafe fn base_resource_handle_file_size3_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_FILE_SIZE3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.FileType"]
  pub const BASE_RESOURCE_HANDLE_FILE_TYPE_OFFSET: usize = 12;
  #[doc = "source-name: ResourceHandle.FileType"]
  pub unsafe fn base_resource_handle_file_type_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_FILE_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.Id"]
  pub const BASE_RESOURCE_HANDLE_ID_OFFSET: usize = 16;
  #[doc = "source-name: ResourceHandle.Id"]
  pub unsafe fn base_resource_handle_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.LastIOResult"]
  pub const BASE_RESOURCE_HANDLE_LAST_IO_RESULT_OFFSET: usize = 104;
  #[doc = "source-name: ResourceHandle.LastIOResult"]
  pub unsafe fn base_resource_handle_last_io_result_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_LAST_IO_RESULT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.LoadState"]
  pub const BASE_RESOURCE_HANDLE_LOAD_STATE_OFFSET: usize = 169;
  #[doc = "source-name: ResourceHandle.LoadState"]
  pub unsafe fn base_resource_handle_load_state_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_LOAD_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.LoadStateCriticalSection"]
  pub const BASE_RESOURCE_HANDLE_LOAD_STATE_CRITICAL_SECTION_OFFSET: usize = 160;
  #[doc = "source-name: ResourceHandle.LoadStateCriticalSection"]
  pub unsafe fn base_resource_handle_load_state_critical_section_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_LOAD_STATE_CRITICAL_SECTION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.Lock"]
  pub const BASE_RESOURCE_HANDLE_LOCK_OFFSET: usize = 152;
  #[doc = "source-name: ResourceHandle.Lock"]
  pub unsafe fn base_resource_handle_lock_ptr(&self) -> *const crate::native::common::Spinlock {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_LOCK_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.OtherState"]
  pub const BASE_RESOURCE_HANDLE_OTHER_STATE_OFFSET: usize = 170;
  #[doc = "source-name: ResourceHandle.OtherState"]
  pub unsafe fn base_resource_handle_other_state_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_OTHER_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.ReadState"]
  pub const BASE_RESOURCE_HANDLE_READ_STATE_OFFSET: usize = 168;
  #[doc = "source-name: ResourceHandle.ReadState"]
  pub unsafe fn base_resource_handle_read_state_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_READ_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.RefCount"]
  pub const BASE_RESOURCE_HANDLE_REF_COUNT_OFFSET: usize = 172;
  #[doc = "source-name: ResourceHandle.RefCount"]
  pub unsafe fn base_resource_handle_ref_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.Type"]
  pub const BASE_RESOURCE_HANDLE_TYPE__OFFSET: usize = 8;
  #[doc = "source-name: ResourceHandle.Type"]
  pub unsafe fn base_resource_handle_type__ptr(
    &self
  ) -> *const crate::native::client::system::resource::handle::ResourceHandleType {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_TYPE__OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.UserData"]
  pub const BASE_RESOURCE_HANDLE_USER_DATA_OFFSET: usize = 108;
  #[doc = "source-name: ResourceHandle.UserData"]
  pub unsafe fn base_resource_handle_user_data_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_USER_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl DefaultResourceHandle {
  #[doc = "source-name: ResourceHandle.VirtualTable"]
  pub const BASE_RESOURCE_HANDLE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ResourceHandle.VirtualTable"]
  pub unsafe fn base_resource_handle_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::system::resource::handle::resource_handle_members::ResourceHandleVirtualTable
  {
    (self as *const Self as *const u8)
      .add(Self::BASE_RESOURCE_HANDLE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
