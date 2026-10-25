// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct Element {
  #[doc = "source-name: MeshId"]
  pub mesh_id: i32,
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Mesh"]
  pub mesh: *mut crate::native::common::component::bg_collision::ColliderMesh,
  #[doc = "source-name: MinX"]
  pub min_x: f32,
  #[doc = "source-name: MinZ"]
  pub min_z: f32,
  #[doc = "source-name: MaxX"]
  pub max_x: f32,
  #[doc = "source-name: MaxZ"]
  pub max_z: f32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileEntry {
  #[doc = "source-name: MeshId"]
  pub mesh_id: i32,
  #[doc = "source-name: Bounds"]
  pub bounds: crate::native::common::component::bg_collision::math::AABB,
  pub __tail: [u8; 4]
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileHeader {
  #[doc = "source-name: NumMeshes"]
  pub num_meshes: i32,
  #[doc = "source-name: Bounds"]
  pub bounds: crate::native::common::component::bg_collision::math::AABB,
  pub __tail: [u8; 4]
}
