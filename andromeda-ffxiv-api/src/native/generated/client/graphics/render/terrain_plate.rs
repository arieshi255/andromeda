// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TerrainPlate {
  pub __storage: [u8; 80]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainPlate {
  #[doc = "source-name: BoundsCenter"]
  pub const BOUNDS_CENTER_OFFSET: usize = 32;
  #[doc = "source-name: BoundsCenter"]
  pub unsafe fn bounds_center(&self) -> crate::native::common::math::Vector3 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::BOUNDS_CENTER_OFFSET).cast())
  }
  #[doc = "source-name: BoundsCenter"]
  pub unsafe fn set_bounds_center(&mut self, value: crate::native::common::math::Vector3) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::BOUNDS_CENTER_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainPlate {
  #[doc = "source-name: GridCoordinates"]
  pub const GRID_COORDINATES_OFFSET: usize = 24;
  #[doc = "source-name: GridCoordinates"]
  pub unsafe fn grid_coordinates(&self) -> crate::native::client::system::resource::handle::TerrainGridCoordinates {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GRID_COORDINATES_OFFSET).cast())
  }
  #[doc = "source-name: GridCoordinates"]
  pub unsafe fn set_grid_coordinates(
    &mut self,
    value: crate::native::client::system::resource::handle::TerrainGridCoordinates
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::GRID_COORDINATES_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainPlate {
  #[doc = "source-name: LinearGridIndex"]
  pub const LINEAR_GRID_INDEX_OFFSET: usize = 58;
  #[doc = "source-name: LinearGridIndex"]
  pub unsafe fn linear_grid_index(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::LINEAR_GRID_INDEX_OFFSET).cast())
  }
  #[doc = "source-name: LinearGridIndex"]
  pub unsafe fn set_linear_grid_index(&mut self, value: u16) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::LINEAR_GRID_INDEX_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainPlate {
  #[doc = "source-name: ModelResourceHandle"]
  pub const MODEL_RESOURCE_HANDLE_OFFSET: usize = 48;
  #[doc = "source-name: ModelResourceHandle"]
  pub unsafe fn model_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::ModelResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODEL_RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: ModelResourceHandle"]
  pub unsafe fn set_model_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ModelResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MODEL_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainPlate {
  #[doc = "source-name: ModelThingBufferLength"]
  pub const MODEL_THING_BUFFER_LENGTH_OFFSET: usize = 72;
  #[doc = "source-name: ModelThingBufferLength"]
  pub unsafe fn model_thing_buffer_length(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::MODEL_THING_BUFFER_LENGTH_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: ModelThingBufferLength"]
  pub unsafe fn set_model_thing_buffer_length(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MODEL_THING_BUFFER_LENGTH_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainPlate {
  #[doc = "source-name: ModelThingBufferPtr"]
  pub const MODEL_THING_BUFFER_PTR_OFFSET: usize = 64;
  #[doc = "source-name: ModelThingBufferPtr"]
  pub unsafe fn model_thing_buffer_ptr(&self) -> *mut core::ffi::c_void {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODEL_THING_BUFFER_PTR_OFFSET).cast())
  }
  #[doc = "source-name: ModelThingBufferPtr"]
  pub unsafe fn set_model_thing_buffer_ptr(&mut self, value: *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::MODEL_THING_BUFFER_PTR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainPlate {
  #[doc = "source-name: ReferencedClassBase"]
  pub const REFERENCED_CLASS_BASE_OFFSET: usize = 0;
  #[doc = "source-name: ReferencedClassBase"]
  pub unsafe fn referenced_class_base(&self) -> crate::native::client::graphics::ReferencedClassBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::REFERENCED_CLASS_BASE_OFFSET).cast())
  }
  #[doc = "source-name: ReferencedClassBase"]
  pub unsafe fn set_referenced_class_base(&mut self, value: crate::native::client::graphics::ReferencedClassBase) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::REFERENCED_CLASS_BASE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainPlate {
  #[doc = "source-name: TileWidth"]
  pub const TILE_WIDTH_OFFSET: usize = 56;
  #[doc = "source-name: TileWidth"]
  pub unsafe fn tile_width(&self) -> u16 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TILE_WIDTH_OFFSET).cast())
  }
  #[doc = "source-name: TileWidth"]
  pub unsafe fn set_tile_width(&mut self, value: u16) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TILE_WIDTH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainPlate {
  #[doc = "source-name: Unk10"]
  pub const UNK10_OFFSET: usize = 16;
  #[doc = "source-name: Unk10"]
  pub unsafe fn unk10(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK10_OFFSET).cast())
  }
  #[doc = "source-name: Unk10"]
  pub unsafe fn set_unk10(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK10_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainPlate {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::render::terrain_plate_members::TerrainPlateVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::render::terrain_plate_members::TerrainPlateVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainPlate {
  #[doc = "source-name: ReferencedClassBase.RefCount"]
  pub const BASE_REFERENCED_CLASS_BASE_REF_COUNT_OFFSET: usize = 8;
  #[doc = "source-name: ReferencedClassBase.RefCount"]
  pub unsafe fn base_referenced_class_base_ref_count_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_REFERENCED_CLASS_BASE_REF_COUNT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainPlate {
  #[doc = "source-name: ReferencedClassBase.VirtualTable"]
  pub const BASE_REFERENCED_CLASS_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: ReferencedClassBase.VirtualTable"]
  pub unsafe fn base_referenced_class_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::referenced_class_base_members::ReferencedClassBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_REFERENCED_CLASS_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::render::TerrainPlate {
  /// source-name: ComputeAxisAlignedBounds
  /// Generated native callable for ComputeAxisAlignedBounds.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn compute_axis_aligned_bounds_a504e1919c<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>,
    out_bounds: *mut crate::native::common::math::AxisAlignedBounds
  ) -> Result<*mut crate::native::common::math::AxisAlignedBounds, crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_a504e1919c15>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(
        *mut Self,
        *mut crate::native::common::math::AxisAlignedBounds
      ) -> *mut crate::native::common::math::AxisAlignedBounds =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver, out_bounds) });
    }
  }
}