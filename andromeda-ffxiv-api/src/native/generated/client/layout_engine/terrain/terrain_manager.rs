// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct TerrainManager {
  pub __storage: [u8; 304]
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainManager {
  #[doc = "source-name: Collider"]
  pub const COLLIDER_OFFSET: usize = 32;
  #[doc = "source-name: Collider"]
  pub unsafe fn collider(&self) -> *mut crate::native::common::component::bg_collision::ColliderStreamed {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::COLLIDER_OFFSET).cast())
  }
  #[doc = "source-name: Collider"]
  pub unsafe fn set_collider(&mut self, value: *mut crate::native::common::component::bg_collision::ColliderStreamed) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::COLLIDER_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainManager {
  #[doc = "source-name: GfxTerrain"]
  pub const GFX_TERRAIN_OFFSET: usize = 24;
  #[doc = "source-name: GfxTerrain"]
  pub unsafe fn gfx_terrain(&self) -> *mut crate::native::client::graphics::scene::Terrain {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::GFX_TERRAIN_OFFSET).cast())
  }
  #[doc = "source-name: GfxTerrain"]
  pub unsafe fn set_gfx_terrain(&mut self, value: *mut crate::native::client::graphics::scene::Terrain) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::GFX_TERRAIN_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainManager {
  #[doc = "source-name: IManagerBase"]
  pub const I_MANAGER_BASE_OFFSET: usize = 0;
  #[doc = "source-name: IManagerBase"]
  pub unsafe fn i_manager_base(&self) -> crate::native::client::layout_engine::IManagerBase {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::I_MANAGER_BASE_OFFSET).cast())
  }
  #[doc = "source-name: IManagerBase"]
  pub unsafe fn set_i_manager_base(&mut self, value: crate::native::client::layout_engine::IManagerBase) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::I_MANAGER_BASE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainManager {
  #[doc = "source-name: State"]
  pub const STATE_OFFSET: usize = 300;
  #[doc = "source-name: State"]
  pub unsafe fn state(&self) -> i32 {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::STATE_OFFSET).cast())
  }
  #[doc = "source-name: State"]
  pub unsafe fn set_state(&mut self, value: i32) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::STATE_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainManager {
  #[doc = "source-name: VirtualTable"]
  pub const VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn virtual_table(
    &self
  ) -> *mut crate::native::client::layout_engine::terrain::terrain_manager_members::TerrainManagerVirtualTable {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast())
  }
  #[doc = "source-name: VirtualTable"]
  pub unsafe fn set_virtual_table(
    &mut self,
    value: *mut crate::native::client::layout_engine::terrain::terrain_manager_members::TerrainManagerVirtualTable
  ) {
    core::ptr::write_unaligned(
      self.__storage.as_mut_ptr().add(Self::VIRTUAL_TABLE_OFFSET).cast(),
      value
    );
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainManager {
  #[doc = "source-name: _path"]
  pub const _PATH_OFFSET: usize = 40;
  #[doc = "source-name: _path"]
  pub unsafe fn _path(&self) -> [u8; 260] {
    core::ptr::read_unaligned(self.__storage.as_ptr().add(Self::_PATH_OFFSET).cast())
  }
  #[doc = "source-name: _path"]
  pub unsafe fn set__path(&mut self, value: [u8; 260]) {
    core::ptr::write_unaligned(self.__storage.as_mut_ptr().add(Self::_PATH_OFFSET).cast(), value);
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainManager {
  #[doc = "source-name: IManagerBase.Id"]
  pub const BASE_I_MANAGER_BASE_ID_OFFSET: usize = 16;
  #[doc = "source-name: IManagerBase.Id"]
  pub unsafe fn base_i_manager_base_id_ptr(&self) -> *const u32 {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_MANAGER_BASE_ID_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainManager {
  #[doc = "source-name: IManagerBase.Owner"]
  pub const BASE_I_MANAGER_BASE_OWNER_OFFSET: usize = 8;
  #[doc = "source-name: IManagerBase.Owner"]
  pub unsafe fn base_i_manager_base_owner_ptr(&self) -> *const *mut crate::native::client::layout_engine::IManagerBase {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_MANAGER_BASE_OWNER_OFFSET)
      .cast()
  }
}
// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
impl TerrainManager {
  #[doc = "source-name: IManagerBase.VirtualTable"]
  pub const BASE_I_MANAGER_BASE_VIRTUAL_TABLE_OFFSET: usize = 0;
  #[doc = "source-name: IManagerBase.VirtualTable"]
  pub unsafe fn base_i_manager_base_virtual_table_ptr(
    &self
  ) -> *const *mut crate::native::client::layout_engine::i_manager_base_members::IManagerBaseVirtualTable {
    (self as *const Self as *const u8)
      .add(Self::BASE_I_MANAGER_BASE_VIRTUAL_TABLE_OFFSET)
      .cast()
  }
}
