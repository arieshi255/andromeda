// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Terrain {
  pub __storage: [u8; 496]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: DrawObject"]
  pub const DRAW_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: DrawObject"]
  pub unsafe fn draw_object(&self) -> crate::native::client::graphics::scene::DrawObject {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::DRAW_OBJECT_OFFSET).cast())
  }
  #[doc = "source-name: DrawObject"]
  pub unsafe fn set_draw_object(&mut self, value: crate::native::client::graphics::scene::DrawObject) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::DRAW_OBJECT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: EnableGrass"]
  pub const ENABLE_GRASS_OFFSET: usize = 482;
  #[doc = "source-name: EnableGrass"]
  pub unsafe fn enable_grass(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::ENABLE_GRASS_OFFSET).cast())
  }
  #[doc = "source-name: EnableGrass"]
  pub unsafe fn set_enable_grass(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::ENABLE_GRASS_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: ModelLoadPhase"]
  pub const MODEL_LOAD_PHASE_OFFSET: usize = 224;
  #[doc = "source-name: ModelLoadPhase"]
  pub unsafe fn model_load_phase(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::MODEL_LOAD_PHASE_OFFSET).cast())
  }
  #[doc = "source-name: ModelLoadPhase"]
  pub unsafe fn set_model_load_phase(&mut self, value: u8) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::MODEL_LOAD_PHASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: ResourceHandle"]
  pub const RESOURCE_HANDLE_OFFSET: usize = 144;
  #[doc = "source-name: ResourceHandle"]
  pub unsafe fn resource_handle(&self) -> *mut crate::native::client::system::resource::handle::ResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: ResourceHandle"]
  pub unsafe fn set_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::ResourceHandle
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::RESOURCE_HANDLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: TerrainPlateCount"]
  pub const TERRAIN_PLATE_COUNT_OFFSET: usize = 164;
  #[doc = "source-name: TerrainPlateCount"]
  pub unsafe fn terrain_plate_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TERRAIN_PLATE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: TerrainPlateCount"]
  pub unsafe fn set_terrain_plate_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::TERRAIN_PLATE_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: TerrainResourceHandle"]
  pub const TERRAIN_RESOURCE_HANDLE_OFFSET: usize = 144;
  #[doc = "source-name: TerrainResourceHandle"]
  pub unsafe fn terrain_resource_handle(
    &self
  ) -> *mut crate::native::client::system::resource::handle::TerrainResourceHandle {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TERRAIN_RESOURCE_HANDLE_OFFSET).cast())
  }
  #[doc = "source-name: TerrainResourceHandle"]
  pub unsafe fn set_terrain_resource_handle(
    &mut self,
    value: *mut crate::native::client::system::resource::handle::TerrainResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::TERRAIN_RESOURCE_HANDLE_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: TileCount"]
  pub const TILE_COUNT_OFFSET: usize = 160;
  #[doc = "source-name: TileCount"]
  pub unsafe fn tile_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::TILE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: TileCount"]
  pub unsafe fn set_tile_count(&mut self, value: u32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::TILE_COUNT_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: Unk1E1"]
  pub const UNK1E1_OFFSET: usize = 481;
  #[doc = "source-name: Unk1E1"]
  pub unsafe fn unk1e1(&self) -> u8 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::UNK1E1_OFFSET).cast())
  }
  #[doc = "source-name: Unk1E1"]
  pub unsafe fn set_unk1e1(&mut self, value: u8) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::UNK1E1_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: VerticalFogPlateCount"]
  pub const VERTICAL_FOG_PLATE_COUNT_OFFSET: usize = 172;
  #[doc = "source-name: VerticalFogPlateCount"]
  pub unsafe fn vertical_fog_plate_count(&self) -> u32 {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::VERTICAL_FOG_PLATE_COUNT_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: VerticalFogPlateCount"]
  pub unsafe fn set_vertical_fog_plate_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::VERTICAL_FOG_PLATE_COUNT_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::graphics::scene::terrain_members::TerrainVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::graphics::scene::terrain_members::TerrainVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: WaterPlateCount"]
  pub const WATER_PLATE_COUNT_OFFSET: usize = 168;
  #[doc = "source-name: WaterPlateCount"]
  pub unsafe fn water_plate_count(&self) -> u32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::WATER_PLATE_COUNT_OFFSET).cast())
  }
  #[doc = "source-name: WaterPlateCount"]
  pub unsafe fn set_water_plate_count(&mut self, value: u32) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::WATER_PLATE_COUNT_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: _terrainGameFolder"]
  pub const _TERRAIN_GAME_FOLDER_OFFSET: usize = 225;
  #[doc = "source-name: _terrainGameFolder"]
  pub unsafe fn _terrain_game_folder(&self) -> [u8; 256] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TERRAIN_GAME_FOLDER_OFFSET).cast())
  }
  #[doc = "source-name: _terrainGameFolder"]
  pub unsafe fn set__terrain_game_folder(&mut self, value: [u8; 256]) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_TERRAIN_GAME_FOLDER_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: _terrainPlateCullingHandlesPtr"]
  pub const _TERRAIN_PLATE_CULLING_HANDLES_PTR_OFFSET: usize = 200;
  #[doc = "source-name: _terrainPlateCullingHandlesPtr"]
  pub unsafe fn _terrain_plate_culling_handles_ptr(&self) -> *mut *mut core::ffi::c_void {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_TERRAIN_PLATE_CULLING_HANDLES_PTR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _terrainPlateCullingHandlesPtr"]
  pub unsafe fn set__terrain_plate_culling_handles_ptr(&mut self, value: *mut *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_TERRAIN_PLATE_CULLING_HANDLES_PTR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: _terrainPlatesPtr"]
  pub const _TERRAIN_PLATES_PTR_OFFSET: usize = 176;
  #[doc = "source-name: _terrainPlatesPtr"]
  pub unsafe fn _terrain_plates_ptr(&self) -> *mut *mut crate::native::client::graphics::render::TerrainPlate {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_TERRAIN_PLATES_PTR_OFFSET).cast())
  }
  #[doc = "source-name: _terrainPlatesPtr"]
  pub unsafe fn set__terrain_plates_ptr(
    &mut self,
    value: *mut *mut crate::native::client::graphics::render::TerrainPlate
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_TERRAIN_PLATES_PTR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: _tileModelResourceHandlesPtr"]
  pub const _TILE_MODEL_RESOURCE_HANDLES_PTR_OFFSET: usize = 152;
  #[doc = "source-name: _tileModelResourceHandlesPtr"]
  pub unsafe fn _tile_model_resource_handles_ptr(
    &self
  ) -> *mut *mut crate::native::client::system::resource::handle::ModelResourceHandle {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_TILE_MODEL_RESOURCE_HANDLES_PTR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _tileModelResourceHandlesPtr"]
  pub unsafe fn set__tile_model_resource_handles_ptr(
    &mut self,
    value: *mut *mut crate::native::client::system::resource::handle::ModelResourceHandle
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_TILE_MODEL_RESOURCE_HANDLES_PTR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: _verticalFogPlateCullingHandlesPtr"]
  pub const _VERTICAL_FOG_PLATE_CULLING_HANDLES_PTR_OFFSET: usize = 216;
  #[doc = "source-name: _verticalFogPlateCullingHandlesPtr"]
  pub unsafe fn _vertical_fog_plate_culling_handles_ptr(&self) -> *mut *mut core::ffi::c_void {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_VERTICAL_FOG_PLATE_CULLING_HANDLES_PTR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _verticalFogPlateCullingHandlesPtr"]
  pub unsafe fn set__vertical_fog_plate_culling_handles_ptr(&mut self, value: *mut *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_VERTICAL_FOG_PLATE_CULLING_HANDLES_PTR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: _verticalFogPlatesPtr"]
  pub const _VERTICAL_FOG_PLATES_PTR_OFFSET: usize = 192;
  #[doc = "source-name: _verticalFogPlatesPtr"]
  pub unsafe fn _vertical_fog_plates_ptr(&self) -> *mut *mut crate::native::client::graphics::render::VerticalFogPlate {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_VERTICAL_FOG_PLATES_PTR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _verticalFogPlatesPtr"]
  pub unsafe fn set__vertical_fog_plates_ptr(
    &mut self,
    value: *mut *mut crate::native::client::graphics::render::VerticalFogPlate
  ) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_VERTICAL_FOG_PLATES_PTR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: _waterPlateCullingHandlesPtr"]
  pub const _WATER_PLATE_CULLING_HANDLES_PTR_OFFSET: usize = 208;
  #[doc = "source-name: _waterPlateCullingHandlesPtr"]
  pub unsafe fn _water_plate_culling_handles_ptr(&self) -> *mut *mut core::ffi::c_void {
    core::ptr::read_unaligned(
      self
        .__storage
        .as_ptr()
        .add(Self::_WATER_PLATE_CULLING_HANDLES_PTR_OFFSET)
        .cast()
    )
  }
  #[doc = "source-name: _waterPlateCullingHandlesPtr"]
  pub unsafe fn set__water_plate_culling_handles_ptr(&mut self, value: *mut *mut core::ffi::c_void) {
    core::ptr::write_unaligned(
      self
        .__storage
        .as_mut_ptr()
        .add(Self::_WATER_PLATE_CULLING_HANDLES_PTR_OFFSET)
        .cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: _waterPlatesPtr"]
  pub const _WATER_PLATES_PTR_OFFSET: usize = 184;
  #[doc = "source-name: _waterPlatesPtr"]
  pub unsafe fn _water_plates_ptr(&self) -> *mut *mut crate::native::client::graphics::render::WaterPlate {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_WATER_PLATES_PTR_OFFSET).cast())
  }
  #[doc = "source-name: _waterPlatesPtr"]
  pub unsafe fn set__water_plates_ptr(&mut self, value: *mut *mut crate::native::client::graphics::render::WaterPlate) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::_WATER_PLATES_PTR_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: DrawObject.ChildObject"]
  pub const BASE_DRAW_OBJECT_CHILD_OBJECT_OFFSET: usize = 48;
  #[doc = "source-name: DrawObject.ChildObject"]
  pub unsafe fn base_draw_object_child_object_ptr(&self) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_CHILD_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: DrawObject.Flags"]
  pub const BASE_DRAW_OBJECT_FLAGS_OFFSET: usize = 136;
  #[doc = "source-name: DrawObject.Flags"]
  pub unsafe fn base_draw_object_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: DrawObject.NextSiblingObject"]
  pub const BASE_DRAW_OBJECT_NEXT_SIBLING_OBJECT_OFFSET: usize = 40;
  #[doc = "source-name: DrawObject.NextSiblingObject"]
  pub unsafe fn base_draw_object_next_sibling_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_NEXT_SIBLING_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: DrawObject.Object"]
  pub const BASE_DRAW_OBJECT_OBJECT_OFFSET: usize = 0;
  #[doc = "source-name: DrawObject.Object"]
  pub unsafe fn base_draw_object_object_ptr(&self) -> *const crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: DrawObject.ObjectFlags"]
  pub const BASE_DRAW_OBJECT_OBJECT_FLAGS_OFFSET: usize = 56;
  #[doc = "source-name: DrawObject.ObjectFlags"]
  pub unsafe fn base_draw_object_object_flags_ptr(&self) -> *const u64 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_OBJECT_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: DrawObject.OutlineFlags"]
  pub const BASE_DRAW_OBJECT_OUTLINE_FLAGS_OFFSET: usize = 137;
  #[doc = "source-name: DrawObject.OutlineFlags"]
  pub unsafe fn base_draw_object_outline_flags_ptr(&self) -> *const u8 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_OUTLINE_FLAGS_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: DrawObject.ParentObject"]
  pub const BASE_DRAW_OBJECT_PARENT_OBJECT_OFFSET: usize = 24;
  #[doc = "source-name: DrawObject.ParentObject"]
  pub unsafe fn base_draw_object_parent_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_PARENT_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: DrawObject.Position"]
  pub const BASE_DRAW_OBJECT_POSITION_OFFSET: usize = 80;
  #[doc = "source-name: DrawObject.Position"]
  pub unsafe fn base_draw_object_position_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_POSITION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: DrawObject.PreviousSiblingObject"]
  pub const BASE_DRAW_OBJECT_PREVIOUS_SIBLING_OBJECT_OFFSET: usize = 32;
  #[doc = "source-name: DrawObject.PreviousSiblingObject"]
  pub unsafe fn base_draw_object_previous_sibling_object_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::Object {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_PREVIOUS_SIBLING_OBJECT_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: DrawObject.Rotation"]
  pub const BASE_DRAW_OBJECT_ROTATION_OFFSET: usize = 96;
  #[doc = "source-name: DrawObject.Rotation"]
  pub unsafe fn base_draw_object_rotation_ptr(&self) -> *const crate::native::common::math::Quaternion {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_ROTATION_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: DrawObject.Scale"]
  pub const BASE_DRAW_OBJECT_SCALE_OFFSET: usize = 112;
  #[doc = "source-name: DrawObject.Scale"]
  pub unsafe fn base_draw_object_scale_ptr(&self) -> *const crate::native::common::math::Vector3 {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_SCALE_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl Terrain {
  #[doc = "source-name: DrawObject.VirtualTable"]
  pub const BASE_DRAW_OBJECT_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: DrawObject.VirtualTable"]
  pub unsafe fn base_draw_object_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::graphics::scene::draw_object_members::DrawObjectVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_DRAW_OBJECT_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Terrain {
  /// source-name: CreateTerrainPlates
  /// Generated native callable for CreateTerrainPlates.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_terrain_plates_6a77b77e7c<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_6a77b77e7c34>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Terrain {
  /// source-name: CreateVerticalFogPlates
  /// Generated native callable for CreateVerticalFogPlates.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_vertical_fog_plates_bbf5dde814<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_bbf5dde814c5>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Terrain {
  /// source-name: CreateWaterPlates
  /// Generated native callable for CreateWaterPlates.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn create_water_plates_e8d86c2922<P: crate::native::support::NativeProvider>(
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
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_e8d86c2922a7>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> u8 =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Terrain {
  /// source-name: LoadGrass
  /// Generated native callable for LoadGrass.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_grass_5e59c4c0d0<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_5e59c4c0d018>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl crate::native::client::graphics::scene::Terrain {
  /// source-name: LoadTileModels
  /// Generated native callable for LoadTileModels.
  /// # Safety
  /// The caller must provide an exclusively accessible live receiver; native code may mutate it.
  /// No Rust reference may alias or span the native call. Thread affinity and ABI obligations also apply.
  pub unsafe fn load_tile_models_16faf2bce8<P: crate::native::support::NativeProvider>(
    __andromeda_receiver: *mut Self,
    context: &crate::native::support::NativeExecutionContext<'_, P>
  ) -> Result<(), crate::native::support::CallError> {
    #[cfg(not(all(target_arch = "x86_64", target_os = "windows")))]
    {
      let _ = context;
      return Err(crate::native::support::CallError::UnsupportedPlatform);
    }
    #[cfg(all(target_arch = "x86_64", target_os = "windows"))]
    {
      let __andromeda_prepared = context.prepare::<crate::native::binding_metadata::Binding_16faf2bce8de>(__andromeda_receiver as u64)?;
      let __andromeda_address = __andromeda_prepared.revalidate(context)?;
      let __andromeda_function: unsafe extern "win64" fn(*mut Self) -> () =
        unsafe { core::mem::transmute_copy(&__andromeda_address) };
      return Ok(unsafe { __andromeda_function(__andromeda_receiver) });
    }
  }
}