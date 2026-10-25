// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct PartialAnimationPackResourceHandle {
  pub __storage: [u8; 280]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: AnimationCount"]
  pub const ANIMATION_COUNT_OFFSET: usize = 216;
  #[doc = "source-name: AnimationCount"]
  pub unsafe fn animation_count(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANIMATION_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: AnimationCount"]
  pub unsafe fn set_animation_count(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ANIMATION_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: AnimationsPtr"]
  pub const ANIMATIONS_PTR_OFFSET: usize = 240;
  #[doc = "source-name: AnimationsPtr"]
  pub unsafe fn animations_ptr(
    &self
  ) -> *mut crate::native::client::system::resource::handle::partial_animation_pack_resource_handle_members::Animation
  {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ANIMATIONS_PTR_OFFSET).cast())
  }
  #[doc = "source-name: AnimationsPtr"]
  pub unsafe fn set_animations_ptr(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::partial_animation_pack_resource_handle_members::Animation
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ANIMATIONS_PTR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle"]
  pub const DEFAULT_RESOURCE_HANDLE_OFFSET: usize = 0;
  #[doc = "source-name: DefaultResourceHandle"]
  pub unsafe fn default_resource_handle(
    &self
  ) -> crate::native::client::system::resource::handle::DefaultResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DEFAULT_RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: DefaultResourceHandle"]
  pub unsafe fn set_default_resource_handle(
    &mut self,
    value: crate::native::client::system::resource::handle::DefaultResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::DEFAULT_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: HavokAnimationContainer"]
  pub const HAVOK_ANIMATION_CONTAINER_OFFSET: usize = 192;
  #[doc = "source-name: HavokAnimationContainer"]
  pub unsafe fn havok_animation_container(&self) -> *mut crate::native::havok::animation::hkaAnimationContainer {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::HAVOK_ANIMATION_CONTAINER_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: HavokAnimationContainer"]
  pub unsafe fn set_havok_animation_container(
    &mut self,
    value: *mut crate::native::havok::animation::hkaAnimationContainer
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::HAVOK_ANIMATION_CONTAINER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::system::resource::handle::partial_animation_pack_resource_handle_members::PartialAnimationPackResourceHandleVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::partial_animation_pack_resource_handle_members::PartialAnimationPackResourceHandleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.Blob"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_BLOB_OFFSET: usize = 64;
  #[doc = "source-name: DefaultResourceHandle.Blob"]
  pub unsafe fn base_default_resource_handle_blob_ptr(&self) -> *const *mut u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_BLOB_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.Data"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_DATA_OFFSET: usize = 176;
  #[doc = "source-name: DefaultResourceHandle.Data"]
  pub unsafe fn base_default_resource_handle_data_ptr(&self) -> *const *mut u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.FileHandleIndex"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_FILE_HANDLE_INDEX_OFFSET: usize = 56;
  #[doc = "source-name: DefaultResourceHandle.FileHandleIndex"]
  pub unsafe fn base_default_resource_handle_file_handle_index_ptr(
    &self
  ) -> *const crate::native::client::system::file::FileHandleIndex {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_FILE_HANDLE_INDEX_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.FileName"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_FILE_NAME_OFFSET: usize = 72;
  #[doc = "source-name: DefaultResourceHandle.FileName"]
  pub unsafe fn base_default_resource_handle_file_name_ptr(&self) -> *const crate::native::std::StdString {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_FILE_NAME_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.FileSize"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_FILE_SIZE_OFFSET: usize = 40;
  #[doc = "source-name: DefaultResourceHandle.FileSize"]
  pub unsafe fn base_default_resource_handle_file_size_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_FILE_SIZE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.FileSize2"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_FILE_SIZE2_OFFSET: usize = 44;
  #[doc = "source-name: DefaultResourceHandle.FileSize2"]
  pub unsafe fn base_default_resource_handle_file_size2_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_FILE_SIZE2_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.FileSize3"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_FILE_SIZE3_OFFSET: usize = 52;
  #[doc = "source-name: DefaultResourceHandle.FileSize3"]
  pub unsafe fn base_default_resource_handle_file_size3_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_FILE_SIZE3_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.FileType"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_FILE_TYPE_OFFSET: usize = 12;
  #[doc = "source-name: DefaultResourceHandle.FileType"]
  pub unsafe fn base_default_resource_handle_file_type_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_FILE_TYPE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.Id"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_ID_OFFSET: usize = 16;
  #[doc = "source-name: DefaultResourceHandle.Id"]
  pub unsafe fn base_default_resource_handle_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.LastIOResult"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_LAST_IO_RESULT_OFFSET: usize = 104;
  #[doc = "source-name: DefaultResourceHandle.LastIOResult"]
  pub unsafe fn base_default_resource_handle_last_io_result_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_LAST_IO_RESULT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.Length"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_LENGTH_OFFSET: usize = 184;
  #[doc = "source-name: DefaultResourceHandle.Length"]
  pub unsafe fn base_default_resource_handle_length_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_LENGTH_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.LoadState"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_LOAD_STATE_OFFSET: usize = 169;
  #[doc = "source-name: DefaultResourceHandle.LoadState"]
  pub unsafe fn base_default_resource_handle_load_state_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_LOAD_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.LoadStateCriticalSection"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_LOAD_STATE_CRITICAL_SECTION_OFFSET: usize = 160;
  #[doc = "source-name: DefaultResourceHandle.LoadStateCriticalSection"]
  pub unsafe fn base_default_resource_handle_load_state_critical_section_ptr(&self) -> *const *mut core::ffi::c_void {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_LOAD_STATE_CRITICAL_SECTION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.Lock"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_LOCK_OFFSET: usize = 152;
  #[doc = "source-name: DefaultResourceHandle.Lock"]
  pub unsafe fn base_default_resource_handle_lock_ptr(&self) -> *const crate::native::common::Spinlock {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_LOCK_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.OtherState"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_OTHER_STATE_OFFSET: usize = 170;
  #[doc = "source-name: DefaultResourceHandle.OtherState"]
  pub unsafe fn base_default_resource_handle_other_state_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_OTHER_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.ReadState"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_READ_STATE_OFFSET: usize = 168;
  #[doc = "source-name: DefaultResourceHandle.ReadState"]
  pub unsafe fn base_default_resource_handle_read_state_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_READ_STATE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.RefCount"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_REF_COUNT_OFFSET: usize = 172;
  #[doc = "source-name: DefaultResourceHandle.RefCount"]
  pub unsafe fn base_default_resource_handle_ref_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.ResourceHandle"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_RESOURCE_HANDLE_OFFSET: usize = 0;
  #[doc = "source-name: DefaultResourceHandle.ResourceHandle"]
  pub unsafe fn base_default_resource_handle_resource_handle_ptr(
    &self
  ) -> *const crate::native::client::system::resource::handle::ResourceHandle {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_RESOURCE_HANDLE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.Type"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_TYPE__OFFSET: usize = 8;
  #[doc = "source-name: DefaultResourceHandle.Type"]
  pub unsafe fn base_default_resource_handle_type__ptr(
    &self
  ) -> *const crate::native::client::system::resource::handle::ResourceHandleType {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_TYPE__OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.UserData"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_USER_DATA_OFFSET: usize = 108;
  #[doc = "source-name: DefaultResourceHandle.UserData"]
  pub unsafe fn base_default_resource_handle_user_data_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_USER_DATA_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl PartialAnimationPackResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.VirtualTable"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: DefaultResourceHandle.VirtualTable"]  pub unsafe fn base_default_resource_handle_virtual_table_ptr(&self) -> *const *mut crate::native::client::system::resource::handle::default_resource_handle_members::DefaultResourceHandleVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
