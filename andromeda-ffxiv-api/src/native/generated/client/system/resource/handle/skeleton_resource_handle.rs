// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct SkeletonResourceHandle {
  pub __storage: [u8; 400]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SkeletonResourceHandle {
  #[doc = "source-name: BoneCount"]
  pub const BONE_COUNT_OFFSET: usize = 200;
  #[doc = "source-name: BoneCount"]
  pub unsafe fn bone_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BONE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: BoneCount"]
  pub unsafe fn set_bone_count(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::BONE_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
  #[doc = "source-name: HavokLoader"]
  pub const HAVOK_LOADER_OFFSET: usize = 256;
  #[doc = "source-name: HavokLoader"]
  pub unsafe fn havok_loader(&self) -> *mut crate::native::havok::common::serialize::util::hkLoader {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAVOK_LOADER_OFFSET).cast())
  }
  #[doc = "source-name: HavokLoader"]
  pub unsafe fn set_havok_loader(&mut self, value: *mut crate::native::havok::common::serialize::util::hkLoader) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::HAVOK_LOADER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SkeletonResourceHandle {
  #[doc = "source-name: HavokSkeleton"]
  pub const HAVOK_SKELETON_OFFSET: usize = 208;
  #[doc = "source-name: HavokSkeleton"]
  pub unsafe fn havok_skeleton(&self) -> *mut crate::native::havok::animation::rig::hkaSkeleton {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::HAVOK_SKELETON_OFFSET).cast())
  }
  #[doc = "source-name: HavokSkeleton"]
  pub unsafe fn set_havok_skeleton(&mut self, value: *mut crate::native::havok::animation::rig::hkaSkeleton) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::HAVOK_SKELETON_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SkeletonResourceHandle {
  #[doc = "source-name: InverseBoneMatrix"]
  pub const INVERSE_BONE_MATRIX_OFFSET: usize = 248;
  #[doc = "source-name: InverseBoneMatrix"]
  pub unsafe fn inverse_bone_matrix(&self) -> *mut crate::native::common::math::Matrix4x4 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::INVERSE_BONE_MATRIX_OFFSET).cast())
  }
  #[doc = "source-name: InverseBoneMatrix"]
  pub unsafe fn set_inverse_bone_matrix(&mut self, value: *mut crate::native::common::math::Matrix4x4) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::INVERSE_BONE_MATRIX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SkeletonResourceHandle {
  #[doc = "source-name: SkeletonData"]
  pub const SKELETON_DATA_OFFSET: usize = 264;
  #[doc = "source-name: SkeletonData"]
  pub unsafe fn skeleton_data(
    &self
  ) -> crate::native::client::system::resource::handle::skeleton_resource_handle_members::SkeletonHeader {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SKELETON_DATA_OFFSET).cast())
  }
  #[doc = "source-name: SkeletonData"]
  pub unsafe fn set_skeleton_data(
    &mut self,
    value: crate::native::client::system::resource::handle::skeleton_resource_handle_members::SkeletonHeader
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SKELETON_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SkeletonResourceHandle {
  #[doc = "source-name: SkeletonMapperDict1"]
  pub const SKELETON_MAPPER_DICT1_OFFSET: usize = 216;
  #[doc = "source-name: SkeletonMapperDict1"]
  pub unsafe fn skeleton_mapper_dict1(&self) -> crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_mapper_hkaskeletonmapper{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SKELETON_MAPPER_DICT1_OFFSET).cast())
  }
  #[doc = "source-name: SkeletonMapperDict1"]
  pub unsafe fn set_skeleton_mapper_dict1(
    &mut self,
    value: crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_mapper_hkaskeletonmapper
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SKELETON_MAPPER_DICT1_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SkeletonResourceHandle {
  #[doc = "source-name: SkeletonMapperDict2"]
  pub const SKELETON_MAPPER_DICT2_OFFSET: usize = 232;
  #[doc = "source-name: SkeletonMapperDict2"]
  pub unsafe fn skeleton_mapper_dict2(&self) -> crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_mapper_hkaskeletonmapper{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SKELETON_MAPPER_DICT2_OFFSET).cast())
  }
  #[doc = "source-name: SkeletonMapperDict2"]
  pub unsafe fn set_skeleton_mapper_dict2(
    &mut self,
    value: crate::native::std::StdMap__uint__ffxivclientstructs_interop_pointer_ffxivclientstructs_havok_animation_mapper_hkaskeletonmapper
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SKELETON_MAPPER_DICT2_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SkeletonResourceHandle {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::system::resource::handle::skeleton_resource_handle_members::SkeletonResourceHandleVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::skeleton_resource_handle_members::SkeletonResourceHandleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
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
impl SkeletonResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.VirtualTable"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: DefaultResourceHandle.VirtualTable"]  pub unsafe fn base_default_resource_handle_virtual_table_ptr(&self) -> *const *mut crate::native::client::system::resource::handle::default_resource_handle_members::DefaultResourceHandleVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
