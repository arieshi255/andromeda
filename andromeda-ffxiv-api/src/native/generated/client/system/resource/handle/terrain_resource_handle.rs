// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(2))]
pub struct TerrainGridCoordinates {
  #[doc = "source-name: TileX"]
  pub tile_x: i16,
  #[doc = "source-name: TileZ"]
  pub tile_z: i16
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TerrainResourceFlag(pub u32);
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainResourceFlag {
  #[doc = "source-name: Unk0"]
  pub const UNK0: Self = Self(0);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainResourceFlag {
  #[doc = "source-name: Unk1"]
  pub const UNK1: Self = Self(1);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainResourceFlag {
  #[doc = "source-name: Unk2"]
  pub const UNK2: Self = Self(2);
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainResourceFlag {
  pub const fn from_raw(value: u32) -> Self {
    Self(value)
  }
  pub const fn raw(self) -> u32 {
    self.0
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TerrainResourceHandle {
  pub __storage: [u8; 192]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::system::resource::handle::terrain_resource_handle_members::TerrainResourceHandleVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::terrain_resource_handle_members::TerrainResourceHandleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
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
impl TerrainResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.VirtualTable"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: DefaultResourceHandle.VirtualTable"]  pub unsafe fn base_default_resource_handle_virtual_table_ptr(&self) -> *const *mut crate::native::client::system::resource::handle::default_resource_handle_members::DefaultResourceHandleVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::resource::handle::TerrainResourceHandle {
  /// source-name: GetClipDistance
  /// Generated native callable for GetClipDistance.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_clip_distance_86550005a3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<f32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_86550005a3c3>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> f32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::resource::handle::TerrainResourceHandle {
  /// source-name: GetFileVersion
  /// Generated native callable for GetFileVersion.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_file_version_4b78f263fc<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_4b78f263fcff>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::resource::handle::TerrainResourceHandle {
  /// source-name: GetTileCoordinateArray
  /// Generated native callable for GetTileCoordinateArray.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_tile_coordinate_array_817adc0ab3<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<
    *mut crate::native::client::system::resource::handle::TerrainGridCoordinates,
    crate::native::support::CallError
  > {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_817adc0ab311>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> *mut crate::native::client::system::resource::handle::TerrainGridCoordinates = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::resource::handle::TerrainResourceHandle {
  /// source-name: GetTileCount
  /// Generated native callable for GetTileCount.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_tile_count_d737f67035<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d737f67035ae>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::resource::handle::TerrainResourceHandle {
  /// source-name: GetTileWidth
  /// Generated native callable for GetTileWidth.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_tile_width_ed8285619d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_ed8285619db2>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::resource::handle::TerrainResourceHandle {
  /// source-name: GetUnk10
  /// Generated native callable for GetUnk10.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn get_unk10_d5db8166ec<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<f32, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d5db8166ecfd>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> f32 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}