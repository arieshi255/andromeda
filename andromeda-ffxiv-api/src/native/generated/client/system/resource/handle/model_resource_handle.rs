// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct ModelResourceHandle {
  pub __storage: [u8; 672]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelResourceHandle {
  #[doc = "source-name: Attributes"]
  pub const ATTRIBUTES_OFFSET: usize = 584;
  #[doc = "source-name: Attributes"]
  pub unsafe fn attributes(&self) -> crate::native::std::StdMap__interopgenerator_runtime_cstringpointer__short {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ATTRIBUTES_OFFSET).cast())
  }
  #[doc = "source-name: Attributes"]
  pub unsafe fn set_attributes(
    &mut self,
    value: crate::native::std::StdMap__interopgenerator_runtime_cstringpointer__short
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ATTRIBUTES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelResourceHandle {
  #[doc = "source-name: AxisAlignedBounds"]
  pub const AXIS_ALIGNED_BOUNDS_OFFSET: usize = 352;
  #[doc = "source-name: AxisAlignedBounds"]
  pub unsafe fn axis_aligned_bounds(&self) -> *mut crate::native::common::math::AxisAlignedBounds {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::AXIS_ALIGNED_BOUNDS_OFFSET).cast())
  }
  #[doc = "source-name: AxisAlignedBounds"]
  pub unsafe fn set_axis_aligned_bounds(&mut self, value: *mut crate::native::common::math::AxisAlignedBounds) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::AXIS_ALIGNED_BOUNDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelResourceHandle {
  #[doc = "source-name: MaterialResourceHandles"]
  pub const MATERIAL_RESOURCE_HANDLES_OFFSET: usize = 552;
  #[doc = "source-name: MaterialResourceHandles"]
  pub unsafe fn material_resource_handles(
    &self
  ) -> *mut *mut crate::native::client::system::resource::handle::MaterialResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MATERIAL_RESOURCE_HANDLES_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: MaterialResourceHandles"]
  pub unsafe fn set_material_resource_handles(
    &mut self,
    value: *mut *mut crate::native::client::system::resource::handle::MaterialResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MATERIAL_RESOURCE_HANDLES_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelResourceHandle {
  #[doc = "source-name: ModelData"]
  pub const MODEL_DATA_OFFSET: usize = 200;
  #[doc = "source-name: ModelData"]
  pub unsafe fn model_data(&self) -> *mut u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODEL_DATA_OFFSET).cast())
  }
  #[doc = "source-name: ModelData"]
  pub unsafe fn set_model_data(&mut self, value: *mut u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::MODEL_DATA_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelResourceHandle {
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
impl ModelResourceHandle {
  #[doc = "source-name: Shapes"]
  pub const SHAPES_OFFSET: usize = 616;
  #[doc = "source-name: Shapes"]
  pub unsafe fn shapes(&self) -> crate::native::std::StdMap__interopgenerator_runtime_cstringpointer__short {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::SHAPES_OFFSET).cast())
  }
  #[doc = "source-name: Shapes"]
  pub unsafe fn set_shapes(
    &mut self,
    value: crate::native::std::StdMap__interopgenerator_runtime_cstringpointer__short
  ) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::SHAPES_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelResourceHandle {
  #[doc = "source-name: TerrainBounds"]
  pub const TERRAIN_BOUNDS_OFFSET: usize = 360;
  #[doc = "source-name: TerrainBounds"]
  pub unsafe fn terrain_bounds(&self) -> *mut crate::native::common::math::AxisAlignedBounds {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TERRAIN_BOUNDS_OFFSET).cast())
  }
  #[doc = "source-name: TerrainBounds"]
  pub unsafe fn set_terrain_bounds(&mut self, value: *mut crate::native::common::math::AxisAlignedBounds) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TERRAIN_BOUNDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelResourceHandle {
  #[doc = "source-name: VerticalFogBounds"]
  pub const VERTICAL_FOG_BOUNDS_OFFSET: usize = 376;
  #[doc = "source-name: VerticalFogBounds"]
  pub unsafe fn vertical_fog_bounds(&self) -> *mut crate::native::common::math::AxisAlignedBounds {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VERTICAL_FOG_BOUNDS_OFFSET).cast())
  }
  #[doc = "source-name: VerticalFogBounds"]
  pub unsafe fn set_vertical_fog_bounds(&mut self, value: *mut crate::native::common::math::AxisAlignedBounds) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VERTICAL_FOG_BOUNDS_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelResourceHandle {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(&self) -> *mut crate::native::client::system::resource::handle::model_resource_handle_members::ModelResourceHandleVirtualTable{
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::model_resource_handle_members::ModelResourceHandleVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelResourceHandle {
  #[doc = "source-name: WaterBounds"]
  pub const WATER_BOUNDS_OFFSET: usize = 368;
  #[doc = "source-name: WaterBounds"]
  pub unsafe fn water_bounds(&self) -> *mut crate::native::common::math::AxisAlignedBounds {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WATER_BOUNDS_OFFSET).cast())
  }
  #[doc = "source-name: WaterBounds"]
  pub unsafe fn set_water_bounds(&mut self, value: *mut crate::native::common::math::AxisAlignedBounds) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::WATER_BOUNDS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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
impl ModelResourceHandle {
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

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::system::resource::handle::ModelResourceHandle {
  /// source-name: LoadMaterials
  /// Generated native callable for LoadMaterials.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_materials_d4fa9b9192<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_d4fa9b9192f0>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}