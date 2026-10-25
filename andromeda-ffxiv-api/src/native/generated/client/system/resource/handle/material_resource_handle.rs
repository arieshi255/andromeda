// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct MaterialResourceHandle {
  pub __storage: [u8; 264]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialResourceHandle {
  #[doc = "source-name: AdditionalData"]
  pub const ADDITIONAL_DATA_OFFSET: usize = 232;
  #[doc = "source-name: AdditionalData"]
  pub unsafe fn additional_data(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDITIONAL_DATA_OFFSET).cast())
  }
  #[doc = "source-name: AdditionalData"]
  pub unsafe fn set_additional_data(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ADDITIONAL_DATA_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialResourceHandle {
  #[doc = "source-name: AdditionalDataSize"]
  pub const ADDITIONAL_DATA_SIZE_OFFSET: usize = 253;
  #[doc = "source-name: AdditionalDataSize"]
  pub unsafe fn additional_data_size(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ADDITIONAL_DATA_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: AdditionalDataSize"]
  pub unsafe fn set_additional_data_size(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::ADDITIONAL_DATA_SIZE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialResourceHandle {
  #[doc = "source-name: AttributeSets"]
  pub const ATTRIBUTE_SETS_OFFSET: usize = 216;
  #[doc = "source-name: AttributeSets"]
  pub unsafe fn attribute_sets(
    &self
  ) -> *mut crate::native::client::system::resource::handle::material_resource_handle_members::AttributeSetEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTRIBUTE_SETS_OFFSET).cast())
  }
  #[doc = "source-name: AttributeSets"]
  pub unsafe fn set_attribute_sets(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::material_resource_handle_members::AttributeSetEntry
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::ATTRIBUTE_SETS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialResourceHandle {
  #[doc = "source-name: ColorSetCount"]
  pub const COLOR_SET_COUNT_OFFSET: usize = 252;
  #[doc = "source-name: ColorSetCount"]
  pub unsafe fn color_set_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLOR_SET_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: ColorSetCount"]
  pub unsafe fn set_color_set_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::COLOR_SET_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialResourceHandle {
  #[doc = "source-name: DataSet"]
  pub const DATA_SET_OFFSET: usize = 240;
  #[doc = "source-name: DataSet"]
  pub unsafe fn data_set(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_SET_OFFSET).cast())
  }
  #[doc = "source-name: DataSet"]
  pub unsafe fn set_data_set(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DATA_SET_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialResourceHandle {
  #[doc = "source-name: DataSetSize"]
  pub const DATA_SET_SIZE_OFFSET: usize = 254;
  #[doc = "source-name: DataSetSize"]
  pub unsafe fn data_set_size(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DATA_SET_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: DataSetSize"]
  pub unsafe fn set_data_set_size(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::DATA_SET_SIZE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
  #[doc = "source-name: Material"]
  pub const MATERIAL_OFFSET: usize = 192;
  #[doc = "source-name: Material"]
  pub unsafe fn material(&self) -> *mut crate::native::client::graphics::render::Material {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MATERIAL_OFFSET).cast())
  }
  #[doc = "source-name: Material"]
  pub unsafe fn set_material(&mut self, value: *mut crate::native::client::graphics::render::Material) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MATERIAL_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialResourceHandle {
  #[doc = "source-name: ShaderPackageResourceHandle"]
  pub const SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET: usize = 200;
  #[doc = "source-name: ShaderPackageResourceHandle"]
  pub unsafe fn shader_package_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ShaderPackageResourceHandle"]
  pub unsafe fn set_shader_package_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ShaderPackageResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::SHADER_PACKAGE_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialResourceHandle {
  #[doc = "source-name: ShpkNameOffset"]
  pub const SHPK_NAME_OFFSET_OFFSET: usize = 248;
  #[doc = "source-name: ShpkNameOffset"]
  pub unsafe fn shpk_name_offset(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHPK_NAME_OFFSET_OFFSET).cast())
  }
  #[doc = "source-name: ShpkNameOffset"]
  pub unsafe fn set_shpk_name_offset(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::SHPK_NAME_OFFSET_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialResourceHandle {
  #[doc = "source-name: Strings"]
  pub const STRINGS_OFFSET: usize = 224;
  #[doc = "source-name: Strings"]
  pub unsafe fn strings(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STRINGS_OFFSET).cast())
  }
  #[doc = "source-name: Strings"]
  pub unsafe fn set_strings(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STRINGS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialResourceHandle {
  #[doc = "source-name: TextureCount"]
  pub const TEXTURE_COUNT_OFFSET: usize = 250;
  #[doc = "source-name: TextureCount"]
  pub unsafe fn texture_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXTURE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: TextureCount"]
  pub unsafe fn set_texture_count(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TEXTURE_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialResourceHandle {
  #[doc = "source-name: Textures"]
  pub const TEXTURES_OFFSET: usize = 208;
  #[doc = "source-name: Textures"]
  pub unsafe fn textures(
    &self
  ) -> *mut crate::native::client::system::resource::handle::material_resource_handle_members::TextureEntry {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TEXTURES_OFFSET).cast())
  }
  #[doc = "source-name: Textures"]
  pub unsafe fn set_textures(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::material_resource_handle_members::TextureEntry
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TEXTURES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialResourceHandle {
  #[doc = "source-name: TotalDataSize"]
  pub const TOTAL_DATA_SIZE_OFFSET: usize = 256;
  #[doc = "source-name: TotalDataSize"]
  pub unsafe fn total_data_size(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TOTAL_DATA_SIZE_OFFSET).cast())
  }
  #[doc = "source-name: TotalDataSize"]
  pub unsafe fn set_total_data_size(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TOTAL_DATA_SIZE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialResourceHandle {
  #[doc = "source-name: UvSetCount"]
  pub const UV_SET_COUNT_OFFSET: usize = 251;
  #[doc = "source-name: UvSetCount"]
  pub unsafe fn uv_set_count(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UV_SET_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: UvSetCount"]
  pub unsafe fn set_uv_set_count(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UV_SET_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialResourceHandle {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::system::resource::handle::material_resource_handle_members::MaterialResourceHandleVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::material_resource_handle_members::MaterialResourceHandleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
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
impl MaterialResourceHandle {
  #[doc = "source-name: DefaultResourceHandle.VirtualTable"]
  pub const BASE_DEFAULT_RESOURCE_HANDLE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: DefaultResourceHandle.VirtualTable"]  pub unsafe fn base_default_resource_handle_virtual_table_ptr(&self) -> *const *mut crate::native::client::system::resource::handle::default_resource_handle_members::DefaultResourceHandleVirtualTable{
    (self as *const Self as *const u8)
      .add(Self::BASE_DEFAULT_RESOURCE_HANDLE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::resource::handle::MaterialResourceHandle {
  /// source-name: LoadShpkFiles
  /// Generated native callable for LoadShpkFiles.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_shpk_files_557bd8174c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_557bd8174cdb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::resource::handle::MaterialResourceHandle {
  /// source-name: LoadTexFiles
  /// Generated native callable for LoadTexFiles.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_tex_files_5f8ffdb50d<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<u8, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5f8ffdb50dcb>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::resource::handle::MaterialResourceHandle {
  /// source-name: PrepareColorTable
  /// Generated native callable for PrepareColorTable.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn prepare_color_table_879792757a<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    stain0_id: u8,
    stain1_id: u8
  ) -> Result<*mut crate::native::client::graphics::kernel::Texture, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_879792757a83>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        u8,
        u8
      )
        -> *mut crate::native::client::graphics::kernel::Texture =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, stain0_id, stain1_id) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::resource::handle::MaterialResourceHandle {
  /// source-name: ReadStainingTemplate
  /// Generated native callable for ReadStainingTemplate.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn read_staining_template_48df02a5ca<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    stain_table: *mut u16,
    stain_id: u8,
    color_table: *mut crate::native::interop::framework::Half,
    stain_channel: u32
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_48df02a5ca6c>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut u16,
        u8,
        *mut crate::native::interop::framework::Half,
        u32
      ) -> () = unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe {
        __andromeda_function(__andromeda_receiver, stain_table, stain_id, color_table, stain_channel)
      });
    }
  }
}