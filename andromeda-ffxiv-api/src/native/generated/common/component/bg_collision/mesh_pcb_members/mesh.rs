// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(4))]
pub struct FileHeader {
  pub __pad_0: [u8; 4],
  #[doc = "source-name: Version"]
  pub version: i32,
  #[doc = "source-name: TotalChildNodes"]
  pub total_child_nodes: i32,
  #[doc = "source-name: TotalPrimitives"]
  pub total_primitives: i32
}

// __ANDROMEDA_GENERATED_ITEM_BOUNDARY__
#[repr(C, align(8))]
pub struct FileNode {
  #[doc = "source-name: Header"]
  pub header: u64,
  #[doc = "source-name: Child1Offset"]
  pub child1_offset: i32,
  #[doc = "source-name: Child2Offset"]
  pub child2_offset: i32,
  #[doc = "source-name: LocalBounds"]
  pub local_bounds: crate::native::common::component::bg_collision::math::AABB,
  #[doc = "source-name: NumVertsCompressed"]
  pub num_verts_compressed: u16,
  #[doc = "source-name: NumPrims"]
  pub num_prims: u16,
  #[doc = "source-name: NumVertsRaw"]
  pub num_verts_raw: u16,
  pub __tail: [u8; 2]
}
